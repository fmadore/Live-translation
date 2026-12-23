//! The reconnect state machine as pure decisions: what to report before a connection, whether
//! to drop or replay the audio that queued meanwhile, and how long to wait once one ends. It
//! owns no socket and reads no clock — the runner passes how long each connection lasted — so
//! pause, handover and backoff are unit-tested directly.

use std::time::Duration;

use tokio_tungstenite::tungstenite;

use crate::types::{Origin, SessionState};

pub(super) const INITIAL_BACKOFF: Duration = Duration::from_secs(1);
const MAX_BACKOFF: Duration = Duration::from_secs(16);
pub(super) const STABLE_CONNECTION: Duration = Duration::from_secs(30);
/// Consecutive setup failures before the source gives up: with the backoff between them about
/// half a minute of retries, longer when each one waits out the setup timeout.
pub(super) const MAX_SETUP_FAILURES: u32 = 5;
/// Upper bound on an HTTP `Retry-After` wait, so a misbehaving server cannot park a session
/// for hours.
const MAX_RETRY_AFTER: Duration = Duration::from_secs(300);
/// Small safety margin added to `Retry-After` so the next attempt lands cleanly past the
/// server's reset boundary.
const RETRY_AFTER_MARGIN: Duration = Duration::from_secs(1);

/// How one connection ended.
#[derive(Debug)]
pub(super) enum RunEnd {
    /// Stop, or the producer finished: the source is over.
    Stopped,
    /// The provider is ending a healthy connection: Gemini's `goAway` ahead of its session cap,
    /// or a session that ended mid-stream.
    Handover,
    /// The operator paused: the connection was closed gracefully, its last turn flushed.
    Paused,
    /// The provider stopped the session for a reason a reconnect cannot fix.
    Fatal(String),
    /// The connection opened but setup did not complete: it timed out, the socket ended, or
    /// the provider closed it with a code worth retrying (`close_code`, when there was one).
    /// Retried with backoff like a failure, until `MAX_SETUP_FAILURES` in a row end the source:
    /// a setup that never succeeds is a refusal however it is worded.
    SetupFailed {
        reason: String,
        close_code: Option<u16>,
    },
    /// The handshake was refused with an HTTP status that will not improve on retry.
    Rejected(u16),
    /// What this source sends could not be built from its settings: the connect request (a
    /// stored key that is not a valid header value, say) or the setup message. Every retry
    /// would build the same thing, so none is made.
    Malformed(anyhow::Error),
    /// The connection could not be made or was lost, or the provider reported a failure a new one
    /// can recover from. Retried with backoff, and shown to the operator.
    Failed(anyhow::Error),
    /// A handshake or REST session request answered 429 or 503 with a `Retry-After` header.
    /// Waits at least `retry_after` (plus per-connection jitter) before reconnecting.
    RateLimited {
        error: anyhow::Error,
        retry_after: Duration,
    },
}

impl From<anyhow::Error> for RunEnd {
    fn from(error: anyhow::Error) -> Self {
        if let Some(status) = fatal_handshake_rejection(&error) {
            return Self::Rejected(status);
        }
        if let Some(retry_after) = handshake_retry_after(&error) {
            return Self::RateLimited { error, retry_after };
        }
        Self::Failed(error)
    }
}

impl From<super::PrepareError> for RunEnd {
    fn from(error: super::PrepareError) -> Self {
        match error {
            super::PrepareError::Rejected(status) => Self::Rejected(status),
            super::PrepareError::Fatal(message) => Self::Fatal(message),
            super::PrepareError::Malformed(error) => Self::Malformed(error),
            super::PrepareError::Failed(error) => Self::Failed(error),
            super::PrepareError::RateLimited { error, retry_after } => {
                Self::RateLimited { error, retry_after }
            }
        }
    }
}

/// Parse an HTTP `Retry-After` delta-seconds value (`"10"` -> 11 s with safety margin),
/// clamped to [`MAX_RETRY_AFTER`]. Non-numeric values return `None`, falling back to
/// exponential backoff.
pub(crate) fn parse_retry_after(value: &str) -> Option<Duration> {
    let seconds: u64 = value.trim().parse().ok()?;
    Some(
        Duration::from_secs(seconds)
            .saturating_add(RETRY_AFTER_MARGIN)
            .min(MAX_RETRY_AFTER),
    )
}

