//! Shared realtime WebSocket runner for translation and transcription providers.
//! It owns bounded audio consumption, connection timeouts, graceful shutdown, transcript
//! turn bookkeeping, and reconnect backoff so provider modules only describe their wire format.
//!
//! `run_session` is the loop; `policy` decides what follows each connection (pure, so pause,
//! handover and backoff are unit-tested), and `socket` opens, pumps and closes one connection.
//! `turn_timer` decides when it finalizes a turn, `long_line` where it does so for a speaker who
//! does not pause, `untranslated` which original speech has no translation to wait for, and
//! `send_timer` what it sends while no audio arrives (all pure too).
//! `wire` is for the providers: the pieces of a protocol more than one of them speaks.

mod long_line;
mod policy;
mod send_timer;
mod socket;
#[cfg(test)]
mod tests;
mod turn_timer;
mod untranslated;
mod wire;

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::mpsc::Receiver;
use tokio::sync::watch;
use tokio_tungstenite::tungstenite::handshake::client::Request;
use tokio_util::sync::CancellationToken;

use crate::audio::AudioChunk;
use crate::errors::{AppError, id};
use crate::timing::SessionClock;
use crate::types::{Caption, Origin, SessionState, StatusUpdate, UsageUpdate, events};
pub(crate) use long_line::sentence_ends;
pub(crate) use policy::parse_retry_after;
use policy::{After, Reconnect, RunEnd};
use socket::{Backlog, SocketIo};
/// For the providers' own tests of when the runner closes a held turn.
#[cfg(test)]
pub(crate) use turn_timer::MAX_HOLD;
use untranslated::Untranslated;
pub use wire::{
    AUDIO_IDLE_AFTER, SILENCE_AFTER_AUDIO, Verdict, bearer_request, classify, ends_sentence,
    idle_keepalive, idle_keepalive_after, idle_keepalive_at, parse_or_log, provider_error, ws_url,
};

/// Whether the operator has paused the session. One sender per session, a receiver per client.
pub type PauseRx = watch::Receiver<bool>;

/// Where a client's captions and statuses go. The app's `AppHandle` in production; the runner
/// tests record them instead, so the state machine runs without Tauri. The demonstration and
/// Whisper report their statuses through it too, so a status is emitted in one place.
pub trait Events: Send + Sync {
    fn caption(&self, caption: Caption<'_>);
    fn status(&self, update: StatusUpdate);
    fn usage(&self, _update: UsageUpdate) {}
}

impl Events for AppHandle {
    fn caption(&self, caption: Caption<'_>) {
        // Every engine's captions pass here, so this is where room-microphone lines repeating
        // the system audio are dropped (`echo`), before anything sees them.
        match self.try_state::<crate::echo::EchoGuard>() {
            Some(guard) => guard.filter(self, &caption, deliver),
            None => deliver(self, &caption),
        }
    }

    fn status(&self, update: StatusUpdate) {
        // The session is over: the lines still held for comparison go out before its Idle.
        if update.state == SessionState::Idle
            && update.origin.is_none()
            && let Some(guard) = self.try_state::<crate::echo::EchoGuard>()
        {
            guard.finish(self, deliver);
        }
        let _ = self.emit(events::STATUS, update);
    }

    fn usage(&self, update: UsageUpdate) {
        let _ = self.emit(events::USAGE, update);
    }
}

/// A caption to the windows, and to a Zoom share. The Zoom tap only queues, so the windows
/// never wait on Zoom; see `zoom::ZoomCaptions::offer`.
///
/// While quick dictation is running, captions go to the operator window alone so private
/// dictation never flashes on the presentation overlay or leaks into a Zoom meeting.
fn deliver(app: &AppHandle, caption: &Caption<'_>) {
    if app
        .try_state::<crate::session::SessionManager>()
        .is_some_and(|session| session.is_dictating())
    {
        let _ = app.emit_to(crate::lifecycle::OPERATOR_LABEL, events::CAPTION, caption);
        return;
    }
    if let Some(zoom) = app.try_state::<crate::zoom::ZoomCaptions>() {
        zoom.offer(caption);
    }
    let _ = app.emit(events::CAPTION, caption);
}

/// Wait until the session is no longer paused. False when it ends first — stopped, or its
/// pause sender dropped with the session.
pub async fn wait_for_resume(pause: &mut PauseRx, cancel: &CancellationToken) -> bool {
    loop {
        if !*pause.borrow_and_update() {
            return true;
        }
        tokio::select! {
            _ = cancel.cancelled() => return false,
            changed = pause.changed() => if changed.is_err() { return false; },
        }
    }
}

/// Where a track's turn ids come from: one per source and caption language, made when the
/// session starts and kept by the source, so the ids keep increasing when the source is
/// continued by another engine (`SessionManager::switch_source`). Only one client per track
/// runs at a time, and each takes its ids from here, so none is ever given twice.
#[derive(Clone, Debug, Default)]
pub struct TurnCounter(Arc<AtomicU64>);

impl TurnCounter {
    /// A counter whose first id is `first`.
    pub fn starting_at(first: u64) -> Self {
        Self(Arc::new(AtomicU64::new(first)))
    }

