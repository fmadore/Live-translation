//! System (loopback) audio capture — the "audio coming out of the laptop" path: a remote
//! speaker on Zoom or Teams, a browser tab, a media player. Neither system needs a virtual
//! audio device:
//!
//! - **Windows** uses WASAPI loopback, which captures the render endpoint mix (every
//!   application's output), or one application's output through a process loopback client.
//!   It follows the current `wasapi` event-driven shared-stream API.
//! - **macOS** uses a Core Audio process tap (`tap.rs`): of every process playing to the
//!   selected output, or of one application and its helper processes. macOS asks once for
//!   *System Audio Recording* (`NSAudioCaptureUsageDescription` in `Info.plist`); no screen
//!   content is captured.
//! - **Linux** records the selected output's monitor source through cpal's PulseAudio host,
//!   which PipeWire serves as well (pipewire-pulse): everything played to that output, with no
//!   permission to ask for. One application's output is not offered there yet.
//! - Elsewhere it is a stub.
//!
//! Everything downstream (resampling, chunking, leveling via `CaptureState`) is shared
//! with the mic path and is exercised by tests.

use anyhow::Result;
use tokio::sync::mpsc::Sender;
use tokio_util::sync::CancellationToken;

use crate::types::AudioLevel;

/// Whether the Windows loopback decoder reads samples of this layout: 32-bit float, or 16- or
/// 32-bit integer. A pure function of the stream's format, so the open refuses any other
/// once, and the decoder's silent fallback for one is never reached in practice. Defined
/// everywhere so its table is tested on every runner, not only on Windows.
#[cfg(any(windows, test))]
fn decodes_samples(float: bool, bits: u16) -> bool {
    matches!((float, bits), (true, 32) | (false, 16 | 32))
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub fn run_system_loopback(
    _device_id: Option<String>,
    _capture: super::applications::SystemCapture,
    _target_rate: u32,
    _level_tx: Sender<AudioLevel>,
    _chunk_tx: crate::audio::sink::AudioSink,
    _cancel: &CancellationToken,
) -> Result<()> {
    anyhow::bail!("System (loopback) capture is only supported on Windows, macOS and Linux")
}

#[cfg(target_os = "linux")]
#[allow(
    clippy::needless_pass_by_value,
    reason = "the Windows build's signature, which consumes them"
)]
pub fn run_system_loopback(
    device_id: Option<String>,
    capture: super::applications::SystemCapture,
    target_rate: u32,
    level_tx: Sender<AudioLevel>,
    chunk_tx: crate::audio::sink::AudioSink,
    cancel: &CancellationToken,
) -> Result<()> {
    linux_impl::run(
        device_id.as_deref(),
        &capture,
        target_rate,
        level_tx,
        chunk_tx,
        cancel,
    )
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use std::time::Duration;

    use anyhow::{Context, Result};
    use cpal::traits::{DeviceTrait, StreamTrait};
    use tokio::sync::mpsc::Sender;
    use tokio_util::sync::CancellationToken;

    use crate::audio::applications::SystemCapture;
    use crate::audio::capture::{CaptureState, open_stream};
    use crate::audio::devices::{output_present, park_while_present, pick_monitor};
    use crate::types::{AudioLevel, Origin};

    /// How often the recorded output's presence is checked, unless the device watcher reports
    /// a change first.
    const CHECK_INTERVAL: Duration = Duration::from_secs(2);

    pub fn run(
        device_id: Option<&str>,
        capture: &SystemCapture,
        target_rate: u32,
        level_tx: Sender<AudioLevel>,
        chunk_tx: crate::audio::sink::AudioSink,
        cancel: &CancellationToken,
    ) -> Result<()> {
        // `applications::validate` refuses one application before a session starts; this
        // only holds the line should anything get past it. Never widened to the output mix.
        if let SystemCapture::Application { .. } = capture {
            anyhow::bail!("application capture is not available on Linux");
        }
        let (output, monitor) = pick_monitor(device_id)?;
        let config = monitor
            .default_input_config()
            .context("failed to read the monitor's format")?;
        let state = CaptureState::new(
            Origin::System,
            config.sample_rate(),
            target_rate,
            level_tx,
            chunk_tx,
        );
        let stream_cancel = cancel.clone();
        let (error_tx, error_rx) = std::sync::mpsc::sync_channel(1);
        let on_error = move |error: cpal::Error| {
            // An overrun is a quality notice: cpal goes on delivering buffers after it.
            if matches!(
                error.kind(),
                cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied
            ) {
                return;
            }
            // Never block the stream's callback on reporting, nor emit from it.
            let _ = error_tx.try_send(anyhow::anyhow!("system audio stream error: {error}"));
            stream_cancel.cancel();
        };
        let stream = open_stream(&monitor, config, state, on_error)?;
        stream
            .play()
            .context("failed to start system audio capture")?;
        tracing::info!(output = %output, "capturing an output's monitor");
        park_while_present(cancel, CHECK_INTERVAL, || {
            anyhow::ensure!(
                output_present(&output)?,
                crate::audio::CaptureLost::OutputDisconnected
            );
            Ok(())
        })?;
        drop(stream);
        tracing::info!("system audio capture stopped");
        match error_rx.try_recv() {
            Ok(error) => Err(error),
            Err(_) => Ok(()),
        }
    }
}

#[cfg(target_os = "macos")]
#[allow(
    clippy::needless_pass_by_value,
    reason = "the Windows build's signature, which consumes them"
)]
pub fn run_system_loopback(
    device_id: Option<String>,
    capture: super::applications::SystemCapture,
    target_rate: u32,
    level_tx: Sender<AudioLevel>,
    chunk_tx: crate::audio::sink::AudioSink,
    cancel: &CancellationToken,
) -> Result<()> {
    macos_impl::run(
        device_id.as_deref(),
        &capture,
        target_rate,
        level_tx,
        chunk_tx,
        cancel,
    )
}

