//! Keeps one capture running through the interruptions a device goes through: open, wait, and
//! open again. The microphone and the system audio of every system run under it; what each
//! opens, how it waits and which error it reports are its own.

use std::time::{Duration, Instant};

use anyhow::{Error, Result};
use tokio_util::sync::CancellationToken;

use super::devices::PARK_STEP;

/// Backoff schedule when reopening an audio endpoint after a mid-session drop (such as a
/// Bluetooth headset negotiating its Hands-Free Profile): ~6 seconds total, waking early on
/// cancellation.
const REOPEN_DELAYS: &[Duration] = &[
    Duration::from_millis(400),
    Duration::from_millis(800),
    Duration::from_millis(1_200),
    Duration::from_millis(1_600),
    Duration::from_millis(2_000),
];

/// How long a reopened stream runs before it counts as recovered.
const STABLE_AFTER: Duration = Duration::from_secs(5);

/// What a capture's wait returns when nothing failed but something else should be captured now
/// (the system's default device changed), or the same differently: open again at once, without
/// a delay first. Holds the reason, for the log.
#[derive(Debug)]
pub(super) struct Rebind(pub &'static str);

impl std::fmt::Display for Rebind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Rebind {}

pub(super) struct Supervisor<'a> {
    /// What the log calls the capture.
    name: &'static str,
    cancel: &'a CancellationToken,
    /// Whether an interruption is worth opening again after. Not for one application's
    /// capture: its end is final, and never widened to anything else.
    recovers: bool,
    delays: &'a [Duration],
    stable_after: Duration,
}

impl<'a> Supervisor<'a> {
    pub(super) fn new(name: &'static str, cancel: &'a CancellationToken, recovers: bool) -> Self {
        Self {
            name,
            cancel,
            recovers,
            delays: REOPEN_DELAYS,
            stable_after: STABLE_AFTER,
        }
    }

    /// Capture until the token fires, on the calling thread. `open` starts a stream, and an
    /// error the first time is the capture's. `capture` waits while it runs and closes it, so
    /// that the device is free before `open` is called again: `Ok` when the token ended it,
    /// [`Rebind`] to open again at once, any other error for an interruption.
    ///
    /// `failure` picks what to report when a lost stream could not be opened again, from the
    /// interruption (`None` when that was a [`Rebind`]: why it was reopened, not what went
    /// wrong) and the last error from `open`. A stream that opens each time but never lasts is
    /// reported by its own last error.
    pub(super) fn run<S>(
        &self,
        mut open: impl FnMut() -> Result<S>,
        mut capture: impl FnMut(S) -> Result<()>,
        failure: impl FnOnce(Option<Error>, Error) -> Error,
    ) -> Result<()> {
        let name = self.name;
        let mut stream = open()?;
        // How many recovered streams in a row were lost before they were stable. Each costs the
        // next recovery its first delay, so that a device that opens and fails at once is given
        // up on after about as long as one that does not open.
        let mut short_lived = 0;
        let mut recovered = false;
        loop {
            let opened = Instant::now();
            let ended = capture(stream);
            let Err(interruption) = ended else {
                tracing::info!("{name} stopped");
                return Ok(());
            };
            if self.cancel.is_cancelled() {
                tracing::info!("{name} stopped");
                return Ok(());
            }
            let rebind = interruption.is::<Rebind>();
            if opened.elapsed() >= self.stable_after {
                short_lived = 0;
            } else if recovered && !rebind {
                short_lived += 1;
            }

            let mut reopening = None;
            if rebind {
                tracing::info!("{name}: {interruption}; opening it again");
                match open() {
                    Ok(reopened) => {
                        stream = reopened;
                        recovered = false;
                        continue;
                    }
                    Err(error) => {
                        tracing::warn!("{name}: opening it again at once failed ({error:#})");
                        reopening = Some(error);
                    }
                }
            } else if self.recovers {
                tracing::warn!("{name} interrupted ({interruption:#}); attempting recovery");
            } else {
                return Err(interruption);
            }

            let mut reopened = None;
            for &delay in self.delays.get(short_lived..).unwrap_or_default() {
                if !sleep_cancellable(self.cancel, delay) {
                    tracing::info!("{name} stopped during recovery");
                    return Ok(());
                }
                match open() {
                    Ok(opened) => {
                        reopened = Some(opened);
                        break;
                    }
                    Err(error) => {
                        tracing::debug!("{name}: reopen attempt failed: {error:#}");
                        reopening = Some(error);
                    }
                }
            }
            match (reopened, reopening) {
                (Some(reopened), _) => {
                    tracing::info!("{name} recovered");
                    stream = reopened;
                    recovered = true;
                }
                (None, Some(reopening)) => {
                    return Err(failure((!rebind).then_some(interruption), reopening));
                }
                (None, None) => return Err(failure(None, interruption)),
            }
        }
    }
}