    /// The next id, never given before.
    pub fn next(&self) -> u64 {
        self.0.fetch_add(1, Ordering::Relaxed)
    }

    /// Never give `id` or anything below it again: for an accumulator whose id was set by hand.
    fn passed(&self, id: u64) {
        self.0.fetch_max(id.saturating_add(1), Ordering::Relaxed);
    }
}

/// Which track a client produces: its caption language (`Caption::lane`) and where that
/// track's turn ids come from.
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub lane: u8,
    pub turns: TurnCounter,
}

pub struct TurnAccumulator {
    pub id: u64,
    /// Where `id` comes from; see `TurnCounter`.
    turns: TurnCounter,
    /// The caption language this accumulator's captions are in; see `Caption::lane`. Fixed
    /// for its life: a client produces one lane.
    lane: u8,
    /// Source-language text for the operator's monitor, from providers that send it.
    pub source: String,
    /// The caption itself, whatever the provider makes: a translation from Live Translate and
    /// OpenAI, a same-language transcript from Transcribe Live and Mistral.
    pub text: String,
    /// BCP 47 language code reported by the provider for this turn, when any.
    pub detected_language: Option<String>,
    /// Shared with every other source in this session, so their captions land on one
    /// timeline. Lives here because the accumulator is the thing that outlives a reconnect.
    clock: SessionClock,
    /// When this turn first had any text, in ms since the session started. `None` until the
    /// first caption is emitted for it — see `emit_caption`.
    started_ms: Option<u64>,
    /// How long `source` has waited for a translation, while `text` is empty.
    untranslated: Untranslated,
}

impl TurnAccumulator {
    pub fn new(clock: SessionClock, lane: u8, turns: TurnCounter) -> Self {
        Self {
            id: turns.next(),
            turns,
            lane,
            source: String::new(),
            text: String::new(),
            detected_language: None,
            clock,
            started_ms: None,
            untranslated: Untranslated::default(),
        }
    }

    pub fn next_turn(&mut self) {
        self.turns.passed(self.id);
        self.id = self.turns.next();
        self.source.clear();
        self.text.clear();
        self.detected_language = None;
        self.started_ms = None;
        self.untranslated = Untranslated::default();
    }

    /// Original speech that gets no translation leaves the line (`untranslated`), and what was
    /// said after it is a turn of its own, from when it was said. The turn it leaves has no
    /// caption to finalize: the windows drop it when they see the next one's.
    fn let_go_of_untranslated(&mut self) {
        let (captioned, now) = (!self.text.is_empty(), self.clock.elapsed_ms());
        if let Some((at, heard)) = self.untranslated.changed(&self.source, captioned, now) {
            self.id = self.turns.next();
            self.source.drain(..at);
            self.started_ms = Some(heard);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.source.is_empty() && self.text.is_empty()
    }
}

#[derive(Debug, Default)]
pub enum MessageControl {
    #[default]
    Continue,
    /// The provider reported a failure a new connection can get past, worded as for `Fatal`:
    /// reconnect with backoff, with that as the Reconnecting detail.
    Reconnect(String),
    /// The provider announced that it is about to close a healthy connection (Gemini's
    /// `goAway` ahead of its session cap). A planned move rather than a failure: drain the old
    /// connection for its last captions, within `time_left` when the provider says how long it
    /// has, then reconnect at once, without backoff, and send the audio that queued up while
    /// the old socket drained and the new one opened.
    Handover {
        time_left: Option<Duration>,
    },
    Fatal(String),
    /// The provider has finished with this session. During a close drain that is the end of
    /// the drain; mid-stream the runner treats it as a `Handover`, because only the operator's
    /// Stop ends a source.
    Closed,
}

/// What a provider message did to the current turn. The runner turns this into a caption
/// event, so handlers only update the accumulator and never need an `AppHandle`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum CaptionUpdate {
    #[default]
    None,
    /// The turn changed and is still open.
    Interim,
    /// The turn is complete: emit it as final, then start the next one.
    Final,
}

/// What else a provider message told the runner, besides its caption and control. One message
/// never says both: a setup acknowledgement carries no text.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    #[default]
    None,
    /// The provider accepted the session setup, so audio may follow. Read only while the
    /// runner waits for it; see `RealtimeProtocol::wait_for_setup_complete`.
    SetupComplete,
    /// New target-language text, which restarts the provider's idle-finalize timer (see
    /// `RealtimeProtocol::finalize_after`). Source text alone does not count: it can lead the
    /// translation by seconds, and would finalize a turn before its translation arrived.
    TranscriptActivity,
    /// The provider detected that the speaker finished their turn. The text of their last
    /// words may still be on its way, so the runner finalizes the turn once this grace has
    /// passed: no sooner, and no later however much text arrives meanwhile.
    EndOfTurn(Duration),
}