#[cfg(target_os = "macos")]
mod macos_impl {
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
    use std::time::{Duration, Instant};

    use anyhow::{Context, Result};
    use tokio::sync::mpsc::Sender;
    use tokio_util::sync::CancellationToken;

    use crate::audio::applications::{ProcessGuard, SystemCapture, audio_processes};
    use crate::audio::capture::CaptureState;
    use crate::audio::devices::{output_uids, park_while_present, pick_output};
    use crate::audio::tap::{Tap, Target, playing};
    use crate::types::{AudioLevel, Origin};

    /// How often the tapped output's presence, or the captured application's processes, are
    /// checked, unless Core Audio reports a device change first.
    const CHECK_INTERVAL: Duration = Duration::from_secs(1);

    /// How long `Tap::start` may wait in Core Audio before reporting the System Audio Recording
    /// hint. A granted tap starts in a few milliseconds; waiting several seconds means
    /// `coreaudiod` is holding `AudioDeviceStart` for an unanswered or suppressed TCC prompt.
    const START_STALL_AFTER: Duration = Duration::from_secs(5);

    /// How often the start-stall watchdog checks cancellation while waiting.
    const START_POLL_STEP: Duration = Duration::from_millis(100);

    pub fn run(
        device_id: Option<&str>,
        capture: &SystemCapture,
        target_rate: u32,
        level_tx: Sender<AudioLevel>,
        chunk_tx: crate::audio::sink::AudioSink,
        cancel: &CancellationToken,
    ) -> Result<()> {
        let mut silence = SilenceWatch::new(level_tx.clone());
        let stall_tx = level_tx.clone();
        let make_state =
            |rate| CaptureState::new(Origin::System, rate, target_rate, level_tx, chunk_tx);
        match capture {
            SystemCapture::Output => {
                let uid = pick_output(device_id)?;
                let target = Target::Output { device_uid: &uid };
                let tap = start_tap_with_stall_hint(&target, make_state, &stall_tx, cancel)?;
                park_while_present(cancel, CHECK_INTERVAL, || {
                    anyhow::ensure!(
                        output_uids()?.contains(&uid),
                        crate::audio::CaptureLost::OutputDisconnected
                    );
                    silence.check(tap.take_heard(), || playing(&target), Instant::now());
                    Ok(())
                })?;
            }
            SystemCapture::Application { process } => {
                // Never widened to the output mix: no selection, or an application that has
                // gone, is a failure.
                let identity = process
                    .as_ref()
                    .context("select an application before starting capture")?;
                let guard = ProcessGuard::selected(identity)?;
                let mut objects = audio_processes(identity.pid)?;
                let mut tap = start_tap_with_stall_hint(
                    &Target::Processes(&objects),
                    make_state,
                    &stall_tx,
                    cancel,
                )?;
                tracing::info!(processes = objects.len(), "capturing one application");
                park_while_present(cancel, CHECK_INTERVAL, || {
                    anyhow::ensure!(
                        guard.running(),
                        crate::audio::CaptureLost::ApplicationClosed
                    );
                    // A helper that starts playing later (a browser's audio service) joins.
                    let now = audio_processes(identity.pid)?;
                    if now != objects {
                        tap.set_processes(&now)?;
                        tracing::info!(
                            processes = now.len(),
                            "captured application's processes changed"
                        );
                        objects = now;
                    }
                    silence.check(
                        tap.take_heard(),
                        || playing(&Target::Processes(&objects)),
                        Instant::now(),
                    );
                    Ok(())
                })?;
            }
        }
        tracing::info!("Core Audio tap capture stopped");
        Ok(())
    }

    /// Start a Core Audio tap while watching for a stalled `AudioDeviceStart`.
    ///
    /// On macOS, when System Audio Recording permission is unanswered — or suppressed by the OS
    /// without showing a dialog — `coreaudiod` blocks `AudioDeviceStart` inside `Tap::start` for
    /// up to ~90 seconds, so the main loop's [`SilenceWatch`] is never reached. While `Tap::start`
    /// is running, a short-lived watchdog waits [`START_STALL_AFTER`] and then emits `silenced`
    /// meter events so the interface names the System Settings pane to check. Dropping the
    /// channel as soon as `Tap::start` returns wakes and ends the watchdog immediately.
    fn start_tap_with_stall_hint(
        target: &Target<'_>,
        make_state: impl FnOnce(u32) -> CaptureState,
        level_tx: &Sender<AudioLevel>,
        cancel: &CancellationToken,
    ) -> Result<Tap> {
        let (done_tx, done_rx) = mpsc::channel::<()>();
        let watch_tx = level_tx.clone();
        let watch_cancel = cancel.clone();
        let _ = std::thread::Builder::new()
            .name("tap-start-watch".into())
            .spawn(move || {
                watch_tap_start(
                    &done_rx,
                    &watch_tx,
                    &watch_cancel,
                    START_STALL_AFTER,
                    CHECK_INTERVAL,
                    START_POLL_STEP,
                );
            });
        let result = Tap::start(target, make_state);
        drop(done_tx);
        result
    }

