//! Endpoint discovery and notification forwarding. COM callbacks only try-send a wakeup;
//! enumeration and webview IPC never run on Windows' notification or audio callbacks.
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::types::AudioDevice;

/// Bumped each time Windows reports an endpoint change, after the watcher's debounce.
static CHANGES: AtomicU64 = AtomicU64::new(0);

fn note_change() {
    CHANGES.fetch_add(1, Ordering::Relaxed);
}

/// Paces a capture thread's check that its endpoint still exists. The check runs straight
/// after Windows reports a device change and otherwise every `fallback`, which covers a
/// watcher that could not register. Before this, the microphone re-enumerated every input
/// once a second and loopback asked for its endpoint's state on every audio wake.
pub struct PresenceCheck {
    seen: u64,
    last: Instant,
    fallback: Duration,
}

impl PresenceCheck {
    pub fn new(fallback: Duration) -> Self {
        Self {
            seen: CHANGES.load(Ordering::Relaxed),
            last: Instant::now(),
            fallback,
        }
    }

    /// Whether to check now. Answering yes starts the next interval.
    pub fn due(&mut self) -> bool {
        let changes = CHANGES.load(Ordering::Relaxed);
        if changes == self.seen && self.last.elapsed() < self.fallback {
            return false;
        }
        self.seen = changes;
        self.last = Instant::now();
        true
    }
}

/// How often a parked capture thread wakes to look at its cancellation token.
pub(super) const PARK_STEP: Duration = Duration::from_millis(100);

/// How a presence check failed that says nothing of what is being captured: the system did not
/// answer it, or gave an answer that could not be read. Shown as the error it holds.
#[derive(Debug)]
pub(super) struct Inconclusive(pub(super) anyhow::Error);

impl std::fmt::Display for Inconclusive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:#}", self.0)
    }
}

impl std::error::Error for Inconclusive {}

/// How many checks in a row may be [`Inconclusive`] before the capture is taken for lost.
const INCONCLUSIVE_CHECKS: u32 = 3;