/// Incremental billing usage extracted from a provider frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReportedUsage {
    pub cost_usd: f64,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub audio_seconds: Option<f64>,
}

impl ReportedUsage {
    /// Billed audio at a list rate in USD an hour. `None` for a duration that is not one.
    pub fn for_audio(seconds: f64, hourly_rate: f64) -> Option<Self> {
        (seconds.is_finite() && seconds > 0.0).then_some(Self {
            cost_usd: seconds * hourly_rate / 3_600.0,
            input_tokens: None,
            output_tokens: None,
            audio_seconds: Some(seconds),
        })
    }
}

#[derive(Debug, Default)]
pub struct MessageOutcome {
    pub caption: CaptionUpdate,
    pub signal: Signal,
    pub control: MessageControl,
    pub usage: Option<ReportedUsage>,
}

impl MessageOutcome {
    pub fn caption(caption: CaptionUpdate) -> Self {
        Self {
            caption,
            ..Self::default()
        }
    }

    /// A caption update that also counts as target-text activity, which restarts the
    /// provider's idle-finalize timer.
    pub fn activity(caption: CaptionUpdate) -> Self {
        Self {
            caption,
            signal: Signal::TranscriptActivity,
            ..Self::default()
        }
    }

    pub fn setup_complete() -> Self {
        Self {
            signal: Signal::SetupComplete,
            ..Self::default()
        }
    }

    pub fn control(control: MessageControl) -> Self {
        Self {
            control,
            ..Self::default()
        }
    }
}

/// Why `RealtimeProtocol::prepare` could not ready the next connection. Each becomes the
/// runner's own end for a connection, so a provider's REST step reports, retries and stops
/// exactly as a refused handshake would.
#[derive(Debug)]
pub enum PrepareError {
    /// Refused with an HTTP status no retry changes — a rejected key, a plan without access:
    /// reported as the provider rejecting the connection, `"{NAME} — HTTP {status}"`.
    Rejected(u16),
    /// Refused for a reason the provider words itself (a spent quota, a request it will not
    /// take): reported verbatim, after the provider's name, as the provider ending the session.
    Fatal(String),
    /// What the request is built from cannot make a valid one (a key that is not a header
    /// value). Every retry would build the same, so none is made.
    Malformed(anyhow::Error),
    /// A failure a later attempt can get past — the network, a rate limit, a server error:
    /// retried with backoff, the chain shown as the Reconnecting detail.
    Failed(anyhow::Error),
    /// Rate-limited or temporarily unavailable with an HTTP `Retry-After` delay.
    RateLimited {
        error: anyhow::Error,
        retry_after: Duration,
    },
}

/// Audio the runner sends when the source has sent none for `after`; see
/// `RealtimeProtocol::keepalive`.
#[derive(Debug, Clone)]
pub struct Keepalive {
    pub after: Duration,
    pub silence: AudioChunk,
}

pub trait RealtimeProtocol {
    const NAME: &'static str;
    /// The JSON before and after the base64 of an audio frame.
    const AUDIO_FRAME: (&'static str, &'static str);
    /// Whether an open line's text only grows, what is shown of it never revised, and its original
    /// speech too. The runner then closes a long one between two sentences, for a speaker who does
    /// not pause (`long_line`), and divides original speech that gets no translation from what
    /// follows it (`untranslated`). False unless the provider says so: a line divided on text that
    /// can still change is wrong for good.
    const APPENDS: bool = false;

    fn origin(&self) -> Origin;

    /// Asynchronous work before every connection, run before `connect_request`: DeepL asks a
    /// REST endpoint for a session, or to resume one, and gets the single-use URL and token
    /// the socket then opens with. Pause and Stop cut it short, as they do the handshake, and
    /// it is bounded by the same connect timeout. Nothing to do, by default.
    fn prepare(&mut self) -> impl Future<Output = Result<(), PrepareError>> + Send {
        std::future::ready(Ok(()))
    }

    fn connect_request(&self) -> anyhow::Result<Request>;
    /// The first frame on a new socket, or `None` for a provider whose audio follows the
    /// handshake directly (DeepL: its session was configured over REST in `prepare`).
    fn setup_json(&self) -> anyhow::Result<Option<String>>;
    /// One audio frame, which is what the runner sends: the chunk's base64 between the two halves
    /// of `AUDIO_FRAME`, encoded straight into it. Base64's alphabet needs no JSON escaping.
    fn audio_frame(pcm_le: &[u8]) -> String {
        use base64::Engine;
        let (head, tail) = Self::AUDIO_FRAME;
        let encoded = base64::encoded_len(pcm_le.len(), true).unwrap_or_default();
        let mut frame = String::with_capacity(head.len() + encoded + tail.len());
        frame.push_str(head);
        base64::engine::general_purpose::STANDARD.encode_string(pcm_le, &mut frame);
        frame.push_str(tail);
        frame
    }