/// Extract a `Retry-After` delay from a 429 or 503 WebSocket handshake response, if present.
fn handshake_retry_after(error: &anyhow::Error) -> Option<Duration> {
    error.chain().find_map(|cause| {
        let tungstenite::Error::Http(response) = cause.downcast_ref::<tungstenite::Error>()? else {
            return None;
        };
        if !matches!(response.status().as_u16(), 429 | 503) {
            return None;
        }
        response
            .headers()
            .get(tungstenite::http::header::RETRY_AFTER)?
            .to_str()
            .ok()
            .and_then(parse_retry_after)
    })
}

/// Permanent client errors will not improve on retry. Rate limits and timeouts remain
/// retryable and use the normal exponential backoff path.
fn fatal_handshake_rejection(error: &anyhow::Error) -> Option<u16> {
    error.chain().find_map(|cause| {
        let tungstenite::Error::Http(response) = cause.downcast_ref::<tungstenite::Error>()? else {
            return None;
        };
        let status = response.status().as_u16();
        matches!(status, 400 | 401 | 403 | 404 | 405 | 410 | 422).then_some(status)
    })
}

/// What the runner does once a connection has ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum After {
    /// End the source.
    Stop,
    /// Connect again at once (the top of the loop still holds a paused source).
    Now,
    /// Connect again after this long, unless a pause or Stop comes first.
    Backoff(Duration),
}

/// How the runner opens the next connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Connect {
    /// What to report first. `None` keeps the source Running through a planned handover.
    pub status: Option<SessionState>,
    /// Drop the audio that queued while disconnected: after a failure it is stale.
    pub drain_stale: bool,
    /// Buffer the audio that arrives while the new socket opens and sets up, and send it in
    /// order once streaming: after a planned handover it is live speech from the gap (replayed
    /// with what queued before), and on a fresh start the speaker's first words.
    pub catch_up: bool,
}

pub(super) struct Reconnect {
    backoff: Duration,
    /// A small offset per source and caption language, so that sessions that failed together do
    /// not reconnect in lock-step, in synchronized request spikes.
    jitter: Duration,
    /// No connection has been made yet, or the last one closed for a pause: the next is a
    /// fresh start (Connecting, no backoff) rather than a recovery (Reconnecting).
    fresh: bool,
    /// The last connection ended in a planned handover.
    handover: bool,
    /// The last connection closed for a pause: what its close queued was said after a resume that
    /// came before it was over, so it is live speech for the next one.
    paused: bool,
    /// Setups that failed since one last succeeded; see `RunEnd::SetupFailed`.
    setup_failures: u32,
}

impl Reconnect {
    pub fn new(origin: Origin, lane: u8) -> Self {
        let source = match origin {
            Origin::Microphone => Duration::ZERO,
            Origin::System => Duration::from_millis(173),
        };
        Self {
            backoff: INITIAL_BACKOFF,
            jitter: source + Duration::from_millis(83) * u32::from(lane),
            fresh: true,
            handover: false,
            paused: false,
            setup_failures: 0,
        }
    }

    /// The operator resumed a paused source. Whatever queued before is not a handover's gap
    /// nor said since the resume, and a fresh start gets a fresh run of setup attempts.
    pub fn resumed(&mut self) {
        self.fresh = true;
        self.handover = false;
        self.paused = false;
        self.setup_failures = 0;
    }

    /// The provider accepted a connection's setup, however that connection went on to end.
    pub fn established(&mut self) {
        self.setup_failures = 0;
    }

    pub fn connect(&mut self) -> Connect {
        if std::mem::take(&mut self.handover) {
            return Connect {
                status: None,
                drain_stale: false,
                catch_up: true,
            };
        }
        // A fresh start (Start, or Resume after a pause) holds the speech that begins while the
        // socket opens and the provider confirms its setup, and sends it once streaming: the
        // operator presses Start and the speaker begins. A recovery drops it: an outage can be long,
        // and the captions are to be live again after it.
        let fresh = std::mem::take(&mut self.fresh);
        Connect {
            status: Some(if fresh {
                SessionState::Connecting
            } else {
                SessionState::Reconnecting
            }),
            drain_stale: !std::mem::take(&mut self.paused),
            catch_up: fresh,
        }
    }

