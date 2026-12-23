//! System audio on macOS: a Core Audio process tap (`tap.rs`), of an output or of one application.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use tokio::sync::mpsc::Sender;
use tokio_util::sync::CancellationToken;

use crate::audio::applications::{ProcessGuard, SystemCapture, audio_processes};
use crate::audio::capture::CaptureState;
use crate::audio::devices::{Inconclusive, output_uids, park_while_present, pick_output};
use crate::audio::supervisor::{Rebind, Supervisor};
use crate::audio::tap::{Tap, Target, playing};
use crate::types::{AudioLevel, Origin};

/// How often the tapped output's presence, or the captured application's processes, are
/// checked, unless Core Audio reports a device change first.
const CHECK_INTERVAL: Duration = Duration::from_secs(1);

/// What the log calls this capture.
const NAME: &str = "Core Audio tap capture";

/// See [`ensure_same_format`]: more than a session sees, few enough to end a loop.
const MAX_FORMAT_CHANGES: u32 = 20;

/// How long `Tap::start` may wait in Core Audio before reporting the System Audio Recording
/// hint. A granted tap starts in a few milliseconds; waiting several seconds means
/// `coreaudiod` is holding `AudioDeviceStart` for an unanswered or suppressed TCC prompt.
const START_STALL_AFTER: Duration = Duration::from_secs(5);

/// How often the start-stall watchdog checks cancellation while waiting.
const START_POLL_STEP: Duration = Duration::from_millis(100);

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
    let mut silence = SilenceWatch::new(level_tx.clone());
    // How many more times a tap may be reopened for a format that changed under it.
    let mut format_changes = MAX_FORMAT_CHANGES;
    let start = |target: &Target<'_>| {
        let make_state = |rate| {
            CaptureState::new(
                Origin::System,
                rate,
                target_rate,
                level_tx.clone(),
                chunk_tx.clone(),
            )
        };
        start_tap_with_stall_hint(target, make_state, &level_tx, cancel)
    };
    match capture {
        SystemCapture::Output => {
            // The output this capture stays on once it has opened, the default included: a tap
            // that is lost is opened again on that output, not on a later default. Following
            // the default (#386) would leave this out and raise a `Rebind` in the check below.
            let mut pinned: Option<String> = None;
            Supervisor::new(NAME, cancel, true).run(
                || {
                    let uid = match &pinned {
                        Some(uid) => {
                            ensure_present(uid)?;
                            uid.clone()
                        }
                        None => pick_output(device_id)?,
                    };
                    let tap = start(&Target::Output { device_uid: &uid })?;
                    pinned = Some(uid.clone());
                    Ok((uid, tap))
                },
                |(uid, tap)| {
                    let target = Target::Output { device_uid: &uid };
                    park_while_present(cancel, CHECK_INTERVAL, || {
                        ensure_present(&uid)?;
                        ensure_same_format(&tap, &mut format_changes)?;
                        silence.check(tap.take_heard(), || playing(&target), Instant::now());
                        Ok(())
                    })
                },
                super::recovery_failure,
            )
        }
        SystemCapture::Application { process } => {
            // Never widened to the output mix: no selection, or an application that has
            // gone, is a failure, and one that ends the capture.
            let identity = process
                .as_ref()
                .context("select an application before starting capture")?;
            Supervisor::new(NAME, cancel, false).run(
                || {
                    let guard = ProcessGuard::selected(identity)?;
                    let objects = audio_processes(identity.pid)?;
                    let tap = start(&Target::Processes(&objects))?;
                    tracing::info!(processes = objects.len(), "capturing one application");
                    Ok((guard, objects, tap))
                },
                |(guard, mut objects, mut tap)| {
                    park_while_present(cancel, CHECK_INTERVAL, || {
                        anyhow::ensure!(
                            guard.running(),
                            crate::audio::CaptureLost::ApplicationClosed
                        );
                        ensure_same_format(&tap, &mut format_changes)?;
                        // A helper that starts playing later (a browser's audio service) joins.
                        // The list can grow while it is read, or name a process that has gone by
                        // the time it is tapped.
                        let now = audio_processes(identity.pid).map_err(Inconclusive)?;
                        if now != objects {
                            tap.set_processes(&now).map_err(Inconclusive)?;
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
                    })
                },
                super::recovery_failure,
            )
        }
    }
}

fn ensure_present(uid: &str) -> Result<()> {
    let present = output_uids().map_err(Inconclusive)?;
    anyhow::ensure!(
        present.iter().any(|present| present == uid),
        crate::audio::CaptureLost::OutputDisconnected
    );
    Ok(())
}

/// Ask for a [`Rebind`] when the tap's format is no longer the one it was opened with: a headset
/// taken to its call profile, or a rate set in Audio MIDI Setup. Its samples would be resampled
/// at the wrong speed. `left` bounds how often: should a tap ever settle on a format other than
/// the one it opens with, reopening it every second would be worse than the wrong speed.
fn ensure_same_format(tap: &Tap, left: &mut u32) -> Result<()> {
    if *left > 0 && tap.format_changed() {
        *left -= 1;
        return Err(Rebind("the tapped audio's format changed").into());
    }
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
