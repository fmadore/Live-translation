//! What the engines' tests share: a provider's messages through the runner's caption path, and a
//! whole client on the runner, with what it reported.

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep, timeout};
use tokio_tungstenite::tungstenite::handshake::client::generate_request;

use super::*;
use crate::audio::chunk_samples;
use crate::audio::resample::f32_to_pcm16_le;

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

/// Drives a provider's `handle_message` the way the runner does, recording captions instead
/// of emitting them, so each wire format can be tested without an `AppHandle` or a socket.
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
        let mut outcome = self.proto.handle_message(frame, &mut self.acc);
        let captions = &mut self.captions;
        apply_caption::<P>(&mut outcome, &mut self.acc, |acc, final_| {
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

/// Long enough for any step of any test. The runner's own tests pause the clock, so a hang there
/// fails in seconds.
pub const GUARD: Duration = Duration::from_secs(120);

/// What a client reported, as the tests compare it.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A state, and the id of the error that came with it.
    Status(SessionState, Option<&'static str>),
    Caption {
        text: String,
        final_: bool,
    },
    Usage {
        cost_usd: f64,
        audio_seconds: Option<f64>,
    },
}

pub fn status(state: SessionState) -> Event {
    Event::Status(state, None)
}

pub fn interim(text: &str) -> Event {
    Event::Caption {
        text: text.into(),
        final_: false,
    }
}

pub fn final_(text: &str) -> Event {
    Event::Caption {
        text: text.into(),
        final_: true,
    }
}

/// One thing a client reported and when, with what only a few tests look at: empty where it does
/// not apply.
#[derive(Debug, Clone)]
pub struct Report {
    pub at: Instant,
    pub event: Event,
    /// What an error said beside its id.
    pub detail: Option<String>,
    pub turn_id: u64,
    pub source_text: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

impl Report {
    fn new(event: Event) -> Self {
        Self {
            at: Instant::now(),
            event,
            detail: None,
            turn_id: 0,
            source_text: String::new(),
            start_ms: 0,
            end_ms: 0,
        }
    }

    /// The text of a caption that will not change any more.
    pub fn line(&self) -> Option<&str> {
        match &self.event {
            Event::Caption { text, final_: true } => Some(text),
            _ => None,
        }
    }
}

/// Keeps what a client reports.
pub struct Recorder(mpsc::UnboundedSender<Report>);

pub fn recorder() -> (Recorder, mpsc::UnboundedReceiver<Report>) {
    let (reports, received) = mpsc::unbounded_channel();
    (Recorder(reports), received)
}

/// What was reported and not read yet.
pub fn unread(reports: &mut mpsc::UnboundedReceiver<Report>) -> Vec<Report> {
    std::iter::from_fn(|| reports.try_recv().ok()).collect()
}

impl Events for Recorder {
    fn caption(&self, caption: Caption<'_>) {
        let event = Event::Caption {
            text: caption.text.to_string(),
            final_: caption.final_,
        };
        let _ = self.0.send(Report {
            turn_id: caption.turn_id,
            source_text: caption.source_text.to_string(),
            start_ms: caption.start_ms,
            end_ms: caption.end_ms,
            ..Report::new(event)
        });
    }

    fn status(&self, update: StatusUpdate) {
        let (id, detail) = update.message.map(|error| (error.id, error.detail)).unzip();
        let _ = self.0.send(Report {
            detail: detail.flatten(),
            ..Report::new(Event::Status(update.state, id))
        });
    }

    fn usage(&self, update: UsageUpdate) {
        let _ = self.0.send(Report::new(Event::Usage {
            cost_usd: update.cost_usd,
            audio_seconds: update.audio_seconds,
        }));
    }
}

/// One source's client on the runner, driven the way `SessionBuilder` drives it.
pub struct Client {
    pub reports: mpsc::UnboundedReceiver<Report>,
    pub audio: mpsc::Sender<AudioChunk>,
    pub pause: watch::Sender<bool>,
    pub cancel: CancellationToken,
    pub task: JoinHandle<()>,
}

impl Client {
    pub fn start(proto: impl RealtimeProtocol + Send + 'static) -> Self {
        Self::start_on(proto, SessionClock::start(), TurnCounter::default())
    }

    /// A client on a session's clock and a source's turn counter, as `SessionBuilder` makes
    /// one when a source starts, or is continued by another engine.
    pub fn start_on(
        proto: impl RealtimeProtocol + Send + 'static,
        clock: SessionClock,
        turns: TurnCounter,
    ) -> Self {
        let (events, reports) = recorder();
        // The producer queue's real size: what a handover can hold without the runner's help.
        let (audio, audio_rx) = mpsc::channel(5);
        let (pause, pause_rx) = watch::channel(false);
        let cancel = CancellationToken::new();
        let task = tokio::spawn(run_session(
            events,
            proto,
            audio_rx,
            cancel.clone(),
            clock,
            pause_rx,
            Track { lane: 0, turns },
        ));
        Self {
            reports,
            audio,
            pause,
            cancel,
            task,
        }
    }

    /// `samples` at the pace they were spoken: a recording sent at once is not what a room
    /// sounds like.
    pub async fn play(&self, samples: &[f32], rate: u32) {
        for chunk in samples.chunks(chunk_samples(rate)) {
            let mut pcm_le = Vec::new();
            f32_to_pcm16_le(chunk, &mut pcm_le);
            self.audio.send(AudioChunk { pcm_le }).await.unwrap();
            sleep(Duration::from_millis(100)).await;
        }
    }

    /// The next thing it reports.
    pub async fn next(&mut self) -> Report {
        timeout(GUARD, self.reports.recv())
            .await
            .expect("still waiting for a report")
            .expect("the runner ended")
    }

    /// The next event, which must be `expected`; returns when it was reported.
    pub async fn expect(&mut self, expected: Event) -> Instant {
        let report = timeout(GUARD, self.reports.recv())
            .await
            .unwrap_or_else(|_| panic!("still waiting for {expected:?}"))
            .unwrap_or_else(|| panic!("the runner ended before {expected:?}"));
        assert_eq!(report.event, expected, "{report:?}");
        report.at
    }

    /// A state with an error, whose detail must be `detail`.
    pub async fn expect_error(
        &mut self,
        state: SessionState,
        id: &'static str,
        detail: &str,
    ) -> Instant {
        let report = self.next().await;
        assert_eq!(report.event, Event::Status(state, Some(id)), "{report:?}");
        assert_eq!(report.detail.as_deref(), Some(detail));
        report.at
    }

    /// The Reconnecting reported as the connection was lost, before the backoff.
    pub async fn expect_lost(&mut self, reason: &str) -> Instant {
        self.expect_error(
            SessionState::Reconnecting,
            id::PROVIDER_RECONNECTING,
            reason,
        )
        .await
    }

    /// Wait for the runner to end, then check it reported nothing more.
    pub async fn finished(self) {
        let more = self.ended().await;
        assert!(more.is_empty(), "unexpected {more:?}");
    }

    /// Stop it; what it reported until it ended and nobody read.
    pub async fn stop(self) -> Vec<Report> {
        self.cancel.cancel();
        self.ended().await
    }

    async fn ended(mut self) -> Vec<Report> {
        timeout(GUARD, self.task)
            .await
            .expect("the runner did not end")
            .unwrap();
        unread(&mut self.reports)
    }
}

/// For whoever runs a live check: prints each line with when it closed, its turn and its
/// original, and everything else but the interim captions. Returns the lines.
pub fn show(reports: &[Report], since: Instant) -> Vec<&Report> {
    let mut lines = Vec::new();
    for report in reports {
        let at = (report.at - since).as_secs_f32();
        if let Some(line) = report.line() {
            println!(
                "{at:>6.1}s #{} {line} [{}]",
                report.turn_id, report.source_text
            );
            lines.push(report);
        } else if !matches!(report.event, Event::Caption { .. }) {
            println!("{at:>6.1}s {:?} {:?}", report.event, report.detail);
        }
    }
    lines
}