    /// A frame to send straight after this chunk's audio frame, or `None`. OpenAI's
    /// transcription session has no turn detection of its own and leaves the end of each turn
    /// to the client, which commits the audio buffer here. Asked for every chunk sent: live,
    /// replayed after a handover, or a keepalive's silence.
    fn after_audio(&mut self, _pcm_le: &[u8]) -> Option<String> {
        None
    }

    /// For a provider that ends a session whose input stops — DeepL, Mistral, Gemini, OpenAI,
    /// and Qwen — silence to send whenever the source has sent no audio for a while. A
    /// microphone delivers chunks continuously, silence included, but system audio can deliver
    /// none while nothing plays (event-driven WASAPI loopback is not signalled when no stream
    /// renders). `None`: send nothing.
    fn keepalive(&self) -> Option<Keepalive> {
        None
    }

    /// How long live audio may stop arriving before the provider is told that it has, so that it
    /// finishes the last sentence: [`Self::on_audio_idle`], then [`Self::silence_after_audio`],
    /// once until more arrives. A microphone never gets there, because its silence is audio too.
    /// System audio does (see [`Self::keepalive`]), and a provider that writes the last words
    /// only as more audio follows them would hold them back until the keepalive, or put them
    /// before the next speaker's. No default, so that a new provider has to answer.
    fn audio_idle_after(&self) -> Option<Duration>;

    /// The provider's own frames for that. See [`Self::audio_idle_after`].
    fn on_audio_idle(&mut self) -> anyhow::Result<Vec<String>> {
        Ok(Vec::new())
    }

    /// For a provider without such a frame: how much silence lets it finish. It is the
    /// keepalive's, one chunk at a time at the pace of live audio, as a microphone would send it,
    /// until it is over or live audio is back. See [`Self::audio_idle_after`].
    fn silence_after_audio(&self) -> Duration {
        Duration::ZERO
    }

    /// Minimum interval between chunks when replaying a handover backlog. `None` replays as
    /// fast as the socket writes; DeepL caps input speed at twice real time and paces its
    /// replay safely below that limit while buffering live chunks in order.
    fn backlog_pace(&self) -> Option<Duration> {
        None
    }

    /// Whether this provider requires an explicit setup acknowledgement before accepting
    /// audio. Gemini's Live API contract requires clients to wait for `setupComplete`.
    fn wait_for_setup_complete(&self) -> bool {
        false
    }

    /// Provider frames used to flush pending audio before the socket is closed. Mutable, for a
    /// provider whose session these frames end (DeepL, which then requests a new one).
    fn closing_json(&mut self) -> anyhow::Result<Vec<String>> {
        Ok(Vec::new())
    }

    /// Whether this message, read during a close drain, is the provider's own signal that it
    /// has flushed everything the closing frames asked for. Without one the drain lasts until
    /// the provider closes or the safety timeout, so every Pause and Stop would wait it out.
    fn drain_complete(&self, _outcome: &MessageOutcome) -> bool {
        false
    }

    /// For a provider that may send no such signal: how long after its last caption text a close
    /// drain takes it to have finished. Source text alone means a caption still to come, so it
    /// is waited for, up to the safety timeout.
    fn drain_quiet_after(&self) -> Option<Duration> {
        None
    }

    /// Whether the provider says what the session used only as it ends (Mistral's
    /// `transcription.done`). A Pause or Stop in a quiet room then waits for that, for up to
    /// `USAGE_DRAIN_TIMEOUT`, rather than closing at once.
    fn wait_for_usage_on_close(&self) -> bool {
        false
    }

    /// Parse one server message into `acc`. Pure: the runner emits whatever caption the
    /// returned outcome asks for, and advances the turn after a final one.
    fn handle_message(&mut self, text: &str, acc: &mut TurnAccumulator) -> MessageOutcome;

    fn finalize_after(&self) -> Option<Duration> {
        None
    }

    /// Whether the idle boundary should leave the turn open for now, because the provider
    /// says the speaker is in the middle of a sentence. Asked each time the boundary passes,
    /// and no longer once the text has been still for `MAX_HOLD`.
    fn keeps_turn_open(&self, _acc: &TurnAccumulator) -> bool {
        false
    }

    /// Whether a close has words still to wait for: it then drains even when the accumulator is
    /// empty and the connection has been quiet. An open turn's, by default; a provider that
    /// knows of audio still being worked on says so here rather than in `keeps_turn_open`, where
    /// it would hold finished sentences open for as long as the speaker goes on.
    fn expects_more_on_close(&self, acc: &TurnAccumulator) -> bool {
        self.keeps_turn_open(acc)
    }

