//! System audio on Linux: an output's monitor source, through cpal's PulseAudio host.

use std::time::Duration;

use anyhow::{Context, Result};
use cpal::traits::DeviceTrait;
use tokio::sync::mpsc::Sender;
use tokio_util::sync::CancellationToken;

use crate::audio::applications::SystemCapture;
use crate::audio::capture::{CaptureState, RunningStream};
use crate::audio::devices::{output_present, park_while_present, pick_monitor};
use crate::audio::supervisor::Supervisor;
use crate::types::{AudioLevel, Origin};

/// How often the recorded output's presence is checked, unless the device watcher reports
/// a change first.
const CHECK_INTERVAL: Duration = Duration::from_secs(2);

#[expect(
    clippy::needless_pass_by_value,
    reason = "owns the session senders, so that dropping them ends the stream"
)]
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
    // The output this capture stays on once it has opened, the default included: a stream lost to
    // a server that restarted is opened again on that output, not on a later default.
    // Following the default (#386) would leave this out and raise a `Rebind` in the check below.
    let mut pinned: Option<String> = None;
    Supervisor::new("system audio capture", cancel, true).run(
        || {
            let (output, monitor) = pick_monitor(pinned.as_deref().or(device_id))?;
            let config = monitor
                .default_input_config()
                .context("failed to read the monitor's format")?;
            let state = CaptureState::new(
                Origin::System,
                config.sample_rate(),
                target_rate,
                level_tx.clone(),
                chunk_tx.clone(),
            );
            let running = RunningStream::start(&monitor, config, state, cancel, |error| {
                anyhow::anyhow!("system audio stream error: {error}")
            })?;
            tracing::info!(output = %output, "capturing an output's monitor");
            pinned = Some(output.to_string());
            Ok((output, running))
        },
        |(output, running)| {
            let waited = park_while_present(&running.cancel, CHECK_INTERVAL, || {
                anyhow::ensure!(
                    output_present(&output)?,
                    crate::audio::CaptureLost::OutputDisconnected
                );
                Ok(())
            });
            running.close(waited)
        },
        super::recovery_failure,
    )
}