/// Sleep for `duration`, returning `false` as soon as `cancel` fires.
fn sleep_cancellable(cancel: &CancellationToken, duration: Duration) -> bool {
    let deadline = Instant::now() + duration;
    while !cancel.is_cancelled() {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            return true;
        };
        if remaining.is_zero() {
            return true;
        }
        std::thread::sleep(remaining.min(PARK_STEP));
    }
    false
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;

    use anyhow::anyhow;

    use super::*;

    const DELAYS: &[Duration] = &[Duration::from_millis(1); 5];

    /// How one stream of a scripted device ends.
    enum End {
        Lost(&'static str),
        Rebind,
        /// The session stops.
        Stop,
    }

    /// Runs a capture over scripted answers to `open` (a stream, or why it could not) and ends
    /// of the streams opened. Returns its result and how many times `open` was called. An `open`
    /// past the script fails with "gone".
    fn supervise(
        recovers: bool,
        stable_after: Duration,
        opens: Vec<Result<End, &'static str>>,
    ) -> (Result<()>, usize) {
        let cancel = CancellationToken::new();
        let supervisor = Supervisor {
            name: "test",
            cancel: &cancel,
            recovers,
            delays: DELAYS,
            stable_after,
        };
        let script = RefCell::new(VecDeque::from(opens));
        let asked = Cell::new(0);
        let running = Cell::new(false);
        let result = supervisor.run(
            || {
                assert!(!running.get(), "opened again before the old one closed");
                asked.set(asked.get() + 1);
                let end = script.borrow_mut().pop_front().unwrap_or(Err("gone"));
                running.set(end.is_ok());
                end.map_err(|why| anyhow!(why))
            },
            |end| {
                running.set(false);
                match end {
                    End::Lost(why) => Err(anyhow!(why)),
                    End::Rebind => Err(Rebind("the default changed").into()),
                    End::Stop => {
                        cancel.cancel();
                        Ok(())
                    }
                }
            },
            |interruption, reopening| {
                interruption.map_or_else(
                    || anyhow!("rebinding: {reopening}"),
                    |interruption| anyhow!("{interruption}, then {reopening}"),
                )
            },
        );
        (result, asked.get())
    }

    const NEVER: Duration = Duration::MAX;

    fn error(result: Result<()>) -> String {
        result.unwrap_err().to_string()
    }

    #[test]
    fn a_first_open_that_fails_is_the_error_and_is_not_retried() {
        let (result, asked) = supervise(true, NEVER, vec![Err("refused"), Ok(End::Stop)]);
        assert_eq!((error(result), asked), ("refused".into(), 1));
    }

    #[test]
    fn a_lost_stream_is_opened_again_until_the_device_answers() {
        let (result, asked) = supervise(
            true,
            NEVER,
            vec![
                Ok(End::Lost("unplugged")),
                Err("switching profiles"),
                Err("switching profiles"),
                Ok(End::Stop),
            ],
        );
        result.unwrap();
        assert_eq!(asked, 4);
    }

    #[test]
    fn a_device_that_never_answers_ends_the_capture_after_every_delay() {
        let (result, asked) = supervise(true, NEVER, vec![Ok(End::Lost("unplugged"))]);
        assert_eq!(error(result), "unplugged, then gone");
        assert_eq!(asked, 1 + DELAYS.len());
    }

    /// The default changed: opened again at once, with no delay first.
    #[test]
    fn a_rebind_is_immediate_and_however_many_there_are_costs_nothing() {
        let mut opens: Vec<_> = (0..20).map(|_| Ok(End::Rebind)).collect();
        opens.push(Ok(End::Stop));
        let cancel = CancellationToken::new();
        let never = [Duration::from_secs(3600)];
        let supervisor = Supervisor {
            delays: &never,
            ..Supervisor::new("test", &cancel, true)
        };
        let mut opens = opens.into_iter();
        let started = Instant::now();
        supervisor
            .run(
                || opens.next().unwrap(),
                |end| match end {
                    End::Rebind => Err(Rebind("the default changed").into()),
                    _ => Ok(()),
                },
                |_, reopening| reopening,
            )
            .unwrap();
        assert!(started.elapsed() < Duration::from_secs(60));
        assert!(opens.next().is_none());
    }

    /// The new default is not ready yet: retried like a lost stream, but the failure reported is
    /// the opening's, since nothing was wrong with the old one.
    #[test]
    fn a_rebind_that_cannot_open_is_retried_and_reports_the_opening() {
        let (result, asked) = supervise(
            true,
            NEVER,
            vec![Ok(End::Rebind), Err("not ready"), Ok(End::Stop)],
        );
        result.unwrap();
        assert_eq!(asked, 3);
        let (result, asked) = supervise(true, NEVER, vec![Ok(End::Rebind)]);
        assert_eq!(error(result), "rebinding: gone");
        assert_eq!(asked, 2 + DELAYS.len());
    }

    /// A headset connects while its lost stream is being reopened: `open` picks what is the
    /// default each time it is called, and a change noticed just after is one more rebind.
    #[test]
    fn a_default_that_changes_during_a_recovery_is_what_is_opened() {
        let (result, asked) = supervise(
            true,
            NEVER,
            vec![
                Ok(End::Lost("speakers gone")),
                Err("no default device"),
                Ok(End::Rebind),
                Err("headset not ready"),
                Ok(End::Stop),
            ],
        );
        result.unwrap();
        assert_eq!(asked, 5);
    }

    /// Each reopening succeeded, so the old loops began again with every delay, for ever, and
    /// the source said Running.
    #[test]
    fn a_stream_that_opens_and_fails_at_once_is_given_up_on() {
        let flapping = || (0..100).map(|_| Ok(End::Lost("invalidated"))).collect();
        let (result, asked) = supervise(true, NEVER, flapping());
        assert_eq!(error(result), "rebinding: invalidated");
        assert_eq!(asked, 1 + DELAYS.len());
        // Streams that last are recovered from as often as they are lost.
        let mut lasting: Vec<_> = flapping();
        lasting.push(Ok(End::Stop));
        let (result, asked) = supervise(true, Duration::ZERO, lasting);
        result.unwrap();
        assert_eq!(asked, 101);
    }

    #[test]
    fn a_capture_that_does_not_recover_ends_on_its_interruption_but_still_rebinds() {
        let (result, asked) = supervise(
            false,
            NEVER,
            vec![Ok(End::Rebind), Ok(End::Lost("closed")), Ok(End::Stop)],
        );
        assert_eq!((error(result), asked), ("closed".into(), 2));
    }

    #[test]
    fn stopping_during_a_delay_ends_the_capture_without_an_error() {
        let cancel = CancellationToken::new();
        let hour = [Duration::from_secs(3600)];
        let supervisor = Supervisor {
            delays: &hour,
            ..Supervisor::new("test", &cancel, true)
        };
        let stop = cancel.clone();
        let started = Instant::now();
        let mut opened = 0;
        supervisor
            .run(
                || {
                    opened += 1;
                    Ok(())
                },
                |()| {
                    let stop = stop.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(50));
                        stop.cancel();
                    });
                    Err(anyhow!("unplugged"))
                },
                |_, reopening| reopening,
            )
            .unwrap();
        assert_eq!(opened, 1);
        assert!(started.elapsed() < Duration::from_secs(60));
    }

    /// A device error and Stop at once: the operator stopped it, and nothing failed.
    #[test]
    fn an_interruption_as_the_session_stops_is_not_reported() {
        let cancel = CancellationToken::new();
        Supervisor::new("test", &cancel, false)
            .run(
                || Ok(()),
                |()| {
                    cancel.cancel();
                    Err(anyhow!("invalidated"))
                },
                |_, reopening| reopening,
            )
            .unwrap();
    }

    #[test]
    fn the_delays_give_a_bluetooth_headset_about_six_seconds() {
        assert_eq!(
            REOPEN_DELAYS.iter().sum::<Duration>(),
            Duration::from_secs(6)
        );
    }
}
