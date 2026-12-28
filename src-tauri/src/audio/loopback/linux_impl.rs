//! System audio on Linux: an output's monitor source, through cpal's PulseAudio host, or the
//! streams of one application (`players.rs`).

use std::time::Duration;

use anyhow::{Context, Result};
use cpal::traits::DeviceTrait;
use tokio::sync::mpsc::Sender;
use tokio_util::sync::CancellationToken;

use crate::audio::applications::{ProcessGuard, ProcessIdentity, SystemCapture, application_of};
use crate::audio::capture::{CaptureState, RunningStream, default_changed};
use crate::audio::devices::{output_and_default, park_while_present, pick_monitor};
use crate::audio::players::{RATE, Recorder};
use crate::audio::supervisor::{Rebind, Supervisor};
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
    let new_state = |rate| {
        CaptureState::new(
            Origin::System,
            rate,
            target_rate,
            level_tx.clone(),
            chunk_tx.clone(),
        )
    };
    if let SystemCapture::Application { process } = capture {
        // Never widened to the output mix: no selection, or an application that has gone, is a
        // failure.
        let identity = process
            .as_ref()
            .context("select an application before starting capture")?;
        return run_application(identity, || new_state(RATE), cancel);
    }
    // With no output chosen, each stream is opened on what is the default then.
    Supervisor::new("system audio capture", cancel, true).run(
        || {
            let (output, monitor) = pick_monitor(device_id)?;
            let config = monitor
                .default_input_config()
                .context("failed to read the monitor's format")?;
            let state = new_state(config.sample_rate());
            let running = RunningStream::start(&monitor, config, state, cancel, |error| {
                anyhow::anyhow!("system audio stream error: {error}")
            })?;
            tracing::info!(output = %output, "capturing an output's monitor");
            Ok((output, running))
        },
        |(output, running)| {
            let waited = park_while_present(&running.cancel, CHECK_INTERVAL, || {
                let (present, default) = output_and_default(&output)?;
                if device_id.is_none() && default_changed(Some(&output), default.as_ref()) {
                    return Err(Rebind("the default output changed").into());
                }
                anyhow::ensure!(present, crate::audio::CaptureLost::OutputDisconnected);
                Ok(())
            });
            running.close(waited)
        },
        super::recovery_failure,
    )
}

/// Capture what one application plays, until it closes.
fn run_application(
    identity: &ProcessIdentity,
    new_state: impl Fn() -> CaptureState,
    cancel: &CancellationToken,
) -> Result<()> {
    Supervisor::new("one application's capture", cancel, false).run(
        || {
            let guard = ProcessGuard::selected(identity)?;
            Ok((guard, Recorder::start()?, new_state()))
        },
        |(guard, mut recorder, mut state)| {
            while !cancel.is_cancelled() {
                if recorder.is_due() {
                    anyhow::ensure!(
                        guard.running(),
                        crate::audio::CaptureLost::ApplicationClosed
                    );
                    recorder.record(|player| application_of(player) == Some(identity.pid))?;
                }
                if let Some(sound) = recorder.listen()? {
                    state.push_samples(sound, 1);
                } else if recorder.hears_nothing() {
                    state.push_nothing();
                }
            }
            Ok(())
        },
        super::recovery_failure,
    )
}