    /// Called just before the runner closes the open turn on its own (`close_turn`): at the
    /// idle boundary, when a connection ends, and when the source ends. A provider holding text
    /// of the turn that the accumulator does not show yet puts it there, so the final caption
    /// carries it rather than the runner closing an empty turn: DeepL's tentative start of the
    /// sentence after a concluded one. Nothing, by default.
    fn before_finalize(&mut self, _acc: &mut TurnAccumulator) {}
}

pub async fn run_session<P: RealtimeProtocol, E: Events>(
    events: E,
    mut proto: P,
    mut audio_rx: Receiver<AudioChunk>,
    cancel: CancellationToken,
    clock: SessionClock,
    mut pause: PauseRx,
    track: Track,
) {
    let Track { lane, turns } = track;
    // Aborting a client task must release its producer too. Normal terminal exits below
    // also finalize text before reporting that the source has ended.
    let _capture_guard = cancel.clone().drop_guard();
    let origin = proto.origin();
    let mut policy = Reconnect::new(origin, lane);
    // Outside the connect loop, so turn ids and turn start times both survive a reconnect.
    // Guarded: a client Stop cuts off for draining too long still finalizes its open turn.
    let mut acc = FinalizeOnDrop {
        events: &events,
        origin,
        acc: TurnAccumulator::new(clock, lane, turns),
    };
    // Also outside it: a handover fills it while the old connection drains, the next one
    // replays it.
    let mut backlog = Backlog::default();
    let mut terminal_error = None;
    // Said as soon as a connection is lost, before the backoff, so the windows never show a
    // source Running while it waits to reconnect.
    let reconnecting = |detail: &dyn std::fmt::Display| {
        events.status(StatusUpdate::lane(
            origin,
            lane,
            SessionState::Reconnecting,
            Some(AppError::with(id::PROVIDER_RECONNECTING, detail)),
        ));
    };

    'connections: while !cancel.is_cancelled() {
        // Paused before connecting: at the start, or after a connection closed for it.
        // Marked as seen, so that only a later change can end a backoff below.
        if *pause.borrow_and_update() {
            events.status(StatusUpdate::lane(origin, lane, SessionState::Paused, None));
            if !wait_for_resume(&mut pause, &cancel).await {
                break;
            }
            policy.resumed();
        }
        let plan = policy.connect();
        if let Some(state) = plan.status {
            events.status(StatusUpdate::lane(origin, lane, state, None));
        }
        if plan.drain_stale {
            drop_stale_audio(&mut audio_rx, origin);
            backlog.clear();
        }

        let io = SocketIo {
            events: &events,
            audio_rx: &mut audio_rx,
            cancel: &cancel,
            pause: &mut pause,
            backlog: &mut backlog,
            handover: plan.status.is_none(),
            catch_up: plan.catch_up,
        };
        let ended = socket::connect_and_run(io, &mut proto, &mut acc.acc).await;
        if ended.established {
            policy.established();
        }
        let end = ended.end;
        let next = policy.after(&end, ended.streamed);
        match end {
            RunEnd::Stopped => {}
            RunEnd::Paused => {
                tracing::info!(?origin, "{} paused; connection closed", P::NAME);
            }
            RunEnd::Fatal(message) => {
                tracing::error!(?origin, provider = P::NAME, %message, "provider stopped the session");
                // The provider's own wording, which is not ours to translate; the interface
                // frames it and prints it verbatim.
                let detail = format!("{} — {message}", P::NAME);
                terminal_error = Some(AppError::with(id::PROVIDER_STOPPED, detail));
            }
            RunEnd::Rejected(status) => {
                terminal_error = Some(AppError::with(
                    id::PROVIDER_REJECTED,
                    format!("{} — HTTP {status}", P::NAME),
                ));
            }
            // Almost always the stored key, so the rejection's sentence, which says to check
            // it, is the one that helps.
            RunEnd::Malformed(error) => {
                tracing::error!(?origin, "{} request could not be built: {error:#}", P::NAME);
                terminal_error = Some(AppError::with(
                    id::PROVIDER_REJECTED,
                    format!("{} — {error:#}", P::NAME),
                ));
            }
            RunEnd::Handover if next == After::Now => {
                tracing::info!(
                    ?origin,
                    "{} asked to move the session; reconnecting",
                    P::NAME
                );
            }
            RunEnd::Handover => {
                tracing::warn!(?origin, "{} ended a new session; reconnecting", P::NAME);
                reconnecting(&format!(
                    "{} ended the session soon after it opened",
                    P::NAME
                ));
            }
            // Too many in a row: the provider is refusing this setup, so say so as it would.
            RunEnd::SetupFailed { reason, close_code } if next == After::Stop => {
                tracing::error!(?origin, ?close_code, %reason, "{} setup kept failing", P::NAME);
                terminal_error = Some(AppError::with(
                    id::PROVIDER_STOPPED,
                    format!("{} — {reason}", P::NAME),
                ));
            }
            RunEnd::SetupFailed { reason, close_code } => {
                tracing::warn!(?origin, ?close_code, %reason, "{} setup failed; retrying", P::NAME);
                reconnecting(&reason);
            }
            RunEnd::Failed(error) => {
                tracing::error!(?origin, "{} stream error: {error:#}", P::NAME);
                // The whole chain: "WebSocket connect failed" alone hides whether it was DNS,
                // TLS, a proxy or a refused handshake.
                reconnecting(&error);
            }
            RunEnd::RateLimited { error, retry_after } => {
                tracing::warn!(
                    ?origin,
                    wait_s = retry_after.as_secs(),
                    "{} rate-limited; waiting before reconnect: {error:#}",
                    P::NAME
                );
                reconnecting(&error);
            }
        }
        if next == After::Stop {
            break;
        }

        close_turn(&events, &mut proto, &mut acc.acc);
        if cancel.is_cancelled() {
            break;
        }
        // Waiting out a backoff after a handover is what used to turn Gemini's ten-minute cap
        // into a caption gap: every second of it was speech dropped before the next connect.
        if let After::Backoff(wait) = next {
            // A pause during the backoff ends the wait; the top of the loop then holds the
            // source until it resumes, rather than reconnecting only to close again. A resume
            // does not: one still unseen from the last connection's close would otherwise skip
            // the wait a rate limit asked for.
            let backoff = tokio::time::sleep(wait);
            tokio::pin!(backoff);
            loop {
                tokio::select! {
                    _ = cancel.cancelled() => break 'connections,
                    _ = &mut backoff => break,
                    Ok(()) = pause.changed() => {
                        if *pause.borrow_and_update() {
                            break;
                        }
                    }
                }
            }
        }
    }

    // A cancellation originating in capture already carries its own error. Do not
    // overwrite it with Idle; whole-session Stop publishes Idle after the drain.
    let report_idle = !cancel.is_cancelled();
    finish_source(
        &cancel,
        || close_turn(&events, &mut proto, &mut acc.acc),
        || {
            if let Some(error) = terminal_error {
                events.status(StatusUpdate::lane(
                    origin,
                    lane,
                    SessionState::Error,
                    Some(error),
                ));
            } else if report_idle {
                events.status(StatusUpdate::lane(origin, lane, SessionState::Idle, None));
            }
        },
    );
    tracing::info!(?origin, "{} session loop ended", P::NAME);
}