/// Park a capture thread while its stream runs, until `cancel` fires. `check` runs straight
/// after a device change and otherwise every `fallback` (see [`PresenceCheck`]); the error it
/// returns, when what is being captured has gone, ends the wait. An [`Inconclusive`] one does
/// only once it has been the answer [`INCONCLUSIVE_CHECKS`] times in a row.
pub fn park_while_present(
    cancel: &tokio_util::sync::CancellationToken,
    fallback: Duration,
    mut check: impl FnMut() -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let mut presence = PresenceCheck::new(fallback);
    let mut inconclusive = 0;
    while !cancel.is_cancelled() {
        std::thread::sleep(PARK_STEP);
        if !presence.due() {
            continue;
        }
        match check() {
            Err(error) if error.is::<Inconclusive>() && inconclusive + 1 < INCONCLUSIVE_CHECKS => {
                inconclusive += 1;
                tracing::warn!("could not check what is being captured: {error}");
            }
            checked => {
                checked?;
                inconclusive = 0;
            }
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub use linux_impl::{list_outputs, output_and_default, pick_monitor};

#[cfg(target_os = "linux")]
mod linux_impl {
    use anyhow::{Context, Result};
    use cpal::traits::{DeviceTrait, HostTrait};

    use super::AudioDevice;
    use crate::audio::host;

    /// The host when it is the PulseAudio one, which a PulseAudio or PipeWire server gives;
    /// `None` on a system with ALSA alone.
    fn pulse(host: &cpal::Host) -> Option<&cpal::Host> {
        (host.id() == cpal::HostId::PulseAudio).then_some(host)
    }

    /// The outputs whose monitor the system-audio source records, as cpal's PulseAudio host
    /// lists them (`pulseaudio:<sink name>`), which `pick_monitor` takes back. Empty when there
    /// is no PulseAudio or PipeWire server and cpal fell back to ALSA, which has no monitors.
    pub fn list_outputs() -> Result<Vec<AudioDevice>> {
        host::ask(|host| {
            let Some(host) = pulse(host) else {
                return Ok(Vec::new());
            };
            let default_id = host
                .default_output_device()
                .and_then(|device| device.id().ok());
            let mut out = Vec::new();
            for device in host
                .output_devices()
                .context("failed to enumerate output devices")?
            {
                if let Ok(id) = device.id() {
                    out.push(AudioDevice {
                        is_default: Some(&id) == default_id.as_ref(),
                        id: id.to_string(),
                        name: device.to_string(),
                    });
                }
            }
            Ok(out)
        })
    }

    /// The monitor source of the output with this id, or of the default output as it is now,
    /// and that output's id for the capture's check.
    pub fn pick_monitor(id: Option<&str>) -> Result<(cpal::DeviceId, cpal::Device)> {
        let wanted = id.map(str::to_owned);
        host::ask(move |host| {
            let host = pulse(host).context(
                "system audio capture needs a PulseAudio or PipeWire sound server; only ALSA was \
                 found",
            )?;
            let output = match wanted {
                Some(wanted) => host
                    .output_devices()
                    .context("failed to enumerate output devices")?
                    .find(|device| device.id().is_ok_and(|id| id.to_string() == wanted))
                    .ok_or(crate::audio::CaptureLost::OutputDisconnected)?,
                None => host
                    .default_output_device()
                    .context("no default output device")?,
            };
            let output_id = output
                .id()
                .context("failed to identify the output device")?;
            let monitor = monitor_name(output_id.id());
            let source = host
                .input_devices()
                .context("failed to enumerate input devices")?
                .find(|device| device.id().is_ok_and(|id| id.id() == monitor))
                .with_context(|| format!("the output has no monitor source ({monitor})"))?;
            Ok((output_id, source))
        })
    }

    /// The name PulseAudio and pipewire-pulse give an output's monitor source.
    pub(super) fn monitor_name(output: &str) -> String {
        format!("{output}{}", crate::audio::MONITOR_SUFFIX)
    }

    /// Whether the output with this id is still there, and which one is the default now, for the
    /// capture's check. One question, so that both are of the same moment.
    pub fn output_and_default(id: &cpal::DeviceId) -> Result<(bool, Option<cpal::DeviceId>)> {
        let id = id.clone();
        host::ask(move |host| {
            let host = pulse(host).context("the PulseAudio or PipeWire server has gone")?;
            let present = host
                .output_devices()
                .context("failed to check output availability")?
                .any(|device| device.id().is_ok_and(|found| found == id));
            let default = host
                .default_output_device()
                .and_then(|device| device.id().ok());
            Ok((present, default))
        })
    }

    /// What the device lists show, for the watcher to compare: every device's id and name,
    /// and which input and output are the defaults. `None` while no server answers.
    pub(super) fn snapshot() -> Option<Vec<String>> {
        host::ask(|host| {
            let host = pulse(host).context("no PulseAudio or PipeWire server")?;
            let mut seen: Vec<String> = host
                .devices()?
                .map(|device| {
                    let id = device.id().map(|id| id.to_string()).unwrap_or_default();
                    format!("{id}\t{device}")
                })
                .collect();
            seen.sort();
            for default in [host.default_input_device(), host.default_output_device()] {
                seen.push(
                    default
                        .and_then(|device| device.id().ok())
                        .map(|id| format!("default\t{id}"))
                        .unwrap_or_default(),
                );
            }
            Ok(seen)
        })
        .ok()
    }
}

/// The outputs whose mix the system-audio source can tap, through cpal's Core Audio host.
/// Ids are cpal's stable device ids (`coreaudio:<UID>`), which `pick_output` takes back.
#[cfg(target_os = "macos")]
pub fn list_outputs() -> anyhow::Result<Vec<AudioDevice>> {
    use anyhow::Context;
    use cpal::traits::{DeviceTrait, HostTrait};
    super::host::ask(|host| {
        let default_id = host
            .default_output_device()
            .and_then(|device| device.id().ok());
        let mut out = Vec::new();
        for device in host
            .output_devices()
            .context("failed to enumerate output devices")?
        {
            if let Ok(id) = device.id()
                && !super::is_own_device(&id.to_string())
            {
                out.push(AudioDevice {
                    is_default: Some(&id) == default_id.as_ref(),
                    id: id.to_string(),
                    name: device.to_string(),
                });
            }
        }
        Ok(out)
    })
}

/// The Core Audio UID of the output to tap: the one with this id, or the default output as it
/// is now. The tap stays on that output; it never follows a later default.
#[cfg(target_os = "macos")]
pub fn pick_output(id: Option<&str>) -> anyhow::Result<String> {
    use anyhow::Context;
    use cpal::traits::{DeviceTrait, HostTrait};
    super::host::ask(|host| {
        let device = match id {
            Some(wanted) => host
                .output_devices()
                .context("failed to enumerate output devices")?
                .find(|device| device.id().is_ok_and(|id| id.to_string() == wanted))
                .ok_or(crate::audio::CaptureLost::OutputDisconnected)?,
            None => host
                .default_output_device()
                .ok_or_else(|| anyhow::anyhow!("no default output device"))?,
        };
        Ok(device
            .id()
            .context("failed to identify the output device")?
            .id()
            .to_owned())
    })
}

/// The Core Audio UIDs of the outputs present now, for the tap's presence check.
#[cfg(target_os = "macos")]
pub fn output_uids() -> anyhow::Result<Vec<String>> {
    use anyhow::Context;
    use cpal::traits::{DeviceTrait, HostTrait};
    super::host::ask(|host| {
        Ok(host
            .output_devices()
            .context("failed to check output availability")?
            .filter_map(|device| device.id().ok().map(|id| id.id().to_owned()))
            .filter(|uid| !super::is_own_device(uid))
            .collect())
    })
}

#[cfg(windows)]
pub fn list_outputs() -> anyhow::Result<Vec<AudioDevice>> {
    on_mta_thread(enumerate_outputs)
}

/// Blocking-pool threads may already belong to CPAL's STA apartment. Never change
/// their COM model or leave COM initialized on a reusable thread.
#[cfg(windows)]
fn on_mta_thread<T: Send + 'static>(
    work: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
) -> anyhow::Result<T> {
    std::thread::Builder::new()
        .name("enumerate-audio-outputs".into())
        .spawn(move || {
            let _apartment = super::com::Apartment::mta()?;
            // A COM error can carry an error-info object; flatten it to text here so nothing
            // from the apartment outlives the leave.
            work().map_err(|error| anyhow::anyhow!("{error:#}"))
        })?
        .join()
        .map_err(|_| anyhow::anyhow!("audio output enumeration thread panicked"))?
}

#[cfg(windows)]
fn enumerate_outputs() -> anyhow::Result<Vec<AudioDevice>> {
    use wasapi::{DeviceEnumerator, Direction};
    let enumerator = DeviceEnumerator::new()?;
    let default_id = enumerator
        .get_default_device(Direction::Render)
        .ok()
        .and_then(|d| d.get_id().ok());
    let collection = enumerator.get_device_collection(Direction::Render)?;
    let output = |index| -> anyhow::Result<AudioDevice> {
        let device = collection.get_device_at_index(index)?;
        let id = device.get_id()?;
        Ok(AudioDevice {
            is_default: Some(&id) == default_id.as_ref(),
            id,
            name: device.get_friendlyname()?,
        })
    };
    Ok(readable((0..collection.get_nbr_devices()?).map(output)))
}

/// The outputs that could be read. One that could not, just unplugged or half removed by its
/// driver, is left out and logged: the others are still there to choose from.
#[cfg(any(windows, test))]
fn readable(outputs: impl Iterator<Item = anyhow::Result<AudioDevice>>) -> Vec<AudioDevice> {
    outputs
        .filter_map(|output| {
            output
                .inspect_err(|error| tracing::warn!("an audio output was left out: {error:#}"))
                .ok()
        })
        .collect()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::RPC_E_CHANGED_MODE;

    #[test]
    fn output_enumeration_does_not_change_the_callers_sta_apartment() {
        std::thread::spawn(|| {
            wasapi::initialize_sta().ok().unwrap();
            // Reproduce the exact error the pooled worker used to produce.
            assert_eq!(wasapi::initialize_mta().0, RPC_E_CHANGED_MODE);
            for _ in 0..3 {
                assert!(on_mta_thread(|| Ok(wasapi::initialize_sta().is_err())).unwrap());
            }
            assert_eq!(wasapi::initialize_mta().0, RPC_E_CHANGED_MODE);
            // SAFETY: balances the successful `initialize_sta` above on this thread (the
            // failed MTA joins need no balancing), and no COM object from it is still alive.
            unsafe { wasapi::deinitialize() };
        })
        .join()
        .unwrap();
    }
}

/// Linux: cpal's PulseAudio host does not pass the server's change events on, so a worker
/// lists the devices every couple of seconds and, when what the lists show has changed (a
/// device, a name, a default), tells the capture threads and the interface as the other
/// systems' watchers do. Nothing runs on an audio callback.
#[cfg(target_os = "linux")]
pub fn watch(app: tauri::AppHandle) {
    use tauri::Emitter;
    const EVERY: Duration = Duration::from_secs(2);
    // Longer without a server: one that accepts and never answers costs cpal a thread a try.
    const EVERY_WITHOUT_SERVER: Duration = Duration::from_secs(10);
    let result = std::thread::Builder::new()
        .name("audio-device-events".into())
        .spawn(move || {
            let mut watched = Watched::new(linux_impl::snapshot);
            if !watched.connected() {
                tracing::info!("no PulseAudio or PipeWire server yet: audio devices not watched");
            }
            loop {
                std::thread::sleep(if watched.connected() {
                    EVERY
                } else {
                    EVERY_WITHOUT_SERVER
                });
                if watched.poll() {
                    note_change();
                    let _ = app.emit(crate::types::events::AUDIO_DEVICES_CHANGED, ());
                }
            }
        });
    if let Err(error) = result {
        tracing::warn!("Audio-device watcher unavailable: {error}");
    }
}

/// What the Linux watcher compares between two polls.
#[cfg(target_os = "linux")]
struct Watched<Seen, Read> {
    read: Read,
    /// What the last poll saw; `None` while there is no server.
    last: Option<Seen>,
}

#[cfg(target_os = "linux")]
impl<Seen: PartialEq, Read: Fn() -> Option<Seen>> Watched<Seen, Read> {
    fn new(read: Read) -> Self {
        let last = read();
        Self { read, last }
    }

    fn connected(&self) -> bool {
        self.last.is_some()
    }

    /// Look again. Whether the lists need reading again: something changed, or a server
    /// answers where none did.
    fn poll(&mut self) -> bool {
        let now = (self.read)();
        let changed = now.is_some() && now != self.last;
        self.last = now;
        changed
    }
}

/// macOS: Core Audio reports a device added or removed, or a new default input or output, on
/// its own notification thread. As on Windows, the callback only wakes this worker, which
/// waits for the burst to settle and then tells the capture threads and the interface.
#[cfg(target_os = "macos")]
pub fn watch(app: tauri::AppHandle) {
    use std::ffi::c_void;
    use std::ptr::NonNull;
    use std::sync::mpsc::SyncSender;

    use objc2_core_audio::{
        AudioObjectAddPropertyListener, AudioObjectID, AudioObjectPropertyAddress,
        kAudioHardwarePropertyDefaultInputDevice, kAudioHardwarePropertyDefaultOutputDevice,
        kAudioHardwarePropertyDevices, kAudioObjectSystemObject,
    };
    use tauri::Emitter;

    unsafe extern "C-unwind" fn changed(
        _object: AudioObjectID,
        _count: u32,
        _addresses: NonNull<AudioObjectPropertyAddress>,
        client: *mut c_void,
    ) -> i32 {
        // SAFETY: `client` is the sender leaked below, alive for the rest of the process.
        let wake = unsafe { &*client.cast::<SyncSender<()>>() };
        let _ = wake.try_send(());
        0
    }

    let (tx, rx) = std::sync::mpsc::sync_channel::<()>(1);
    // The listeners stay registered for the life of the process, so their client data does too.
    let client: *mut SyncSender<()> = Box::into_raw(Box::new(tx));
    let system = AudioObjectID::try_from(kAudioObjectSystemObject).unwrap_or(1);
    let mut registered = 0;
    for selector in [
        kAudioHardwarePropertyDevices,
        kAudioHardwarePropertyDefaultInputDevice,
        kAudioHardwarePropertyDefaultOutputDevice,
    ] {
        let address = super::tap::address(selector);
        // SAFETY: `changed` matches `AudioObjectPropertyListenerProc`, and `client` is never
        // freed.
        let status = unsafe {
            AudioObjectAddPropertyListener(
                system,
                NonNull::from(&address),
                Some(changed),
                client.cast(),
            )
        };
        match super::tap::status(status, "could not watch the audio devices") {
            Ok(()) => registered += 1,
            Err(error) => tracing::warn!("{error:#}"),
        }
    }
    if registered == 0 {
        return;
    }
    let result = std::thread::Builder::new()
        .name("audio-device-events".into())
        .spawn(move || {
            while rx.recv().is_ok() {
                std::thread::sleep(std::time::Duration::from_millis(150));
                while rx.try_recv().is_ok() {}
                note_change();
                let _ = app.emit(crate::types::events::AUDIO_DEVICES_CHANGED, ());
            }
        });
    if let Err(error) = result {
        tracing::warn!("Audio-device watcher unavailable: {error}");
    }
}

#[cfg(windows)]
pub fn watch(app: tauri::AppHandle) {
    use tauri::Emitter;
    // Process-lifetime worker. The registration guard is retained for its entire lifetime
    // and unregisters before the enumerator is dropped if the channel closes.
    let result = std::thread::Builder::new()
        .name("audio-device-events".into())
        .spawn(move || {
            let run = || -> anyhow::Result<()> {
                wasapi::initialize_mta().ok()?;
                let enumerator = wasapi::DeviceEnumerator::new()?;
                let (tx, rx) = std::sync::mpsc::sync_channel(1);
                let mut callbacks = wasapi::DeviceEventCallbacks::new();
                let wake = tx.clone();
                callbacks.set_device_added_callback(move |_| {
                    let _ = wake.try_send(());
                });
                let wake = tx.clone();
                callbacks.set_device_removed_callback(move |_| {
                    let _ = wake.try_send(());
                });
                let wake = tx.clone();
                callbacks.set_device_state_callback(move |_, _| {
                    let _ = wake.try_send(());
                });
                let wake = tx.clone();
                callbacks.set_default_device_callback(move |_, _, _| {
                    let _ = wake.try_send(());
                });
                // Endpoints report property changes often (Bluetooth ones repeatedly, for their
                // battery and codec state), and added, removed, state and default changes each
                // have their own callback above. Of the properties, only a new name changes
                // what the device lists show; nothing else is worth a presence check.
                callbacks.set_property_value_callback(move |_, key| {
                    if is_name(key.fmtid.to_u128(), key.pid) {
                        let _ = tx.try_send(());
                    }
                });
                let _registration = enumerator.register_notification_callback(callbacks)?;
                while rx.recv().is_ok() {
                    std::thread::sleep(std::time::Duration::from_millis(150));
                    while rx.try_recv().is_ok() {}
                    note_change();
                    let _ = app.emit(crate::types::events::AUDIO_DEVICES_CHANGED, ());
                }
                Ok(())
            };
            if let Err(error) = run() {
                tracing::warn!("Audio-device notifications unavailable: {error:#}");
            }
        });
    if let Err(error) = result {
        tracing::warn!("Audio-device watcher unavailable: {error}");
    }
}

/// Whether a property key (its format id and property id) is one of the names an endpoint is
/// listed by: `PKEY_Device_FriendlyName` (what the lists show), `PKEY_Device_DeviceDesc` (the
/// part of it the operator can rename in Sound settings) or `PKEY_DeviceInterface_FriendlyName`
/// (the adapter's name, the other part).
#[cfg(any(windows, test))]
fn is_name(fmtid: u128, pid: u32) -> bool {
    const DEVICE: u128 = 0xa45c_254e_df1c_4efd_8020_67d1_46a8_50e0;
    const INTERFACE: u128 = 0x026e_516e_b814_414b_83cd_856d_6fef_4822;
    matches!((fmtid, pid), (DEVICE, 14 | 2) | (INTERFACE, 2))
}

#[cfg(test)]
mod presence_tests {
    use super::*;

    /// `CHANGES` is process-wide, and the test harness runs tests in parallel: one test's
    /// `note_change` landing between the other's two `due` calls made it fail now and then.
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        SERIAL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    #[test]
    fn a_device_change_makes_the_check_due_at_once_and_only_once() {
        let _serial = serial();
        let mut check = PresenceCheck::new(Duration::from_secs(3600));
        assert!(!check.due());
        note_change();
        assert!(check.due());
        assert!(!check.due());
    }

    #[test]
    fn a_parked_capture_checks_after_a_change_and_ends_on_cancel_or_absence() {
        let _serial = serial();
        let cancel = tokio_util::sync::CancellationToken::new();
        let stop = cancel.clone();
        let checks = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                std::thread::sleep(Duration::from_millis(150));
                note_change();
                std::thread::sleep(Duration::from_millis(300));
                stop.cancel();
            });
            park_while_present(&cancel, Duration::from_secs(3600), || {
                checks.fetch_add(1, Ordering::Relaxed);
                Ok(())
            })
            .unwrap();
        });
        assert_eq!(checks.load(Ordering::Relaxed), 1);

        let error = park_while_present(
            &tokio_util::sync::CancellationToken::new(),
            Duration::ZERO,
            || anyhow::bail!("selected microphone disconnected or disabled"),
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "selected microphone disconnected or disabled"
        );
    }

    /// macOS sizes the list of the programs using audio before it reads it, and one that starts
    /// in between fails the read. That ended the capture of an application that was still there.
    #[test]
    fn a_check_that_is_inconclusive_ends_a_capture_only_when_it_stays_so() {
        let _serial = serial();
        // One letter for each check: a good one, or one that is inconclusive. The session stops
        // after the last.
        let park = |checks: &str| {
            let cancel = tokio_util::sync::CancellationToken::new();
            let mut left = checks.chars();
            let ended = park_while_present(&cancel, Duration::ZERO, || match left.next() {
                Some('?') => Err(Inconclusive(anyhow::anyhow!("could not be read")).into()),
                Some(_) => Ok(()),
                None => {
                    cancel.cancel();
                    Ok(())
                }
            });
            (ended.map_err(|error| error.to_string()), left.count())
        };
        assert_eq!(park("??.??."), (Ok(()), 0));
        assert_eq!(park(".???.."), (Err("could not be read".into()), 2));
    }

    #[test]
    fn only_a_new_name_among_property_changes_counts_as_a_device_change() {
        // PKEY_Device_FriendlyName, PKEY_Device_DeviceDesc, PKEY_DeviceInterface_FriendlyName.
        assert!(is_name(0xa45c_254e_df1c_4efd_8020_67d1_46a8_50e0, 14));
        assert!(is_name(0xa45c_254e_df1c_4efd_8020_67d1_46a8_50e0, 2));
        assert!(is_name(0x026e_516e_b814_414b_83cd_856d_6fef_4822, 2));
        // PKEY_AudioEndpoint_FormFactor, and a Bluetooth battery level's key.
        assert!(!is_name(0x1da5_d803_d492_4edd_8c23_e0c0_ffee_7f0e, 0));
        assert!(!is_name(0x104e_a319_6ee2_4701_bd47_8ddb_f425_bbe5, 2));
    }

    /// What the watcher reads while a sound server starts late, restarts and gains a device.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_watch_announces_a_server_that_starts_and_every_change_of_its_lists_once() {
        use std::cell::RefCell;

        let lists = RefCell::new(None);
        let mut watched = Watched::new(|| lists.borrow().clone());
        assert!(!watched.connected() && !watched.poll());

        lists.replace(Some(vec!["speakers"]));
        assert!(watched.poll(), "a server that started late is announced");
        assert!(!watched.poll() && watched.connected());

        lists.replace(None);
        assert!(!watched.poll() && !watched.connected());
        assert!(!watched.poll());

        lists.replace(Some(vec!["speakers"]));
        assert!(watched.poll(), "the lists are read again after a restart");
        lists.replace(Some(vec!["speakers", "headset"]));
        assert!(watched.poll());
        assert!(!watched.poll());
    }

    #[test]
    fn an_output_that_cannot_be_read_does_not_hide_the_others() {
        let output = |id: &str| {
            Ok(AudioDevice {
                id: id.into(),
                name: id.into(),
                is_default: false,
            })
        };
        let unreadable = Err(anyhow::anyhow!("Element not found. (0x80070490)"));
        let outputs = readable([output("speakers"), unreadable, output("headset")].into_iter());
        let ids: Vec<_> = outputs.iter().map(|output| output.id.as_str()).collect();
        assert_eq!(ids, ["speakers", "headset"]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_outputs_monitor_is_named_after_it() {
        let monitor = linux_impl::monitor_name("alsa_output.usb-Focusrite-00.analog-stereo");
        assert_eq!(
            monitor,
            "alsa_output.usb-Focusrite-00.analog-stereo.monitor"
        );
        assert!(crate::audio::is_monitor(&cpal::DeviceId::new(
            cpal::HostId::PulseAudio,
            monitor
        )));
    }

    #[test]
    fn the_fallback_interval_makes_the_check_due_without_a_change() {
        let _serial = serial();
        let mut check = PresenceCheck::new(Duration::from_secs(5));
        check.last -= Duration::from_secs(6);
        check.seen = CHANGES.load(Ordering::Relaxed);
        assert!(check.due());
        assert!(!check.due());
    }
}