    /// Wait up to `stall_after` for `done_rx` to close; if it has not closed and `cancel` is not
    /// set, send `silenced` system-audio levels every `pulse_every` until either happens.
    fn watch_tap_start(
        done_rx: &Receiver<()>,
        level_tx: &Sender<AudioLevel>,
        cancel: &CancellationToken,
        stall_after: Duration,
        pulse_every: Duration,
        poll_step: Duration,
    ) {
        if !wait_while_stalled(done_rx, cancel, stall_after, poll_step) {
            return;
        }
        tracing::warn!(
            ?stall_after,
            "Core Audio tap start is still waiting; System Audio Recording permission may be \
             pending or suppressed"
        );
        loop {
            let _ = level_tx.try_send(AudioLevel {
                source: Origin::System,
                rms: 0.0,
                peak: 0.0,
                silenced: true,
            });
            if !wait_while_stalled(done_rx, cancel, pulse_every, poll_step) {
                return;
            }
        }
    }

    /// Returns `true` if the full `duration` elapsed with `done_rx` still open and `cancel` unset.
    fn wait_while_stalled(
        done_rx: &Receiver<()>,
        cancel: &CancellationToken,
        duration: Duration,
        poll_step: Duration,
    ) -> bool {
        let deadline = Instant::now() + duration;
        loop {
            if cancel.is_cancelled() {
                return false;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return true;
            }
            match done_rx.recv_timeout(remaining.min(poll_step)) {
                Ok(()) | Err(RecvTimeoutError::Disconnected) => return false,
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
    }

    /// How long something must play while the tap delivers only exact zeros before the meter
    /// says so. Long enough that a sound starting between two checks, or a stream that opens
    /// a moment before it carries audio, never trips it.
    const SILENCED_AFTER: Duration = Duration::from_secs(3);

    /// Tells a tap macOS keeps silent from one with nothing to copy. A refused (or not yet
    /// answered) System Audio Recording permission does not fail the tap: it runs and delivers
    /// zeros, which on their own look exactly like a quiet room. So while another process is
    /// playing into what is tapped and not one non-zero sample has arrived for
    /// [`SILENCED_AFTER`], each check sends a level marked `silenced`, which the interface
    /// shows as the permission to look at. Real sound clears it at once, and for the rest of
    /// the capture: one non-zero sample shows the permission was granted, so a later stretch of
    /// zeros (a pause in a call whose app keeps its output running) is silence, not a refusal.
    pub(super) struct SilenceWatch {
        level_tx: Sender<AudioLevel>,
        /// Whether the tap has delivered a non-zero sample since this capture started.
        ever_heard: bool,
        /// Since when something has been playing with nothing heard; `None` otherwise.
        quiet_since: Option<Instant>,
        warned: bool,
        /// The last (heard, playing) pair, so the log says when it changes and not every second.
        last: Option<(bool, bool)>,
    }

    impl SilenceWatch {
        pub(super) fn new(level_tx: Sender<AudioLevel>) -> Self {
            Self {
                level_tx,
                ever_heard: false,
                quiet_since: None,
                warned: false,
                last: None,
            }
        }

        /// One check: whether the tap heard anything since the last one, and (only asked while
        /// it has never heard anything) whether anything is playing.
        pub(super) fn check(&mut self, heard: bool, playing: impl FnOnce() -> bool, now: Instant) {
            self.ever_heard |= heard;
            let playing = !self.ever_heard && playing();
            let state = (heard, playing);
            if self.last != Some(state) {
                tracing::debug!(heard, playing, "system capture signal");
                self.last = Some(state);
            }
            if !playing {
                self.quiet_since = None;
                return;
            }
            let since = *self.quiet_since.get_or_insert(now);
            if now.duration_since(since) < SILENCED_AFTER {
                return;
            }
            if !self.warned {
                self.warned = true;
                tracing::warn!(
                    "sound is playing but the tap delivers only silence; System Audio Recording \
                     may be refused"
                );
            }
            let _ = self.level_tx.try_send(AudioLevel {
                source: Origin::System,
                rms: 0.0,
                peak: 0.0,
                silenced: true,
            });
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn watch() -> (SilenceWatch, tokio::sync::mpsc::Receiver<AudioLevel>) {
            let (tx, rx) = tokio::sync::mpsc::channel(16);
            (SilenceWatch::new(tx), rx)
        }

        #[test]
        fn playing_into_a_silent_tap_is_reported_after_a_few_seconds() {
            let (mut watch, mut rx) = watch();
            let start = Instant::now();
            for second in 0..3 {
                watch.check(false, || true, start + Duration::from_secs(second));
            }
            assert!(rx.try_recv().is_err(), "reported before {SILENCED_AFTER:?}");
            watch.check(false, || true, start + Duration::from_secs(3));
            let level = rx.try_recv().expect("a silenced level");
            assert!(level.silenced);
            assert_eq!(level.source, Origin::System);
        }

        #[test]
        fn a_quiet_room_or_real_sound_is_never_reported() {
            let (mut watch, mut rx) = watch();
            let start = Instant::now();
            for second in 0..10 {
                // Nothing playing: zeros are what the tap should deliver.
                watch.check(false, || false, start + Duration::from_secs(second));
            }
            for second in 10..20 {
                // Something playing, and heard.
                watch.check(true, || true, start + Duration::from_secs(second));
            }
            assert!(rx.try_recv().is_err());
        }

        /// #232: a call app that keeps its output running while everyone is quiet used to bring
        /// the permission hint back mid-meeting, although sound had already come through.
        #[test]
        fn silence_after_real_sound_is_never_reported() {
            let (mut watch, mut rx) = watch();
            let start = Instant::now();
            watch.check(false, || true, start);
            watch.check(false, || true, start + Duration::from_secs(2));
            watch.check(true, || true, start + Duration::from_secs(3));
            for second in 4..120 {
                watch.check(false, || true, start + Duration::from_secs(second));
            }
            assert!(rx.try_recv().is_err());
        }

        /// Until something is heard, the hint still comes, the wait starting again whenever
        /// nothing plays for a moment.
        #[test]
        fn a_capture_that_never_heard_anything_is_still_reported_after_a_pause() {
            let (mut watch, mut rx) = watch();
            let start = Instant::now();
            watch.check(false, || true, start);
            watch.check(false, || false, start + Duration::from_secs(2));
            watch.check(false, || true, start + Duration::from_secs(4));
            watch.check(false, || true, start + Duration::from_secs(6));
            assert!(
                rx.try_recv().is_err(),
                "the wait starts again after a pause"
            );
            watch.check(false, || true, start + Duration::from_secs(7));
            assert!(rx.try_recv().expect("a silenced level").silenced);
        }

        #[test]
        fn stalled_tap_start_reports_silenced_hint_until_tap_finishes() {
            let (done_tx, done_rx) = mpsc::channel::<()>();
            let (level_tx, mut level_rx) = tokio::sync::mpsc::channel(16);
            let cancel = CancellationToken::new();
            let watch_cancel = cancel.clone();
            let handle = std::thread::spawn(move || {
                watch_tap_start(
                    &done_rx,
                    &level_tx,
                    &watch_cancel,
                    Duration::from_millis(30),
                    Duration::from_millis(20),
                    Duration::from_millis(5),
                );
            });
            // Wait long enough for the stall threshold to fire at least once.
            std::thread::sleep(Duration::from_millis(80));
            drop(done_tx);
            handle.join().expect("watchdog exits cleanly");
            let level = level_rx.try_recv().expect("silenced hint emitted on stall");
            assert!(level.silenced);
            assert_eq!(level.source, Origin::System);
            assert_eq!(level.rms, 0.0);
        }

        #[test]
        fn fast_tap_start_emits_no_silenced_hint() {
            let (done_tx, done_rx) = mpsc::channel::<()>();
            let (level_tx, mut level_rx) = tokio::sync::mpsc::channel(16);
            let cancel = CancellationToken::new();
            drop(done_tx);
            watch_tap_start(
                &done_rx,
                &level_tx,
                &cancel,
                Duration::from_secs(5),
                Duration::from_secs(1),
                Duration::from_millis(10),
            );
            assert!(level_rx.try_recv().is_err());
        }

        #[test]
        fn cancelled_tap_start_exits_without_emitting_hint() {
            let (_done_tx, done_rx) = mpsc::channel::<()>();
            let (level_tx, mut level_rx) = tokio::sync::mpsc::channel(16);
            let cancel = CancellationToken::new();
            cancel.cancel();
            watch_tap_start(
                &done_rx,
                &level_tx,
                &cancel,
                Duration::from_secs(5),
                Duration::from_secs(1),
                Duration::from_millis(10),
            );
            assert!(level_rx.try_recv().is_err());
        }
    }
}

#[cfg(windows)]
#[allow(
    clippy::needless_pass_by_value,
    reason = "shared signature across platform implementations; owns the capture senders"
)]
pub fn run_system_loopback(
    device_id: Option<String>,
    capture: super::applications::SystemCapture,
    target_rate: u32,
    level_tx: Sender<AudioLevel>,
    chunk_tx: crate::audio::sink::AudioSink,
    cancel: &CancellationToken,
) -> Result<()> {
    windows_impl::run(
        device_id.as_deref(),
        &capture,
        target_rate,
        &level_tx,
        &chunk_tx,
        cancel,
    )
}

#[cfg(windows)]
mod windows_impl {
    use std::collections::VecDeque;
    use std::time::{Duration, Instant};