/// Audio queued while disconnected after a failure is a stall's backlog, not speech worth
/// replaying late: start the new connection from live audio.
fn drop_stale_audio(audio_rx: &mut Receiver<AudioChunk>, origin: Origin) {
    let mut dropped = 0usize;
    while audio_rx.try_recv().is_ok() {
        dropped += 1;
    }
    if dropped > 0 {
        tracing::info!(
            ?origin,
            dropped,
            "dropped stale audio chunks before connect"
        );
    }
}

/// A source's turn accumulator, finalized if the client is dropped with a turn still open.
/// `run_session` finalizes on every way it returns, so this only acts when Stop aborts a
/// client that is still draining past `session::CLIENT_DRAIN_TIMEOUT`: the turn so far is then
/// emitted as final, rather than left an interim no final ever replaces.
struct FinalizeOnDrop<'a, E: Events> {
    events: &'a E,
    origin: Origin,
    acc: TurnAccumulator,
}

impl<E: Events> Drop for FinalizeOnDrop<'_, E> {
    fn drop(&mut self) {
        finalize_accumulator(self.events, self.origin, &mut self.acc);
    }
}

fn finish_source(cancel: &CancellationToken, finalize: impl FnOnce(), report: impl FnOnce()) {
    cancel.cancel();
    finalize();
    report();
}

/// Emit what a handler asked for, then advance past a final turn. A line that has grown long is
/// closed where its last sentence ended, and the new words begin the next one; the original
/// speech, which runs ahead of its translation, stays with the line it was shown under. Split out
/// from the socket path so tests can drive handlers through exactly the sequence the runner uses.
fn apply_caption<P: RealtimeProtocol>(
    update: CaptionUpdate,
    acc: &mut TurnAccumulator,
    mut emit: impl FnMut(&mut TurnAccumulator, bool),
) {
    if P::APPENDS && update != CaptionUpdate::None {
        acc.let_go_of_untranslated();
    }
    match update {
        CaptionUpdate::None => {}
        CaptionUpdate::Interim => {
            if P::APPENDS
                && let Some(end) = long_line::long_line_end(&acc.text)
            {
                let next = acc.text.split_off(end);
                emit(acc, true);
                acc.next_turn();
                acc.text.push_str(next.trim_start());
            }
            emit(acc, false);
        }
        CaptionUpdate::Final => {
            emit(acc, true);
            acc.next_turn();
        }
    }
}

