//! System audio on Linux: an output's monitor source, through cpal's PulseAudio host.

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