    /// Decide what follows a connection that ended as `end` after `uptime`.
    pub fn after(&mut self, end: &RunEnd, uptime: Duration) -> After {
        if uptime >= STABLE_CONNECTION {
            self.backoff = INITIAL_BACKOFF;
        }
        match end {
            RunEnd::Stopped | RunEnd::Fatal(_) | RunEnd::Rejected(_) | RunEnd::Malformed(_) => {
                After::Stop
            }
            RunEnd::Paused => {
                // Also covers a resume that arrived while the close was draining.
                self.fresh = true;
                self.paused = true;
                After::Now
            }
            RunEnd::Handover if planned_handover(uptime) => {
                self.handover = true;
                After::Now
            }
            RunEnd::SetupFailed { .. } => {
                self.setup_failures += 1;
                if self.setup_failures >= MAX_SETUP_FAILURES {
                    After::Stop
                } else {
                    self.back_off()
                }
            }
            RunEnd::RateLimited { retry_after, .. } => {
                let wait = (*retry_after).max(self.backoff) + self.jitter;
                self.backoff = (self.backoff * 2).min(MAX_BACKOFF);
                After::Backoff(wait)
            }
            RunEnd::Handover | RunEnd::Failed(_) => self.back_off(),
        }
    }

    fn back_off(&mut self) -> After {
        let wait = self.backoff + self.jitter;
        self.backoff = (self.backoff * 2).min(MAX_BACKOFF);
        After::Backoff(wait)
    }
}

/// How long a connection to a provider that confirms no setup has to stay open, unless it says
/// something first, before it counts as accepted.
pub(super) const UNCONFIRMED_OPEN: Duration = Duration::from_secs(5);

/// For a provider that confirms no setup (DeepL), an open socket is all the acceptance there
/// is. One it ends within `UNCONFIRMED_OPEN` without having sent a message was refused however
/// it closed, and counts as a failed setup: otherwise a provider that closed every socket at
/// once was retried every 16 seconds for the rest of the event, never reaching
/// `MAX_SETUP_FAILURES`. A connection that stays open is untouched, however quiet the room, and
/// so is every end a retry does not follow (Pause, Stop, a refusal).
pub(super) fn unconfirmed_end(
    end: RunEnd,
    open_for: Duration,
    heard: bool,
    provider: &str,
) -> RunEnd {
    if heard || open_for >= UNCONFIRMED_OPEN {
        return end;
    }
    let reason = match &end {
        RunEnd::Handover => format!("{provider} ended the session as soon as it opened"),
        RunEnd::Failed(error) => format!("{error:#}"),
        _ => return end,
    };
    RunEnd::SetupFailed {
        reason,
        close_code: None,
    }
}