fn finalize_accumulator(events: &impl Events, origin: Origin, acc: &mut TurnAccumulator) {
    if !acc.is_empty() {
        emit_caption(events, origin, acc, true);
        acc.next_turn();
    }
}

/// Close the open turn as the runner does on its own, at the idle boundary or the end of a
/// connection or source: first the provider adds what it holds of the turn that is not shown
/// yet (`RealtimeProtocol::before_finalize`), then the turn goes out as final.
fn close_turn<P: RealtimeProtocol>(events: &impl Events, proto: &mut P, acc: &mut TurnAccumulator) {
    proto.before_finalize(acc);
    finalize_accumulator(events, proto.origin(), acc);
}

/// Emit a caption, timed against the session clock.
///
/// A turn starts at its *first* caption, not when the previous turn ended: the silence
/// between two people speaking belongs to neither subtitle. A turn that arrives complete in
/// one message therefore has `start_ms == end_ms`, which is the truth about that caption —
/// giving a cue a minimum on-screen duration is a decision for whatever renders it, not
/// something to bury in the timestamp. Public for the built-in demo, which scripts its own
/// timeline rather than parsing a provider.
pub fn emit_caption(events: &impl Events, origin: Origin, acc: &mut TurnAccumulator, final_: bool) {
    let end_ms = acc.clock.elapsed_ms();
    let start_ms = *acc.started_ms.get_or_insert(end_ms);
    events.caption(Caption {
        turn_id: acc.id,
        text: &acc.text,
        source_text: &acc.source,
        final_,
        origin,
        lane: acc.lane,
        start_ms,
        end_ms,
        detected_language: acc.detected_language.as_deref(),
    });
}

/// Drives a provider's `handle_message` the way the runner does, recording captions instead
/// of emitting them, so each wire format can be tested without an `AppHandle` or a socket.
#[cfg(test)]
pub(crate) mod test_support {
    use tokio_tungstenite::tungstenite::handshake::client::generate_request;

    use super::*;

    /// A provider's handshake as its server receives it: the URI the client dials, then the
    /// request byte for byte, with the per-connection random `Sec-WebSocket-Key` masked. The
    /// providers pin theirs with it, so a request builder they share cannot change what any one
    /// of them sends.
    pub fn handshake(request: Request) -> String {
        let uri = request.uri().to_string();
        let (bytes, key) = generate_request(request).expect("a well-formed handshake");
        let wire = String::from_utf8(bytes).expect("an ASCII handshake");
        format!("{uri}\n{}", wire.replace(&key, "<key>"))
    }

    /// One caption event as the runner would have emitted it.
    #[derive(Debug, PartialEq, Eq)]
    pub struct Emitted {
        pub turn_id: u64,
        pub text: String,
        pub source_text: String,
        pub final_: bool,
    }

    impl Emitted {
        pub fn interim(turn_id: u64, text: &str, source_text: &str) -> Self {
            Self::new(turn_id, text, source_text, false)
        }

        pub fn final_(turn_id: u64, text: &str, source_text: &str) -> Self {
            Self::new(turn_id, text, source_text, true)
        }

        fn new(turn_id: u64, text: &str, source_text: &str, final_: bool) -> Self {
            Self {
                turn_id,
                text: text.to_string(),
                source_text: source_text.to_string(),
                final_,
            }
        }

        fn of(acc: &TurnAccumulator, final_: bool) -> Self {
            Self::new(acc.id, &acc.text, &acc.source, final_)
        }
    }

    pub struct Harness<P> {
        pub proto: P,
        pub acc: TurnAccumulator,
        pub captions: Vec<Emitted>,
    }

    impl<P: RealtimeProtocol> Harness<P> {
        pub fn new(proto: P) -> Self {
            Self {
                proto,
                acc: TurnAccumulator::new(SessionClock::start(), 0, TurnCounter::default()),
                captions: Vec::new(),
            }
        }

        /// One server frame, through the same caption path as `handle_socket_message`.
        pub fn send(&mut self, frame: &str) -> MessageOutcome {
            let outcome = self.proto.handle_message(frame, &mut self.acc);
            let captions = &mut self.captions;
            apply_caption::<P>(outcome.caption, &mut self.acc, |acc, final_| {
                captions.push(Emitted::of(acc, final_));
            });
            outcome
        }

