//! Audio capture: microphone (cpal, cross-platform) and system loopback (WASAPI on Windows, a
//! Core Audio process tap on macOS, an output's PulseAudio or PipeWire monitor on Linux).
//! Both feed a uniform stream of mono PCM-16 chunks to the active translation client at the
//! provider's input rate (16 kHz for Gemini, 24 kHz for OpenAI), and emit a level meter to the
//! UI. The target rate is chosen per session and threaded into capture.
//!
//! `fixture` is a third source of the same stream, standing in for a capture device: it plays
//! a bundled recording so rehearsal mode exercises the pipeline with no audio hardware at all.
//! `recording` is a fourth, for the local engines alone: a file of the operator's, read as fast as
//! they transcribe it.

pub mod capture;
// The COM guard for the threads `devices` and `loopback` spawn to use WASAPI directly.
#[cfg(windows)]
mod com;
pub mod fixture;
mod host;
#[cfg(all(test, target_os = "linux"))]
mod live_sound_server;
pub mod loopback;
#[cfg(any(target_os = "linux", test))]
mod mix;
#[cfg(target_os = "linux")]
mod players;
#[cfg(target_os = "linux")]
mod pulse;
pub mod recording;
pub mod resample;
mod supervisor;
// Core Audio process taps: the system-audio source on macOS.
#[cfg(target_os = "macos")]
mod tap;

/// We send ~100 ms chunks, the cadence the realtime APIs recommend.
pub const CHUNK_MS: usize = 100;

/// Samples in one ~100 ms chunk at `rate` Hz (e.g. 1600 at 16 kHz, 2400 at 24 kHz).
pub fn chunk_samples(rate: u32) -> usize {
    rate as usize * CHUNK_MS / 1000
}

/// One ~100 ms chunk of mono PCM-16, little-endian bytes, ready to base64-encode.
/// The source is implied by the channel it arrives on (one channel per origin).
#[derive(Debug, Clone)]
pub struct AudioChunk {
    pub pcm_le: Vec<u8>,
}

/// A capture that cannot start or go on for a reason the operator can act on directly, and
/// that the interface words in full (`session::capture::source_failure` gives each its own error id):
/// there is no technical text underneath worth showing, so none is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(any(windows, target_os = "macos", target_os = "linux")),
    allow(dead_code, reason = "no system capture there to lose an application")
)]
pub enum CaptureLost {
    /// The application being captured has quit, or restarted under another process.
    ApplicationClosed,
    /// The output whose sound is being captured was unplugged, disabled or removed.
    OutputDisconnected,
    /// No microphone is connected at all, so there is nothing to open.
    NoMicrophone,
}

impl std::fmt::Display for CaptureLost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::ApplicationClosed => "selected application has closed; select it again",
            Self::OutputDisconnected => "selected output device disconnected or disabled",
            Self::NoMicrophone => "no microphone is connected",
        })
    }
}

impl std::error::Error for CaptureLost {}

/// How the private aggregate devices that macOS system capture reads its tap through are
/// named (`tap.rs`). No other process sees them, but this one does, as inputs: listed, they
/// appeared and vanished with every capture, which reset the audio check as if a device had
/// been plugged in, and could be offered as a microphone. Every device list leaves them out.
pub const OWN_DEVICE_UID_PREFIX: &str = "io.github.fmadore.live-translation.tap.";

/// Whether a device id (or UID) names one of this app's own tap devices.
pub fn is_own_device(id: &str) -> bool {
    id.contains(OWN_DEVICE_UID_PREFIX)
}

/// Linux: whether an input is an output's monitor, the source PulseAudio (and PipeWire, through
/// pipewire-pulse) names `<output>.monitor` and that carries everything played to that output.
/// It is what the system-audio source records, so it is never offered as a microphone.
#[cfg(target_os = "linux")]
pub fn is_monitor(id: &cpal::DeviceId) -> bool {
    id.host() == cpal::HostId::PulseAudio && id.id().ends_with(MONITOR_SUFFIX)
}

/// The suffix PulseAudio and pipewire-pulse give an output's monitor source.
#[cfg(target_os = "linux")]
pub const MONITOR_SUFFIX: &str = ".monitor";

/// Whether an input is left out of the microphones: one of this app's own tap devices (macOS)
/// or an output's monitor (Linux).
pub fn hidden_input(id: &cpal::DeviceId) -> bool {
    #[cfg(target_os = "linux")]
    if is_monitor(id) {
        return true;
    }
    is_own_device(&id.to_string())
}

pub use capture::list_input_devices;

pub mod applications;
pub mod devices;

pub mod sink;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_apps_own_tap_devices_are_told_apart_from_real_ones() {
        assert!(is_own_device(
            "coreaudio:io.github.fmadore.live-translation.tap.4242.0"
        ));
        assert!(is_own_device("io.github.fmadore.live-translation.tap.1.3"));
        assert!(!is_own_device("coreaudio:BuiltInSpeakerDevice"));
        assert!(!is_own_device("{0.0.1.00000000}.{6f1d5c3e}"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_outputs_monitor_is_hidden_from_the_microphones_and_a_microphone_is_not() {
        use cpal::{DeviceId, HostId};
        let monitor = DeviceId::new(
            HostId::PulseAudio,
            "alsa_output.pci-0000_00_1f.3.analog-stereo.monitor",
        );
        let microphone = DeviceId::new(
            HostId::PulseAudio,
            "alsa_input.pci-0000_00_1f.3.analog-stereo",
        );
        assert!(is_monitor(&monitor) && hidden_input(&monitor));
        assert!(!is_monitor(&microphone) && !hidden_input(&microphone));
        // An ALSA device is never a PulseAudio monitor, whatever its name.
        assert!(!is_monitor(&DeviceId::new(HostId::Alsa, "hw:0,0.monitor")));
    }
}