/// Whether a handover request is the planned move it claims to be. A provider that asks to
/// move straight after accepting a connection is refusing it, and reconnecting at once would
/// hammer it; that case keeps the ordinary backoff.
fn planned_handover(uptime: Duration) -> bool {
    uptime >= STABLE_CONNECTION
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: Duration = Duration::from_secs(2);
    const LONG: Duration = Duration::from_secs(600);

    fn lost() -> RunEnd {
        RunEnd::Failed(anyhow::anyhow!("DeepL closed the connection"))
    }

    fn connecting() -> Connect {
        Connect {
            status: Some(SessionState::Connecting),
            drain_stale: true,
            catch_up: true,
        }
    }

    fn reconnecting() -> Connect {
        Connect {
            status: Some(SessionState::Reconnecting),
            drain_stale: true,
            catch_up: false,
        }
    }

    #[test]
    fn the_first_connection_is_a_fresh_start_and_later_ones_are_recoveries() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        assert_eq!(policy.connect(), connecting());
        assert_eq!(
            policy.after(&lost(), SHORT),
            After::Backoff(INITIAL_BACKOFF)
        );
        assert_eq!(policy.connect(), reconnecting());
    }

    #[test]
    fn failures_back_off_exponentially_up_to_a_cap_and_a_stable_connection_resets_it() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        policy.connect();
        let waits: Vec<_> = (0..7).map(|_| policy.after(&lost(), SHORT)).collect();
        let secs = |s| After::Backoff(Duration::from_secs(s));
        assert_eq!(
            waits,
            [
                secs(1),
                secs(2),
                secs(4),
                secs(8),
                secs(16),
                secs(16),
                secs(16)
            ]
        );
        assert_eq!(policy.after(&lost(), LONG), secs(1));
    }

    /// Two sources in two caption languages are four connections, which an outage ends together.
    #[test]
    fn no_two_connections_of_a_session_reconnect_at_the_same_moment() {
        let wait = |origin, lane| match Reconnect::new(origin, lane).after(&lost(), SHORT) {
            After::Backoff(wait) => wait,
            after => panic!("{after:?}"),
        };
        let mut waits = [
            wait(Origin::Microphone, 0),
            wait(Origin::Microphone, 1),
            wait(Origin::System, 0),
            wait(Origin::System, 1),
        ];
        waits.sort();
        assert_eq!(waits[0], INITIAL_BACKOFF);
        assert!(
            waits
                .windows(2)
                .all(|pair| pair[1] - pair[0] >= Duration::from_millis(80)),
            "{waits:?}"
        );
    }

    #[test]
    fn a_planned_handover_reconnects_at_once_and_replays_the_gap() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        policy.connect();
        assert_eq!(
            policy.after(&RunEnd::Handover, STABLE_CONNECTION),
            After::Now
        );
        assert_eq!(
            policy.connect(),
            Connect {
                status: None,
                drain_stale: false,
                catch_up: true,
            }
        );
        // Only the connection straight after the handover catches up.
        policy.after(&lost(), SHORT);
        assert_eq!(policy.connect(), reconnecting());
    }

    #[test]
    fn a_handover_straight_after_connecting_backs_off_like_a_failure() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        policy.connect();
        assert_eq!(
            policy.after(&RunEnd::Handover, SHORT),
            After::Backoff(INITIAL_BACKOFF)
        );
        assert_eq!(policy.connect(), reconnecting());
    }

    #[test]
    fn a_pause_resumes_as_a_fresh_start_without_backoff() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        policy.connect();
        policy.after(&lost(), SHORT);
        policy.connect();
        assert_eq!(policy.after(&RunEnd::Paused, SHORT), After::Now);
        policy.resumed();
        assert_eq!(policy.connect(), connecting());
    }

    /// Resumed while the paused connection was still closing: what was said since is kept, for
    /// that one connection only.
    #[test]
    fn a_resume_during_the_close_keeps_what_was_said_since() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        policy.connect();
        policy.after(&RunEnd::Paused, SHORT);
        assert_eq!(
            policy.connect(),
            Connect {
                drain_stale: false,
                ..connecting()
            }
        );
        policy.after(&lost(), SHORT);
        assert_eq!(policy.connect(), reconnecting());
    }

    #[test]
    fn a_resume_cancels_a_pending_handover_replay() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        policy.connect();
        policy.after(&RunEnd::Handover, LONG);
        // Paused before the replacement connection opened: the queued audio is now stale.
        policy.resumed();
        assert_eq!(policy.connect(), connecting());
    }

    fn setup_failed() -> RunEnd {
        RunEnd::SetupFailed {
            reason: "closed during setup".into(),
            close_code: Some(1011),
        }
    }

    #[test]
    fn a_failed_setup_is_retried_with_backoff_until_too_many_in_a_row() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        policy.connect();
        let secs = |s| After::Backoff(Duration::from_secs(s));
        let waits: Vec<_> = (1..MAX_SETUP_FAILURES)
            .map(|_| {
                let after = policy.after(&setup_failed(), SHORT);
                assert_eq!(policy.connect(), reconnecting());
                after
            })
            .collect();
        assert_eq!(waits, [secs(1), secs(2), secs(4), secs(8)]);
        assert_eq!(policy.after(&setup_failed(), SHORT), After::Stop);
    }

    /// The cap counts failures in a row: a setup that succeeded in between starts it again,
    /// and so does the operator's resume.
    #[test]
    fn an_accepted_setup_or_a_resume_restarts_the_count() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        for _ in 1..MAX_SETUP_FAILURES {
            assert_ne!(policy.after(&setup_failed(), SHORT), After::Stop);
        }
        policy.established();
        policy.after(&lost(), LONG);
        for _ in 1..MAX_SETUP_FAILURES {
            assert_ne!(policy.after(&setup_failed(), SHORT), After::Stop);
        }
        policy.after(&RunEnd::Paused, SHORT);
        policy.resumed();
        for _ in 1..MAX_SETUP_FAILURES {
            assert_ne!(policy.after(&setup_failed(), SHORT), After::Stop);
        }
        assert_eq!(policy.after(&setup_failed(), SHORT), After::Stop);
    }

    /// A provider without a setup acknowledgement that ends a connection at once, having said
    /// nothing, is refusing it: counted like a failed setup, so five in a row end the source.
    #[test]
    fn a_connection_ended_at_once_without_a_word_counts_as_a_failed_setup() {
        let early = Duration::from_millis(300);
        for end in [
            RunEnd::Handover,
            RunEnd::Failed(anyhow::anyhow!(
                "DeepL closed the connection (close code 1011)"
            )),
        ] {
            let RunEnd::SetupFailed { reason, close_code } =
                unconfirmed_end(end, early, false, "DeepL")
            else {
                panic!("an early silent end is a failed setup");
            };
            assert!(reason.starts_with("DeepL "), "{reason}");
            assert_eq!(close_code, None);
        }
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        for attempt in 1..=MAX_SETUP_FAILURES {
            let end = unconfirmed_end(lost(), early, false, "DeepL");
            let after = policy.after(&end, early);
            assert_eq!(after == After::Stop, attempt == MAX_SETUP_FAILURES);
        }
    }

    /// Only an end that comes early and silent counts: a connection that stayed open, however
    /// quiet, or one the provider spoke on, ends as it did; so do the ends no retry follows.
    #[test]
    fn a_quiet_connection_that_stays_open_or_one_that_spoke_is_untouched() {
        let reconnect = |open_for, heard| {
            matches!(
                unconfirmed_end(lost(), open_for, heard, "DeepL"),
                RunEnd::Failed(_)
            )
        };
        assert!(reconnect(UNCONFIRMED_OPEN, false));
        assert!(reconnect(LONG, false));
        assert!(reconnect(Duration::ZERO, true));
        assert!(!reconnect(
            UNCONFIRMED_OPEN - Duration::from_millis(1),
            false
        ));
        for end in [
            RunEnd::Paused,
            RunEnd::Stopped,
            RunEnd::Fatal("refused".into()),
            RunEnd::Rejected(403),
        ] {
            let kept = format!("{end:?}");
            assert_eq!(
                format!("{:?}", unconfirmed_end(end, Duration::ZERO, false, "DeepL")),
                kept
            );
        }
    }

    #[test]
    fn stop_and_unrecoverable_ends_finish_the_source() {
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        for end in [
            RunEnd::Stopped,
            RunEnd::Fatal("bad request".into()),
            RunEnd::Rejected(401),
            RunEnd::Malformed(anyhow::anyhow!("API key is not a valid header value")),
        ] {
            assert_eq!(policy.after(&end, LONG), After::Stop);
        }
    }

    /// A provider's REST step before connecting ends a connection the way the handshake would.
    #[test]
    fn a_failed_preparation_retries_only_what_a_retry_can_fix() {
        use super::super::PrepareError;
        let mut policy = Reconnect::new(Origin::Microphone, 0);
        for (error, stops) in [
            (PrepareError::Rejected(403), true),
            (PrepareError::Fatal("HTTP 456: Quota exceeded".into()), true),
            (PrepareError::Malformed(anyhow::anyhow!("bad key")), true),
            (PrepareError::Failed(anyhow::anyhow!("HTTP 503")), false),
        ] {
            let end = RunEnd::from(error);
            assert_eq!(policy.after(&end, SHORT) == After::Stop, stops, "{end:?}");
        }
    }

    #[test]
    fn authentication_rejections_are_terminal_but_rate_limits_are_retryable() {
        for (status, fatal) in [(401, true), (403, true), (429, false), (503, false)] {
            let response = tungstenite::http::Response::builder()
                .status(status)
                .body(None)
                .unwrap();
            let error = anyhow::Error::from(tungstenite::Error::Http(Box::new(response)))
                .context("WebSocket connect failed");
            assert_eq!(fatal_handshake_rejection(&error), fatal.then_some(status));
            match RunEnd::from(error) {
                RunEnd::Rejected(rejected) => assert!(fatal && rejected == status),
                RunEnd::Failed(_) => assert!(!fatal),
                other => panic!("unexpected {other:?}"),
            }
        }
    }

    #[test]
    fn handshake_retry_after_header_is_parsed_capped_and_honoured() {
        assert_eq!(parse_retry_after("10"), Some(Duration::from_secs(11)));
        assert_eq!(parse_retry_after(" 0 "), Some(Duration::from_secs(1)));
        assert_eq!(parse_retry_after("99999"), Some(MAX_RETRY_AFTER));
        assert_eq!(parse_retry_after("not-a-number"), None);

        let response = tungstenite::http::Response::builder()
            .status(429)
            .header("retry-after", "12")
            .body(None)
            .unwrap();
        let error = anyhow::Error::from(tungstenite::Error::Http(Box::new(response)))
            .context("WebSocket connect failed");
        let end = RunEnd::from(error);
        assert!(matches!(
            end,
            RunEnd::RateLimited {
                retry_after,
                ..
            } if retry_after == Duration::from_secs(13)
        ));

        let mut policy = Reconnect::new(Origin::System, 0);
        assert_eq!(
            policy.after(&end, SHORT),
            After::Backoff(Duration::from_secs(13) + Duration::from_millis(173))
        );
    }
}
