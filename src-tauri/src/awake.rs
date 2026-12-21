//! Prevents the computer from sleeping while a caption session is active.
//!
//! Held by [`ActiveSession`](crate::session) from Start to Stop (and released automatically on
//! Stop, on a failed Start, and on exit). Windows uses a kernel power request, macOS an IOKit
//! power assertion, and Linux a `systemd-inhibit` lock that lasts as long as a pipe this process
//! holds open. A refusal by the system is logged and never stops a session from running.

use std::sync::Mutex;

use crate::sync::lock;

static STATE: Mutex<State> = Mutex::new(State {
    generation: 0,
    count: 0,
    held: None,
});

struct State {
    /// Advanced by [`release`], which lets go of every guard alive: one dropped later then
    /// counts for nothing, rather than against a hold acquired since.
    generation: u64,
    count: usize,
    held: Option<PlatformHold>,
}

/// Keeps the system awake until dropped. Multiple active guards share one OS-level hold.
pub struct Guard {
    generation: u64,
}

/// Acquire an awake guard for an active session. Starts a process on Linux, so not for an
/// async worker.
pub fn hold() -> Guard {
    let mut state = lock(&STATE);
    state.count += 1;
    if state.count == 1 && state.held.is_none() {
        state.held = PlatformHold::acquire();
    }
    Guard {
        generation: state.generation,
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let ended = {
            let mut state = lock(&STATE);
            if state.generation != self.generation {
                return;
            }
            state.count = state.count.saturating_sub(1);
            if state.count == 0 {
                state.held.take()
            } else {
                None
            }
        };
        // Given back to the system outside the lock.
        drop(ended);
    }
}

/// Release any held sleep inhibition immediately (on quit).
pub fn release() {
    let ended = {
        let mut state = lock(&STATE);
        state.generation += 1;
        state.count = 0;
        state.held.take()
    };
    drop(ended);
}

#[cfg(target_os = "linux")]
use linux_impl::Hold as PlatformHold;
#[cfg(target_os = "macos")]
use macos_impl::Hold as PlatformHold;
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
use stub_impl::Hold as PlatformHold;
#[cfg(windows)]
use windows_impl::Hold as PlatformHold;

#[cfg(windows)]
mod windows_impl {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Power::{
        PowerClearRequest, PowerCreateRequest, PowerRequestDisplayRequired,
        PowerRequestSystemRequired, PowerSetRequest,
    };
    use windows_sys::Win32::System::Threading::{
        POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0,
    };

    pub(super) struct Hold {
        handle: HANDLE,
        display: bool,
    }

    // SAFETY: a Win32 power-request handle may be used and closed from any thread.
    unsafe impl Send for Hold {}

    impl Hold {
        pub(super) fn acquire() -> Option<Self> {
            let mut reason: Vec<u16> = "Live Translation is captioning a session"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let context = REASON_CONTEXT {
                // POWER_REQUEST_CONTEXT_VERSION
                Version: 0,
                Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
                Reason: REASON_CONTEXT_0 {
                    SimpleReasonString: reason.as_mut_ptr(),
                },
            };
            // SAFETY: `context` and `reason` stay alive for the call, which copies the string.
            let handle = unsafe { PowerCreateRequest(&context) };
            if handle.is_null() || handle == INVALID_HANDLE_VALUE {
                tracing::warn!(
                    error = %std::io::Error::last_os_error(),
                    "the computer may sleep while a session runs"
                );
                return None;
            }
            // SAFETY: `handle` is open and owned exclusively by this struct.
            if unsafe { PowerSetRequest(handle, PowerRequestSystemRequired) } == 0 {
                tracing::warn!(
                    error = %std::io::Error::last_os_error(),
                    "the computer may sleep while a session runs"
                );
                // SAFETY: `handle` is open and no longer referenced after closing.
                unsafe { CloseHandle(handle) };
                return None;
            }
            // SAFETY: `handle` is valid; display-required is best-effort on top of system.
            let display = unsafe { PowerSetRequest(handle, PowerRequestDisplayRequired) } != 0;
            Some(Self { handle, display })
        }
    }

