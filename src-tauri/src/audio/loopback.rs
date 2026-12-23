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

/// What to report when an output's capture was lost and could not be opened again, on macOS and
/// Linux: why it was lost, unless the output has gone meanwhile, which has its own sentence.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn recovery_failure(
    interruption: Option<anyhow::Error>,
    reopening: anyhow::Error,
) -> anyhow::Error {
    match interruption {
        Some(interruption) if !reopening.is::<super::CaptureLost>() => interruption,
        _ => reopening,
    }
}

/// What a tap delivers: its sample rate, how many channels and whether they are interleaved.
#[cfg(any(target_os = "macos", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TapFormat {
    pub(super) rate: u32,
    pub(super) channels: usize,
    pub(super) interleaved: bool,
}

#[cfg(any(target_os = "macos", test))]
impl TapFormat {
    /// Whether a tap opened with this format delivers another now, so that what it feeds the
    /// resampler would be read at the wrong speed. `None`, a format that could not be read, is
    /// not a change.
    pub(super) fn differs(self, now: Option<Self>) -> bool {
        now.is_some_and(|now| now != self)
    }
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
mod linux_impl;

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
mod macos_impl;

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
mod windows_impl;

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

#[cfg(test)]
mod recovery_tests {
    use super::TapFormat;

    /// A headset taken from 48 kHz to its call profile's 24 kHz mid-session.
    #[test]
    fn a_tap_is_reopened_for_another_format_and_not_for_one_that_cannot_be_read() {
        let opened = TapFormat {
            rate: 48_000,
            channels: 2,
            interleaved: true,
        };
        assert!(!opened.differs(Some(opened)));
        assert!(!opened.differs(None));
        for now in [
            TapFormat {
                rate: 24_000,
                ..opened
            },
            TapFormat {
                channels: 1,
                ..opened
            },
            TapFormat {
                interleaved: false,
                ..opened
            },
        ] {
            assert!(opened.differs(Some(now)), "{now:?}");
        }
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn an_output_that_does_not_come_back_is_reported_as_disconnected_or_by_its_error() {
        use super::recovery_failure;
        use crate::audio::CaptureLost;
        let invalidated = || Some(anyhow::anyhow!("system audio stream error: invalidated"));
        let gone = recovery_failure(invalidated(), CaptureLost::OutputDisconnected.into());
        assert!(gone.is::<CaptureLost>());
        let restarting = recovery_failure(invalidated(), anyhow::anyhow!("no sound server"));
        assert!(restarting.to_string().contains("invalidated"));
        let rebound = recovery_failure(None, anyhow::anyhow!("no sound server"));
        assert_eq!(rebound.to_string(), "no sound server");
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

    /// Every check and list once left a connection open, and its thread with it, until the
    /// server had no more to give. Only an optimised build did (`audio/host.rs`), so to see it
    /// fail this needs `--release`.
    #[test]
    #[ignore = "needs a PulseAudio or PipeWire server"]
    fn a_hundred_checks_and_lists_leave_no_connection_behind() {
        let threads = || std::fs::read_dir("/proc/self/task").unwrap().count();
        let (output, _) = crate::audio::devices::pick_monitor(None).unwrap();
        let before = threads();
        for _ in 0..100 {
            assert!(crate::audio::devices::output_present(&output).unwrap());
            crate::audio::devices::list_outputs().unwrap();
            crate::audio::list_input_devices().unwrap();
        }
        // The tests beside this one have a few threads of their own.
        assert!(
            threads() < before + 20,
            "{before} threads, then {}",
            threads()
        );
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