    use anyhow::{Context, Result};
    use tokio::sync::mpsc::Sender;
    use tokio_util::sync::CancellationToken;
    use wasapi::{DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

    use crate::audio::applications::{ProcessGuard, ProcessIdentity, SystemCapture};
    use crate::audio::capture::CaptureState;
    use crate::audio::com::Apartment;
    use crate::audio::devices::{PresenceCheck, REOPEN_DELAYS, reopen_with_backoff};
    use crate::types::{AudioLevel, Origin};

    /// `wasapi`'s fallible calls return `Box<dyn Error>`, which is neither `Send` nor
    /// `Sync` and so cannot flow into `anyhow` through `?` or `.context()`. This bridges
    /// them by stringifying the error behind a static context message.
    trait WasapiCtx<T> {
        fn ctx(self, msg: &'static str) -> Result<T>;
    }

    impl<T, E: std::fmt::Display> WasapiCtx<T> for std::result::Result<T, E> {
        fn ctx(self, msg: &'static str) -> Result<T> {
            self.map_err(|e| anyhow::anyhow!("{msg}: {e}"))
        }
    }

    /// Sentinel indicating the default render endpoint changed while capturing system default.
    #[derive(Debug)]
    struct DefaultOutputChanged;

    impl std::fmt::Display for DefaultOutputChanged {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("default output device changed")
        }
    }

    impl std::error::Error for DefaultOutputChanged {}

    /// A running loopback stream. One value, so that closing it releases every COM object it
    /// holds at once: a driver switching Bluetooth profiles may not open the device again while
    /// an old client is alive.
    struct Loopback {
        source: Source,
        event: wasapi::Handle,
        reader: Reader,
        active_id: Option<String>,
    }

    impl Loopback {
        /// Stop the stream and release the device, before anything opens it again.
        fn close(self) {
            let _ = self.source.client.stop_stream();
        }
    }

    /// The failure to report when a lost stream could not be opened again. A default that
    /// changed is why it was reopened, not what went wrong; any other interruption is the cause,
    /// and may have a sentence of its own (a disconnected output).
    fn recovery_failure(interruption: anyhow::Error, reopening: anyhow::Error) -> anyhow::Error {
        if interruption.is::<DefaultOutputChanged>() {
            reopening
        } else {
            interruption
        }
    }

    fn open_loopback(device_id: Option<&str>, capture: &SystemCapture) -> Result<Loopback> {
        let mut source = match capture {
            SystemCapture::Output => Source::output(device_id.map(str::to_owned))?,
            SystemCapture::Application { process } => Source::application(process.clone())?,
        };
        let active_id = source.device.as_ref().and_then(|d| d.get_id().ok());
        let (event, reader) = start(&mut source.client, &source.format)?;
        Ok(Loopback {
            source,
            event,
            reader,
            active_id,
        })
    }

    pub fn run(
        device_id: Option<&str>,
        capture: &SystemCapture,
        target_rate: u32,
        level_tx: &Sender<AudioLevel>,
        chunk_tx: &crate::audio::sink::AudioSink,
        cancel: &CancellationToken,
    ) -> Result<()> {
        // COM must be initialised on the capture thread, and left only after every COM
        // object below is released.
        let _apartment = Apartment::mta().context("failed to initialise COM (MTA)")?;

        let follow_default = matches!(capture, SystemCapture::Output) && device_id.is_none();
        let mut active = open_loopback(device_id, capture)?;

        loop {
            let mut state = CaptureState::new(
                Origin::System,
                active.reader.rate,
                target_rate,
                level_tx.clone(),
                chunk_tx.clone(),
            );
            // The loop wakes on every device period (~100 Hz); the endpoint's state only needs
            // asking when Windows reports a change, or once a second in case it did not.
            let mut presence = PresenceCheck::new(Duration::from_secs(1));

            let loop_error: Option<anyhow::Error> = loop {
                if cancel.is_cancelled() {
                    break None;
                }
                if let Err(error) = ensure_present(
                    active.source.device.as_ref(),
                    active.active_id.as_deref(),
                    follow_default,
                    active.source.process.as_ref(),
                    &mut presence,
                ) {
                    break Some(error);
                }
                if let Err(error) = active.reader.drain(&mut state) {
                    break Some(error);
                }

                // Wake on the audio event; short timeout keeps cancellation responsive.
                if active.event.wait_for_event(100).is_err() {
                    // Timeout — loop and re-check cancellation.
                }
            };

            active.close();
            drop(state);

            let Some(error) = loop_error else {
                tracing::info!("WASAPI loopback capture stopped");
                return Ok(());
            };
            if cancel.is_cancelled() {
                tracing::info!("WASAPI loopback capture stopped");
                return Ok(());
            }
            // Application exit is never widened or retried.
            if matches!(capture, SystemCapture::Application { .. }) {
                return Err(error);
            }

            if error.is::<DefaultOutputChanged>() {
                tracing::info!("default audio output changed; rebinding WASAPI loopback");
                match open_loopback(device_id, capture) {
                    Ok(reopened) => {
                        active = reopened;
                        continue;
                    }
                    Err(reopen_err) => {
                        tracing::warn!(
                            "immediate rebind to new default output failed ({reopen_err:#}); retrying"
                        );
                    }
                }
            } else {
                tracing::warn!("WASAPI loopback interrupted ({error:#}); attempting recovery");
            }

            match reopen_with_backoff(cancel, REOPEN_DELAYS, || open_loopback(device_id, capture)) {
                Ok(Some(reopened)) => {
                    tracing::info!("WASAPI loopback recovered");
                    active = reopened;
                }
                Ok(None) => {
                    tracing::info!("WASAPI loopback stopped during recovery");
                    return Ok(());
                }
                Err(reopening) => return Err(recovery_failure(error, reopening)),
            }
        }
    }

    /// How much audio the endpoint buffer holds, in 100 ns units: 200 ms. It used to be the
    /// device's minimum period, a few milliseconds, so a capture thread that woke one period
    /// late (starved by local Whisper's busy workers, say) found the buffer already full and
    /// lost what came next. 200 ms rides out a long stall; the event still fires every period,
    /// so it adds no latency.
    const BUFFER_DURATION_HNS: i64 = 2_000_000;

    /// The most packets one wake reads before looking at cancellation again. A buffer of
    /// `BUFFER_DURATION_HNS` holds about twenty 10 ms packets, so this only bounds a device
    /// that never stops reporting one.
    const MAX_PACKETS_PER_WAKE: usize = 64;

    /// What loopback captures, and the client and format it opens with.
    struct Source {
        /// The output endpoint, watched for removal. `None` when capturing an application.
        device: Option<wasapi::Device>,
        /// The captured application, watched for exit. `None` when capturing an output.
        process: Option<ProcessGuard>,
        client: wasapi::AudioClient,
        format: WaveFormat,
    }

    impl Source {
        /// The mix of every application playing to the selected output, or the default one.
        fn output(device_id: Option<String>) -> Result<Self> {
            let enumerator = DeviceEnumerator::new().ctx("failed to create device enumerator")?;
            let device = match device_id {
                // An id Windows no longer knows is an output that has gone: the operator
                // gets the sentence for that, as when it goes mid-session, and the log keeps
                // what Windows said.
                Some(id) => enumerator.get_device(&id).map_err(|error| {
                    tracing::warn!(%error, "selected output device unavailable");
                    crate::audio::CaptureLost::OutputDisconnected
                })?,
                None => enumerator
                    .get_default_device(Direction::Render)
                    .ctx("no default render device")?,
            };
            anyhow::ensure!(
                device.get_direction() == Direction::Render,
                "selected device is not an output endpoint"
            );
            let client = device
                .get_iaudioclient()
                .ctx("failed to get IAudioClient")?;
            let format = client.get_mixformat().ctx("failed to get mix format")?;
            Ok(Self {
                device: Some(device),
                process: None,
                client,
                format,
            })
        }

        /// One application's output, through a process loopback client.
        fn application(process: Option<ProcessIdentity>) -> Result<Self> {
            let identity = process.context("select an application before starting capture")?;
            let guard = ProcessGuard::selected(&identity)?;
            let client = wasapi::AudioClient::new_application_loopback_client(identity.pid, true)
                .ctx("failed to capture selected application")?;
            // Process clients have no device mix format.
            let format = WaveFormat::new(32, 32, SampleType::Float, 48000, 2, None);
            Ok(Self {
                device: None,
                process: Some(guard),
                client,
                format,
            })
        }
    }

    /// Log the stream's format, then initialise `client` for event-driven shared capture and
    /// start it. Returns the event that signals each period and the reader for its packets.
    fn start(
        client: &mut wasapi::AudioClient,
        format: &WaveFormat,
    ) -> Result<(wasapi::Handle, Reader)> {
        let in_rate = format.get_samplespersec();
        let channels = usize::from(format.get_nchannels());
        let bits = format.get_bitspersample();
        let sample_type = format.get_subformat().unwrap_or(SampleType::Float);

        tracing::info!(
            in_rate,
            channels,
            bits,
            ?sample_type,
            "starting WASAPI loopback capture"
        );

        // Refused here, once, as a system-capture failure: decoded, it would only ever be
        // silence while the source reported Running.
        anyhow::ensure!(
            super::decodes_samples(matches!(sample_type, SampleType::Float), bits),
            "unsupported loopback sample format: {sample_type:?}/{bits}-bit"
        );

        // Loopback = render endpoint opened for capture.
        let mode = StreamMode::EventsShared {
            autoconvert: true,
            buffer_duration_hns: BUFFER_DURATION_HNS,
        };
        client
            .initialize_client(format, Direction::Capture, mode, None)
            .ctx("failed to initialise loopback client")?;

        let event = client
            .set_get_eventhandle()
            .ctx("failed to set event handle")?;
        let capture = client
            .get_audiocaptureclient()
            .ctx("failed to get capture client")?;

        client
            .start_stream()
            .ctx("failed to start loopback stream")?;

        let reader = Reader {
            capture,
            rate: in_rate,
            channels,
            bits,
            sample_type,
            raw: VecDeque::new(),
            frame: Vec::new(),
            discontinuities: Discontinuities::default(),
        };
        Ok((event, reader))
    }

    /// Fail once what is being captured has gone, or signal [`DefaultOutputChanged`] when
    /// capturing the system default (`follow_default`) and Windows switched the default render
    /// endpoint (for example when Bluetooth headphones connect mid-meeting). An explicitly
    /// chosen output stays pinned to that endpoint.
    fn ensure_present(
        device: Option<&wasapi::Device>,
        active_id: Option<&str>,
        follow_default: bool,
        process: Option<&ProcessGuard>,
        presence: &mut PresenceCheck,
    ) -> Result<()> {
        if presence.due() {
            if follow_default
                && let Some(active) = active_id
                && let Ok(enumerator) = DeviceEnumerator::new()
                && let Ok(default) = enumerator.get_default_device(Direction::Render)
                && let Ok(default_id) = default.get_id()
                && default_id != active
            {
                return Err(anyhow::Error::new(DefaultOutputChanged));
            }
            anyhow::ensure!(
                device.is_none_or(|d| matches!(d.get_state(), Ok(wasapi::DeviceState::Active))),
                crate::audio::CaptureLost::OutputDisconnected
            );
        }
        anyhow::ensure!(
            process.is_none_or(ProcessGuard::running),
            crate::audio::CaptureLost::ApplicationClosed
        );
        Ok(())
    }

    /// The capture side of a started stream, with the layout of its samples and buffers
    /// reused across wakes.
    struct Reader {
        capture: wasapi::AudioCaptureClient,
        rate: u32,
        channels: usize,
        bits: u16,
        sample_type: SampleType,
        raw: VecDeque<u8>,
        frame: Vec<f32>,
        discontinuities: Discontinuities,
    }

    impl Reader {
        /// Decode every packet the endpoint holds and feed each to `state`.
        /// `read_from_device_to_deque` reads one packet per call, so reading once per wake
        /// fell behind for good after any wake that came late: the backlog never cleared and
        /// the buffer overflowed. So this reads until `get_next_packet_size` reports none.
        fn drain(&mut self, state: &mut CaptureState) -> Result<()> {
            for _ in 0..MAX_PACKETS_PER_WAKE {
                let waiting = self
                    .capture
                    .get_next_packet_size()
                    .ctx("failed to query loopback packet size")?;
                // `None` only in exclusive mode, which loopback never opens.
                if waiting.unwrap_or(0) == 0 {
                    break;
                }
                let info = self
                    .capture
                    .read_from_device_to_deque(&mut self.raw)
                    .ctx("failed to read loopback buffer")?;
                if info.flags.data_discontinuity
                    && let Some(earlier) = self.discontinuities.note(Instant::now())
                {
                    tracing::warn!(
                        "loopback capture lost audio (data discontinuity; {earlier} more \
                         since the last report)"
                    );
                }
                self.forward_packet(info.flags.silent, state);
            }
            Ok(())
        }

        /// Decode the packet just read into `raw` and feed it to `state`.
        fn forward_packet(&mut self, silent: bool, state: &mut CaptureState) {
            if self.raw.is_empty() {
                return;
            }
            zero_if_silent(&mut self.raw, silent);
            self.frame.clear();
            decode_interleaved(&mut self.raw, self.sample_type, self.bits, &mut self.frame);
            self.raw.clear();
            state.push_samples(&self.frame, self.channels);
        }
    }

    /// A packet flagged `AUDCLNT_BUFFERFLAGS_SILENT` is to be read as silence whatever its
    /// buffer holds: Windows does not promise to have written the samples. All-zero bytes are
    /// silence in every format `decode_interleaved` reads, the float one included.
    fn zero_if_silent(raw: &mut VecDeque<u8>, silent: bool) {
        if silent {
            raw.iter_mut().for_each(|byte| *byte = 0);
        }
    }

    /// How often a data discontinuity is reported. One means audio was lost, which matters
    /// when someone asks why the captions skipped; a starved thread can produce one per
    /// packet, which would bury everything else in the log.
    const DISCONTINUITY_REPORT_INTERVAL: Duration = Duration::from_secs(10);

    /// Rate-limits the discontinuity report.
    #[derive(Debug, Default)]
    struct Discontinuities {
        last_report: Option<Instant>,
        /// Seen since the last report, and not reported yet.
        unreported: u32,
    }

    impl Discontinuities {
        /// Record one at `now`. When it is time to report, how many came between the last
        /// report and this one (zero for the first).
        fn note(&mut self, now: Instant) -> Option<u32> {
            let due = self.last_report.is_none_or(|last| {
                now.saturating_duration_since(last) >= DISCONTINUITY_REPORT_INTERVAL
            });
            if !due {
                self.unreported = self.unreported.saturating_add(1);
                return None;
            }
            self.last_report = Some(now);
            Some(std::mem::take(&mut self.unreported))
        }
    }

    /// Decode raw interleaved endpoint bytes into f32 samples in [-1, 1].
    /// `make_contiguous` rotates the deque in place instead of copying it out. Reads the
    /// layouts `decodes_samples` accepts; `start` refuses any other.
    fn decode_interleaved(bytes: &mut VecDeque<u8>, ty: SampleType, bits: u16, out: &mut Vec<f32>) {
        let buf: &[u8] = bytes.make_contiguous();
        match (ty, bits) {
            (SampleType::Float, 32) => {
                for c in buf.as_chunks::<4>().0 {
                    out.push(f32::from_le_bytes(*c));
                }
            }
            (SampleType::Int, 16) => {
                for c in buf.as_chunks::<2>().0 {
                    out.push(f32::from(i16::from_le_bytes(*c)) / 32768.0);
                }
            }
            (SampleType::Int, 32) => {
                for c in buf.as_chunks::<4>().0 {
                    let v = i32::from_le_bytes(*c);
                    out.push(v as f32 / 2_147_483_648.0);
                }
            }
            (_, b) => {
                // Unreachable after `start`'s check: silence of the right length rather than a
                // panic, and no log line, as this would run a hundred times a second.
                let bytes_per = (b / 8).max(1) as usize;
                for _ in 0..(buf.len() / bytes_per) {
                    out.push(0.0);
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn decode(bytes: &[u8], ty: SampleType, bits: u16) -> Vec<f32> {
            let mut raw: VecDeque<u8> = bytes.iter().copied().collect();
            let mut out = Vec::new();
            decode_interleaved(&mut raw, ty, bits, &mut out);
            out
        }

        fn bytes<const N: usize>(samples: impl IntoIterator<Item = [u8; N]>) -> Vec<u8> {
            samples.into_iter().flatten().collect()
        }

        /// #372: after a default switch, the error to show is why the new output would not open;
        /// a disconnected output keeps its own sentence.
        #[test]
        fn a_failed_recovery_reports_what_went_wrong() {
            let reopening = || anyhow::anyhow!("failed to initialise loopback client");
            let failure = recovery_failure(anyhow::Error::new(DefaultOutputChanged), reopening());
            assert_eq!(failure.to_string(), reopening().to_string());
            let lost = anyhow::Error::new(crate::audio::CaptureLost::OutputDisconnected);
            let failure = recovery_failure(lost, reopening());
            assert!(failure.is::<crate::audio::CaptureLost>());
        }

        #[test]
        fn float_samples_are_read_as_they_are() {
            let input = [0.0_f32, 0.5, -1.0, 1.0, -0.25];
            let raw = bytes(input.map(f32::to_le_bytes));
            assert_eq!(decode(&raw, SampleType::Float, 32), input);
        }

        #[test]
        fn integer_samples_are_scaled_into_the_unit_range() {
            for (raw, bits, expected) in [
                (
                    bytes([0_i16, 16384, -32768, 32767].map(i16::to_le_bytes)),
                    16,
                    vec![0.0, 0.5, -1.0, 32767.0 / 32768.0],
                ),
                (
                    bytes([0_i32, 1 << 30, i32::MIN].map(i32::to_le_bytes)),
                    32,
                    vec![0.0, 0.5, -1.0],
                ),
            ] {
                assert_eq!(decode(&raw, SampleType::Int, bits), expected, "{bits}-bit");
            }
            // The largest i32 is not quite 1.0, but f32 cannot tell.
            let top = decode(&i32::MAX.to_le_bytes(), SampleType::Int, 32);
            assert!((top[0] - 1.0).abs() < 1e-6, "{top:?}");
        }

        /// A trailing partial sample is dropped rather than read past.
        #[test]
        fn a_partial_sample_is_left_out() {
            let mut raw = bytes([0.5_f32].map(f32::to_le_bytes));
            raw.extend([1, 2]);
            assert_eq!(decode(&raw, SampleType::Float, 32), [0.5]);
            assert_eq!(decode(&[0, 64, 7], SampleType::Int, 16), [0.5]);
        }

        /// An unexpected format gives silence of the right length, never a panic.
        #[test]
        fn an_unknown_format_decodes_to_silence_of_the_same_length() {
            for (ty, bits, len, samples) in [
                (SampleType::Int, 24, 12, 4),
                (SampleType::Float, 64, 16, 2),
                (SampleType::Int, 8, 5, 5),
                // A zero bit depth counts as one byte per sample rather than dividing by zero.
                (SampleType::Int, 0, 3, 3),
            ] {
                // `start` refuses every one of these before a packet is read.
                assert!(!super::super::decodes_samples(
                    matches!(ty, SampleType::Float),
                    bits
                ));
                assert_eq!(
                    decode(&vec![0x7f; len], ty, bits),
                    vec![0.0; samples],
                    "{ty:?}/{bits}"
                );
            }
        }

        #[test]
        fn a_silent_packet_is_zeroed_whatever_its_buffer_holds() {
            let loud = bytes([1.0_f32, -1.0].map(f32::to_le_bytes));
            let mut raw: VecDeque<u8> = loud.iter().copied().collect();
            zero_if_silent(&mut raw, true);
            assert_eq!(raw.len(), loud.len(), "the packet keeps its length");
            let mut out = Vec::new();
            decode_interleaved(&mut raw, SampleType::Float, 32, &mut out);
            assert_eq!(out, [0.0, 0.0]);

            // A packet that is not flagged is left alone.
            let mut raw: VecDeque<u8> = loud.iter().copied().collect();
            zero_if_silent(&mut raw, false);
            assert_eq!(raw.iter().copied().collect::<Vec<_>>(), loud);
        }

        #[test]
        fn discontinuities_are_reported_at_most_once_per_interval_with_a_count() {
            let start = Instant::now();
            let at = |ms: u64| start + Duration::from_millis(ms);
            let mut seen = Discontinuities::default();
            // The first is reported at once.
            assert_eq!(seen.note(at(0)), Some(0));
            // A starved thread's burst is counted, not logged.
            for ms in [10, 20, 30, 9_999] {
                assert_eq!(seen.note(at(ms)), None);
            }
            // The next report carries the count, which then starts again.
            assert_eq!(seen.note(at(10_000)), Some(4));
            assert_eq!(seen.note(at(10_001)), None);
            assert_eq!(seen.note(at(25_000)), Some(1));
        }
    }
}

#[cfg(test)]
mod format_tests {
    use super::decodes_samples;

    #[test]
    fn only_the_three_layouts_the_decoder_reads_are_accepted() {
        assert!(decodes_samples(true, 32));
        assert!(decodes_samples(false, 16));
        assert!(decodes_samples(false, 32));
        for (float, bits) in [
            (true, 16),
            (true, 24),
            (true, 64),
            (false, 8),
            (false, 24),
            (false, 0),
        ] {
            assert!(!decodes_samples(float, bits), "float {float}, {bits}-bit");
        }
    }
}

/// Against a live sound server, so ignored by default; CI has none. With something playing
/// to the default output, run `cargo test --all-features -- --ignored live_sound_server`.
#[cfg(all(test, target_os = "linux"))]
mod live_sound_server {
    use std::time::Duration;

    use tokio::sync::mpsc::channel;
    use tokio_util::sync::CancellationToken;

    use crate::audio::applications::SystemCapture;

    #[test]
    #[ignore = "needs a PulseAudio or PipeWire server with audio playing"]
    fn records_what_plays_to_the_default_output() {
        let outputs = crate::audio::devices::list_outputs().unwrap();
        assert!(
            outputs.iter().any(|output| output.is_default),
            "{outputs:?}"
        );
        let microphones = crate::audio::list_input_devices().unwrap();
        assert!(
            microphones
                .iter()
                .all(|input| !input.id.ends_with(crate::audio::MONITOR_SUFFIX)),
            "{microphones:?}"
        );

        let (level_tx, mut levels) = channel(64);
        let (chunk_tx, mut chunks) = channel(64);
        let cancel = CancellationToken::new();
        let stop = cancel.clone();
        let timer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(3000));
            stop.cancel();
        });
        super::run_system_loopback(
            None,
            SystemCapture::Output,
            16_000,
            level_tx,
            chunk_tx.into(),
            &cancel,
        )
        .unwrap();
        timer.join().unwrap();

        let mut received = 0;
        while let Ok(chunk) = chunks.try_recv() {
            assert_eq!(chunk.pcm_le.len(), 2 * crate::audio::chunk_samples(16_000));
            received += 1;
        }
        let mut peak = 0f32;
        while let Ok(level) = levels.try_recv() {
            peak = peak.max(level.peak);
        }
        // A second of the three at least: the stream starts after the server says so, which
        // can take a second of its own.
        assert!(received >= 10, "only {received} chunks in 3 s");
        assert!(peak > 0.05, "nothing heard (peak {peak})");
    }

    #[test]
    #[ignore = "needs a PulseAudio or PipeWire server"]
    fn an_output_that_is_not_there_is_reported_as_disconnected() {
        let error = crate::audio::devices::pick_monitor(Some("pulseaudio:no-such-output"))
            .err()
            .unwrap();
        assert_eq!(
            error.downcast_ref::<crate::audio::CaptureLost>(),
            Some(&crate::audio::CaptureLost::OutputDisconnected)
        );
    }
}