    impl Drop for Hold {
        fn drop(&mut self) {
            // SAFETY: `handle` is open and owned by this value alone.
            unsafe {
                if self.display {
                    PowerClearRequest(self.handle, PowerRequestDisplayRequired);
                }
                PowerClearRequest(self.handle, PowerRequestSystemRequired);
                CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod macos_impl {
    use objc2_foundation::NSString;

    /// `kIOPMAssertionLevelOn`.
    const ASSERTION_LEVEL_ON: u32 = 255;

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOPMAssertionCreateWithName(
            assertion_type: *const std::ffi::c_void,
            level: u32,
            name: *const std::ffi::c_void,
            id: *mut u32,
        ) -> i32;
        fn IOPMAssertionRelease(id: u32) -> i32;
    }

    pub(super) struct Hold(u32);

    impl Hold {
        pub(super) fn acquire() -> Option<Self> {
            let kind = NSString::from_str("PreventUserIdleDisplaySleep");
            let name = NSString::from_str("Live Translation is captioning a session");
            let mut id = 0u32;
            // SAFETY: both strings live for the whole call, which retains what it keeps, and
            // `id` points to a valid local u32.
            let result = unsafe {
                IOPMAssertionCreateWithName(
                    objc2::rc::Retained::as_ptr(&kind).cast(),
                    ASSERTION_LEVEL_ON,
                    objc2::rc::Retained::as_ptr(&name).cast(),
                    &mut id,
                )
            };
            if result == 0 {
                Some(Self(id))
            } else {
                tracing::warn!(result, "the computer may sleep while a session runs");
                None
            }
        }
    }

    impl Drop for Hold {
        fn drop(&mut self) {
            // SAFETY: `self.0` is an assertion id created by this process and not yet released.
            unsafe { IOPMAssertionRelease(self.0) };
        }
    }
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use std::io::{BufRead, BufReader, Read};
    use std::process::{Child, ChildStderr, Command, ExitStatus, Stdio};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    /// How long the inhibitor has to end once its input has closed, before it is killed.
    const END_TIMEOUT: Duration = Duration::from_secs(2);

    pub(super) struct Hold(Option<Child>);

    impl Hold {
        /// Holds an inhibitor for as long as `systemd-inhibit`'s command runs: `cat`, which ends
        /// when its input closes. That is when this hold is dropped, or when the app ends,
        /// however it ends. Killing `systemd-inhibit` instead would leave its command running.
        pub(super) fn acquire() -> Option<Self> {
            match Command::new("systemd-inhibit")
                .args([
                    "--what=idle:sleep",
                    "--who=Live Translation",
                    "--why=Live Translation is captioning a session",
                    "--mode=block",
                    "cat",
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(mut child) => {
                    if let Some(stderr) = child.stderr.take() {
                        log_refusal(stderr);
                    }
                    Some(Self(Some(child)))
                }
                Err(error) => {
                    tracing::warn!(%error, "the computer may sleep while a session runs");
                    None
                }
            }
        }
    }

    /// Log what `systemd-inhibit` says when it is refused (no logind, a policy), which it does
    /// once it has started: it then ends, and there is no lock. Granted, it says nothing for as
    /// long as it runs, so the thread sleeps until the hold ends.
    fn log_refusal(stderr: ChildStderr) {
        let _ = std::thread::Builder::new()
            .name("awake-refusal".into())
            .spawn(move || {
                if let Some(reason) = refusal(stderr) {
                    tracing::warn!(reason, "the computer may sleep while a session runs");
                }
            });
    }

    /// The first line `systemd-inhibit` writes on standard error, if any before it ends.
    pub(super) fn refusal(stderr: impl Read) -> Option<String> {
        let mut lines = BufReader::new(stderr).lines().map_while(Result::ok);
        let first = lines.find(|line| !line.trim().is_empty());
        // Read to the end, so that it never writes to a closed pipe.
        lines.for_each(drop);
        first
    }

    impl Drop for Hold {
        fn drop(&mut self) {
            if let Some(child) = self.0.take() {
                end(child);
            }
        }
    }

    /// Close `child`'s input, which ends it and releases the lock, and reap it on a thread of
    /// its own: a hold is dropped on an async worker as a session stops.
    pub(super) fn end(mut child: Child) -> Option<JoinHandle<Option<ExitStatus>>> {
        drop(child.stdin.take());
        std::thread::Builder::new()
            .name("awake-reaper".into())
            .spawn(move || {
                let deadline = Instant::now() + END_TIMEOUT;
                while matches!(child.try_wait(), Ok(None)) && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(20));
                }
                // Does nothing to a child already reaped.
                let _ = child.kill();
                child.wait().ok()
            })
            .ok()
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
mod stub_impl {
    pub(super) struct Hold;
    impl Hold {
        pub(super) fn acquire() -> Option<Self> {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serialises tests that observe and mutate the process-wide `STATE`.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn nested_guards_keep_one_hold_until_the_last_drops() {
        let _serial = lock(&TEST_LOCK);
        release();
        let g1 = hold();
        assert_eq!(lock(&STATE).count, 1);
        let g2 = hold();
        assert_eq!(lock(&STATE).count, 2);
        drop(g1);
        assert_eq!(lock(&STATE).count, 1);
        drop(g2);
        assert_eq!(lock(&STATE).count, 0);
        assert!(lock(&STATE).held.is_none());
    }

    #[test]
    fn release_clears_active_hold() {
        let _serial = lock(&TEST_LOCK);
        let _guard = hold();
        release();
        assert_eq!(lock(&STATE).count, 0);
        assert!(lock(&STATE).held.is_none());
    }

    /// #374: a session still shutting down when the app released everything must not end the
    /// hold of one started since.
    #[test]
    fn a_guard_from_before_a_release_does_not_end_a_later_hold() {
        let _serial = lock(&TEST_LOCK);
        release();
        let old = hold();
        release();
        let current = hold();
        drop(old);
        assert_eq!(lock(&STATE).count, 1);
        drop(current);
        assert_eq!(lock(&STATE).count, 0);
        assert!(lock(&STATE).held.is_none());
    }

    /// #374: the wrapper ends by itself once its command's input closes, so the command cannot
    /// outlive it. `sh` stands in for `systemd-inhibit`, which needs a login session.
    #[cfg(target_os = "linux")]
    #[test]
    fn closing_the_input_ends_the_inhibitor_and_its_command() {
        use std::process::{Command, Stdio};
        let child = Command::new("sh")
            .args(["-c", "cat; exit 7"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let status = linux_impl::end(child).unwrap().join().unwrap().unwrap();
        assert_eq!(status.code(), Some(7), "ended by itself, not killed");
    }

    /// `systemd-inhibit` starts, then is refused: that said nothing anywhere.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_refused_inhibitor_says_why_and_a_granted_one_says_nothing() {
        use std::process::{Command, Stdio};
        for (script, expected) in [
            (
                "echo 'Failed to inhibit: Access denied' >&2; exit 1",
                Some("Failed to inhibit: Access denied"),
            ),
            ("cat", None),
        ] {
            let mut child = Command::new("sh")
                .args(["-c", script])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let stderr = child.stderr.take().unwrap();
            let reaper = linux_impl::end(child).unwrap();
            assert_eq!(linux_impl::refusal(stderr).as_deref(), expected);
            reaper.join().unwrap();
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_power_request_acquires_and_drops() {
        let hold = PlatformHold::acquire().expect("PowerCreateRequest succeeds on Windows");
        drop(hold);
    }
}