        /// The runner's idle timer firing, as `close_turn` handles it.
        pub fn finalize_idle(&mut self) {
            self.proto.before_finalize(&mut self.acc);
            if !self.acc.is_empty() {
                self.captions.push(Emitted::of(&self.acc, true));
                self.acc.next_turn();
            }
        }
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[tokio::test]
    async fn terminal_exit_stops_its_capture_and_finalizes_before_reporting() {
        let session = CancellationToken::new();
        let source = session.child_token();
        let sibling = session.child_token();
        let capture = source.clone();
        let worker = tokio::spawn(async move { capture.cancelled().await });
        let events = std::cell::RefCell::new(Vec::new());
        finish_source(
            &source,
            || events.borrow_mut().push("caption-final"),
            || events.borrow_mut().push("provider-error"),
        );
        tokio::time::timeout(Duration::from_secs(1), worker)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(*events.borrow(), ["caption-final", "provider-error"]);
        assert!(!sibling.is_cancelled());
        assert!(!session.is_cancelled());
    }

    #[tokio::test]
    async fn a_paused_source_waits_for_resume_or_for_the_session_to_end() {
        let cancel = CancellationToken::new();

        let (tx, mut rx) = watch::channel(false);
        assert!(
            wait_for_resume(&mut rx, &cancel).await,
            "not paused: no wait"
        );

        tx.send_replace(true);
        let resume = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(20)).await;
            tx.send_replace(false);
            tx
        });
        assert!(wait_for_resume(&mut rx, &cancel).await);
        let tx = resume.await.unwrap();

        // Stop while paused.
        tx.send_replace(true);
        cancel.cancel();
        assert!(!wait_for_resume(&mut rx, &cancel).await);

        // The session going away while paused ends the wait too.
        let (tx, mut rx) = watch::channel(true);
        drop(tx);
        assert!(!wait_for_resume(&mut rx, &CancellationToken::new()).await);
    }

    fn accumulator_at(elapsed_ms: u64) -> TurnAccumulator {
        TurnAccumulator::new(SessionClock::at(elapsed_ms), 0, TurnCounter::default())
    }

    #[test]
    fn accumulator_advances_without_reusing_text() {
        let mut acc = accumulator_at(0);
        acc.id = 7;
        acc.source = "hello".into();
        acc.text = "bonjour".into();
        acc.next_turn();
        assert_eq!(acc.id, 8);
        assert!(acc.is_empty());
    }

    /// The whole point of `started_ms`: an interim caption and the final that replaces it are
    /// one cue, so they have to agree on where that cue begins. Emitting is what stamps it,
    /// because that is the first moment the turn is known to have any text.
    #[test]
    fn a_turn_keeps_the_start_time_of_its_first_caption() {
        let mut acc = accumulator_at(4_000);
        let first = *acc.started_ms.get_or_insert(acc.clock.elapsed_ms());
        assert!((4_000..5_000).contains(&first), "got {first}ms");

        // A later caption in the same turn must not move the start.
        let again = *acc.started_ms.get_or_insert(9_999);
        assert_eq!(again, first);
    }

    /// Every caption's turn, start and end, and whether it was final.
    #[derive(Default)]
    struct Cues(std::sync::Mutex<Vec<(u64, u64, u64, bool)>>);

    impl Events for Cues {
        fn caption(&self, c: Caption<'_>) {
            let cue = (c.turn_id, c.start_ms, c.end_ms, c.final_);
            self.0.lock().unwrap().push(cue);
        }

        fn status(&self, _: StatusUpdate) {}
    }

    /// A long line closed between two sentences becomes two cues that meet: the first keeps its
    /// start and ends as the next sentence's first word arrives, which is where the second starts.
    #[test]
    fn a_long_line_and_the_one_after_it_are_cues_that_meet() {
        let mut acc = accumulator_at(60_000);
        acc.started_ms = Some(48_000);
        acc.source = "und so ging es weiter und weiter. Dann".into();
        acc.text = format!("{}and on. Then", "and so we went on ".repeat(9));
        let cues = Cues::default();
        apply_caption::<crate::openai::OpenAiConfig>(
            CaptionUpdate::Interim,
            &mut acc,
            |acc, final_| emit_caption(&cues, Origin::Microphone, acc, final_),
        );
        let cues = cues.0.into_inner().unwrap();
        let [(0, 48_000, end, true), (1, start, _, false)] = cues[..] else {
            panic!("{cues:?}");
        };
        assert!((60_000..61_000).contains(&end), "ended at {end} ms");
        assert!((end..end + 1_000).contains(&start), "{end} ms, {start} ms");
        assert_eq!(acc.text, "Then");
        assert!(acc.source.is_empty(), "stayed with the line it was under");
    }

    /// …and the next turn must not inherit it, or every cue after the first would claim to
    /// have started when the session did.
    #[test]
    fn the_next_turn_starts_its_own_clock() {
        let mut acc = accumulator_at(4_000);
        acc.started_ms = Some(4_000);
        acc.next_turn();
        assert_eq!(acc.started_ms, None);
    }
}
