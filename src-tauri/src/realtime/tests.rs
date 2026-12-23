//! The runner's state machine end to end: `run_session` against a loopback WebSocket server
//! and a scripted protocol, recording what it reports through `Events`.
//!
//! The clock is paused. Tokio advances a paused clock to the next timer whenever the runtime
//! parks — even with loopback I/O still in flight — so `tick_clock` keeps a 1 ms timer always
//! pending: each park then moves the clock by a millisecond at most, and the multi-second
//! timeouts under test are only ever crossed on purpose. That holds only while I/O completes
//! within a few parks, so both ends run with Nagle off: on Linux, a small frame held for an
//! acknowledgement waits out the ~40 ms delayed-ACK timer, thousands of parks in which the
//! paused clock would race through a test's listening window.

mod engines;

use std::time::Duration;

use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep, timeout, timeout_at};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::handshake::client::Request;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::{self, Message};
use tokio_tungstenite::{WebSocketStream, accept_async};
use tokio_util::sync::CancellationToken;

use super::policy::{INITIAL_BACKOFF, MAX_SETUP_FAILURES, STABLE_CONNECTION, UNCONFIRMED_OPEN};
use super::socket::{
    CLOSE_DRAIN_TIMEOUT, INBOUND_TIMEOUT, QUIET_BEFORE_CLOSE, SETUP_TIMEOUT, USAGE_DRAIN_TIMEOUT,
};
use super::turn_timer::MAX_HOLD;
use super::*;

/// Long enough for any step of any test, short enough that a hang fails in seconds.
const GUARD: Duration = Duration::from_secs(120);

fn tick_clock() {
    tokio::spawn(async {
        loop {
            sleep(Duration::from_millis(1)).await;
        }
    });
}

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Status(SessionState, Option<&'static str>),
    Caption {
        text: String,
        final_: bool,
    },
    /// Seconds of audio, all the fake's server reports.
    Usage(u64),
}

fn status(state: SessionState) -> Event {
    Event::Status(state, None)
}

fn interim(text: &str) -> Event {
    Event::Caption {
        text: text.into(),
        final_: false,
    }
}

fn final_(text: &str) -> Event {
    Event::Caption {
        text: text.into(),
        final_: true,
    }
}

/// Every final caption's turn id and start, in the order they were emitted.
type Finals = std::sync::Arc<std::sync::Mutex<Vec<(u64, u64)>>>;

/// The detail of every status that carried one, in the order they were reported.
type Details = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

struct Recorder(mpsc::UnboundedSender<(Instant, Event)>, Finals, Details);

impl Events for Recorder {
    fn caption(&self, caption: Caption<'_>) {
        if caption.final_ {
            self.1
                .lock()
                .unwrap()
                .push((caption.turn_id, caption.start_ms));
        }
        let event = Event::Caption {
            text: caption.text.to_string(),
            final_: caption.final_,
        };
        let _ = self.0.send((Instant::now(), event));
    }

    fn status(&self, update: StatusUpdate) {
        let message = update.message;
        let detail = message.as_ref().and_then(|message| message.detail.clone());
        self.2.lock().unwrap().extend(detail);
        let event = Event::Status(update.state, message.map(|message| message.id));
        let _ = self.0.send((Instant::now(), event));
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the tests report whole seconds"
    )]
    fn usage(&self, update: crate::types::UsageUpdate) {
        let seconds = update.audio_seconds.unwrap() as u64;
        let _ = self.0.send((Instant::now(), Event::Usage(seconds)));
    }
}

/// A provider reduced to its control flow. The server speaks in bare words: `ready` confirms
/// setup, `text:…` revises the turn, `more:…` extends it as new transcript (restarting the
/// idle timer), `turnend` marks the end of the speaker's turn (`turnend:<ms>` with a grace of
/// its own), `hold`/`release` say whether they are mid-sentence, `final` completes the turn,
/// `goaway` (`goaway:<ms>` with the time it has left)/`closed`/`retry`/`fatal` steer the
/// connection, and `done:<seconds>` reports usage and closes, as Mistral's last event does. The client sends `setup`, `audio:<base64>`,
/// and `end` to start a close drain, which completes on the next final.
struct Fake {
    url: String,
    hold: bool,
    /// The setup message cannot be built, as a provider's could not from bad settings.
    broken_setup: bool,
    /// What its `prepare` does before each connection, as DeepL's session request would.
    prepare: Prepare,
    /// Send silence (a chunk tagged 0) after this long without audio.
    keepalive: Option<Duration>,
    /// Waits for `ready` before streaming. Without it the socket is accepted once open, as
    /// DeepL's is; the setup frame still goes out, so the server can tell connections apart.
    setup_ack: bool,
    /// Text of the turn not in the accumulator yet (`unshown:…`), which `before_finalize` adds,
    /// as DeepL does with the tentative start a concluded sentence left behind.
    unshown: String,
    /// `closing_json` emits no frame, as OpenAI subtitles does when its buffer was just committed.
    no_close_frame: bool,
    /// Usage comes only with the session's end, as Mistral's does.
    usage_on_close: bool,
    /// A final caption does not end a close drain; this long without caption text does, as for
    /// Gemini Live Translate.
    drain_quiet_after: Option<Duration>,
    /// Replays a handover's gap one chunk per this long, as DeepL's input speed limit asks.
    backlog_pace: Option<Duration>,
}

#[derive(Clone, Copy)]
enum Prepare {
    Ready,
    /// Slow preparation before connecting, to test that uptime starts once streaming opens.
    Delay(Duration),
    /// Never finishes: a session request that hangs.
    Hang,
    Reject(u16),
}

impl Fake {
    fn new(url: &str) -> Self {
        Self {
            url: url.into(),
            hold: false,
            broken_setup: false,
            prepare: Prepare::Ready,
            keepalive: None,
            setup_ack: true,
            unshown: String::new(),
            no_close_frame: false,
            usage_on_close: false,
            drain_quiet_after: None,
            backlog_pace: None,
        }
    }
}

fn end_of_turn(grace: Duration) -> MessageOutcome {
    MessageOutcome {
        signal: Signal::EndOfTurn(grace),
        ..MessageOutcome::default()
    }
}

impl RealtimeProtocol for Fake {
    const NAME: &'static str = "Fake";
    const AUDIO_FRAME: (&'static str, &'static str) = ("audio:", "");

    fn origin(&self) -> Origin {
        Origin::Microphone
    }

    async fn prepare(&mut self) -> Result<(), PrepareError> {
        match self.prepare {
            Prepare::Ready => Ok(()),
            Prepare::Delay(delay) => {
                sleep(delay).await;
                Ok(())
            }
            Prepare::Hang => std::future::pending().await,
            Prepare::Reject(status) => Err(PrepareError::Rejected(status)),
        }
    }

    fn connect_request(&self) -> anyhow::Result<Request> {
        Ok(self.url.as_str().into_client_request()?)
    }

    fn keepalive(&self) -> Option<Keepalive> {
        self.keepalive.map(|after| Keepalive {
            after,
            silence: AudioChunk { pcm_le: vec![0] },
        })
    }

    fn audio_idle_after(&self) -> Option<Duration> {
        None
    }

    fn backlog_pace(&self) -> Option<Duration> {
        self.backlog_pace
    }

    fn setup_json(&self) -> anyhow::Result<Option<String>> {
        anyhow::ensure!(!self.broken_setup, "the setup could not be serialized");
        Ok(Some("setup".into()))
    }

    fn wait_for_setup_complete(&self) -> bool {
        self.setup_ack
    }

    /// A chunk tagged `COMMIT` ends a turn, as OpenAI's client-side turn detection does.
    fn after_audio(&mut self, pcm_le: &[u8]) -> Option<String> {
        (pcm_le == [COMMIT]).then(|| "commit".into())
    }

    fn closing_json(&mut self) -> anyhow::Result<Vec<String>> {
        if self.no_close_frame {
            Ok(Vec::new())
        } else {
            Ok(vec!["end".into()])
        }
    }

    fn wait_for_usage_on_close(&self) -> bool {
        self.usage_on_close
    }

    fn drain_complete(&self, outcome: &MessageOutcome) -> bool {
        self.drain_quiet_after.is_none() && outcome.caption == CaptionUpdate::Final
    }

    fn drain_quiet_after(&self) -> Option<Duration> {
        self.drain_quiet_after
    }

    fn handle_message(&mut self, text: &str, acc: &mut TurnAccumulator) -> MessageOutcome {
        match text {
            "ready" => MessageOutcome::setup_complete(),
            "final" => MessageOutcome::caption(CaptionUpdate::Final),
            "turnend" => end_of_turn(TURN_GRACE),
            "hold" | "release" => {
                self.hold = text == "hold";
                MessageOutcome::default()
            }
            "goaway" => MessageOutcome::control(MessageControl::Handover { time_left: None }),
            "closed" => MessageOutcome::control(MessageControl::Closed),
            "fatal" => MessageOutcome::control(MessageControl::Fatal("refused".into())),
            "retry" => MessageOutcome::control(MessageControl::Reconnect("busy".into())),
            _ => {
                if let Some(text) = text.strip_prefix("text:") {
                    acc.text = text.into();
                    MessageOutcome::caption(CaptionUpdate::Interim)
                } else if let Some(text) = text.strip_prefix("source:") {
                    acc.source = text.into();
                    MessageOutcome::caption(CaptionUpdate::Interim)
                } else if let Some(text) = text.strip_prefix("more:") {
                    acc.text.push_str(text);
                    MessageOutcome::activity(CaptionUpdate::Interim)
                } else if let Some(text) = text.strip_prefix("unshown:") {
                    self.unshown = text.into();
                    MessageOutcome::default()
                } else if let Some(ms) = text.strip_prefix("turnend:") {
                    end_of_turn(Duration::from_millis(ms.parse().unwrap()))
                } else if let Some(seconds) = text.strip_prefix("done:") {
                    MessageOutcome {
                        usage: Some(ReportedUsage {
                            cost_usd: 0.01,
                            input_tokens: None,
                            output_tokens: None,
                            audio_seconds: Some(seconds.parse().unwrap()),
                        }),
                        ..MessageOutcome::control(MessageControl::Closed)
                    }
                } else if let Some(ms) = text.strip_prefix("goaway:") {
                    MessageOutcome::control(MessageControl::Handover {
                        time_left: Some(Duration::from_millis(ms.parse().unwrap())),
                    })
                } else {
                    MessageOutcome::default()
                }
            }
        }
    }

    fn finalize_after(&self) -> Option<Duration> {
        Some(FINALIZE_AFTER)
    }

    fn keeps_turn_open(&self, _acc: &TurnAccumulator) -> bool {
        self.hold
    }

    fn before_finalize(&mut self, acc: &mut TurnAccumulator) {
        if !self.unshown.is_empty() {
            acc.text = std::mem::take(&mut self.unshown);
        }
    }
}

/// The tag of a chunk after which the fake sends a frame of its own (`after_audio`).
const COMMIT: u8 = 0xc0;

/// The idle boundary and end-of-turn grace the fake asks for, Mistral's own values.
const FINALIZE_AFTER: Duration = Duration::from_millis(900);
const TURN_GRACE: Duration = Duration::from_millis(480);

/// One source's client, driven the way `SessionBuilder` drives it.
struct Client {
    events: mpsc::UnboundedReceiver<(Instant, Event)>,
    audio: mpsc::Sender<AudioChunk>,
    pause: watch::Sender<bool>,
    cancel: CancellationToken,
    task: JoinHandle<()>,
    finals: Finals,
    details: Details,
}

impl Client {
    fn start(url: &str) -> Self {
        Self::start_with(Fake::new(url))
    }

    fn start_with(fake: Fake) -> Self {
        Self::start_on(fake, SessionClock::start(), TurnCounter::default())
    }

    /// A client on a session's clock and a source's turn counter, as `SessionBuilder` makes
    /// one when a source starts, or is continued by another engine.
    fn start_on(fake: Fake, clock: SessionClock, turns: TurnCounter) -> Self {
        let finals = Finals::default();
        let details = Details::default();
        let (recorder, events) = mpsc::unbounded_channel();
        // The producer queue's real size: what a handover can hold without the runner's help.
        let (audio, audio_rx) = mpsc::channel(5);
        let (pause, pause_rx) = watch::channel(false);
        let cancel = CancellationToken::new();
        let task = tokio::spawn(run_session(
            Recorder(recorder, finals.clone(), details.clone()),
            fake,
            audio_rx,
            cancel.clone(),
            clock,
            pause_rx,
            Track { lane: 0, turns },
        ));
        Self {
            events,
            audio,
            pause,
            cancel,
            task,
            finals,
            details,
        }
    }

    /// The next event, which must be `expected`; returns when it was reported.
    async fn expect(&mut self, expected: Event) -> Instant {
        let (at, event) = timeout(GUARD, self.events.recv())
            .await
            .unwrap_or_else(|_| panic!("still waiting for {expected:?}"))
            .unwrap_or_else(|| panic!("the runner ended before {expected:?}"));
        assert_eq!(event, expected);
        at
    }

    /// The Reconnecting reported as the connection was lost, whose detail must be `reason`;
    /// returns when it was reported.
    async fn expect_lost(&mut self, reason: &str) -> Instant {
        let lost = Event::Status(SessionState::Reconnecting, Some(id::PROVIDER_RECONNECTING));
        let at = self.expect(lost).await;
        assert_eq!(self.details.lock().unwrap().last().unwrap(), reason);
        at
    }

    /// One 100 ms chunk from the producer, tagged so the server can tell them apart.
    fn speak(&self, tag: u8) {
        self.audio
            .try_send(AudioChunk { pcm_le: vec![tag] })
            .expect("the producer queue overflowed");
    }

    /// Wait for the runner to end, then check it reported nothing more.
    async fn finished(mut self) {
        timeout(GUARD, self.task)
            .await
            .expect("the runner did not end")
            .unwrap();
        if let Ok((_, event)) = self.events.try_recv() {
            panic!("unexpected {event:?}");
        }
    }
}

struct Server {
    listener: TcpListener,
    url: String,
}

impl Server {
    async fn bind() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        Self { listener, url }
    }

    /// The next connection that completes a WebSocket handshake and sends its setup. One the
    /// client abandoned mid-handshake is still in the listen backlog, and is skipped.
    async fn accept(&self) -> Peer {
        loop {
            let (stream, _) = timeout(GUARD, self.listener.accept())
                .await
                .expect("the client did not connect")
                .unwrap();
            // As the client does: a frame Nagle held back would wait out Linux's delayed-ACK
            // timer in real time, and the paused clock would race through it (see above).
            stream.set_nodelay(true).unwrap();
            let Ok(ws) = accept_async(stream).await else {
                continue;
            };
            let mut peer = Peer(ws);
            if peer.recv().await == Frame::Text("setup".into()) {
                return peer;
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Frame {
    Text(String),
    Audio(u8),
    Close,
    Gone,
}

struct Peer(WebSocketStream<TcpStream>);

fn frame(message: Option<Result<Message, tungstenite::Error>>) -> Option<Frame> {
    Some(match message {
        Some(Ok(Message::Text(text))) => match text.strip_prefix("audio:") {
            Some(data) => Frame::Audio(
                base64::engine::general_purpose::STANDARD
                    .decode(data)
                    .unwrap()[0],
            ),
            None => Frame::Text(text.to_string()),
        },
        Some(Ok(Message::Close(_))) => Frame::Close,
        // Reading a ping is what queues tungstenite's pong; the next read sends it.
        Some(Ok(_)) => return None,
        Some(Err(_)) | None => Frame::Gone,
    })
}

impl Peer {
    /// The next frame the client sent, answering its pings on the way.
    async fn recv(&mut self) -> Frame {
        loop {
            let message = timeout(GUARD, self.0.next())
                .await
                .expect("the client sent nothing");
            if let Some(frame) = frame(message) {
                return frame;
            }
        }
    }

    async fn send(&mut self, text: &str) {
        self.0.send(Message::text(text)).await.unwrap();
    }

    async fn ready(&mut self) {
        self.send("ready").await;
    }

    /// Close the connection with a WebSocket close code, as a provider refusing a setup does.
    async fn close(&mut self, code: u16, reason: &str) {
        let frame = CloseFrame {
            code: CloseCode::from(code),
            reason: reason.into(),
        };
        self.0.close(Some(frame)).await.unwrap();
    }

    /// Keep reading — and so answering pings — for `duration`; the audio heard meanwhile.
    async fn listen_for(&mut self, duration: Duration) -> Vec<u8> {
        let until = Instant::now() + duration;
        let mut heard = Vec::new();
        while let Ok(message) = timeout_at(until, self.0.next()).await {
            match frame(message) {
                Some(Frame::Audio(tag)) => heard.push(tag),
                Some(other) => panic!("unexpected {other:?}"),
                None => {}
            }
        }
        heard
    }
}

/// Connect, accept setup and report Running: the start every scenario shares.
async fn running(server: &Server) -> (Client, Peer, Instant) {
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.ready().await;
    let at = client.expect(status(SessionState::Running)).await;
    (client, peer, at)
}

#[tokio::test(start_paused = true)]
async fn pause_flushes_the_turn_and_resume_starts_afresh() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    client.speak(1);
    assert_eq!(peer.recv().await, Frame::Audio(1));
    peer.send("text:hello").await;
    client.expect(interim("hello")).await;

    let paused_at = Instant::now();
    client.pause.send_replace(true);
    // The closing frame goes out, and the provider's answer to it is still captioned.
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    peer.send("final").await;
    client.expect(final_("hello")).await;
    assert_eq!(peer.recv().await, Frame::Close);
    let at = client.expect(status(SessionState::Paused)).await;
    assert!(
        at - paused_at < CLOSE_DRAIN_TIMEOUT,
        "the drain ended on the provider's signal, not its timeout"
    );

    // A resume is a fresh start, not a recovery: Connecting, and no backoff.
    let resumed_at = Instant::now();
    client.pause.send_replace(false);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    assert!(Instant::now() - resumed_at < INITIAL_BACKOFF);
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;

    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    drop(peer);
    client.finished().await;
}

/// A Pause and a Resume straight after it: what is said from the Resume on waits for the next
/// socket, while the old one is still draining. What was said while paused does not.
#[tokio::test(start_paused = true)]
async fn speech_after_a_resume_during_the_close_is_kept_for_the_next_socket() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("text:hello").await;
    client.expect(interim("hello")).await;

    client.pause.send_replace(true);
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    client.speak(1);
    sleep(Duration::from_millis(500)).await;
    client.pause.send_replace(false);
    // Two seconds of speech, four times what the producer queue holds, into a drain that lasts.
    for tag in 2..=21 {
        client.speak(tag);
        sleep(Duration::from_millis(100)).await;
    }
    peer.send("final").await;
    client.expect(final_("hello")).await;
    client.expect(status(SessionState::Connecting)).await;
    let mut next = server.accept().await;
    client.speak(22);
    next.ready().await;
    client.expect(status(SessionState::Running)).await;
    assert_eq!(
        next.listen_for(Duration::from_secs(1)).await,
        (2..=22).collect::<Vec<u8>>()
    );

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// A handover that outlasts its backlog is losing speech, so the source stops saying Running
/// until the new connection takes over.
#[tokio::test(start_paused = true)]
async fn a_handover_that_loses_speech_reports_reconnecting() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.listen_for(STABLE_CONNECTION).await;
    peer.send("goaway").await;
    // A quiet connection: nothing to drain, and the old socket closes at once.
    let mut next = server.accept().await;
    let from = Instant::now();
    for tag in 1..=90 {
        client.speak(tag);
        sleep(Duration::from_millis(100)).await;
    }
    let at = client
        .expect_lost("moving to a new connection is taking longer than 7 seconds")
        .await;
    assert!(at - from >= Duration::from_secs(7));
    next.ready().await;
    client.expect(status(SessionState::Running)).await;
    assert_eq!(
        next.listen_for(Duration::from_secs(1)).await,
        (21..=90).collect::<Vec<u8>>()
    );

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// Nothing captioned for a while and nothing pending: the closing frame still goes out, but a
/// Pause in a quiet room must not wait out the drain.
#[tokio::test(start_paused = true)]
async fn pause_after_a_quiet_spell_closes_without_waiting() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("text:earlier").await;
    peer.send("final").await;
    client.expect(interim("earlier")).await;
    client.expect(final_("earlier")).await;
    peer.listen_for(QUIET_BEFORE_CLOSE).await;

    let paused_at = Instant::now();
    client.pause.send_replace(true);
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    assert_eq!(peer.recv().await, Frame::Close);
    let at = client.expect(status(SessionState::Paused)).await;
    assert!(
        at - paused_at < Duration::from_millis(500),
        "waited {:?}",
        at - paused_at
    );

    client.cancel.cancel();
    client.finished().await;
}

/// #370: Mistral says what a session used only in its last event. A Pause in a quiet room waits
/// for it, and no longer than it takes; one that never comes holds Pause for
/// `USAGE_DRAIN_TIMEOUT`, not the whole drain.
#[tokio::test(start_paused = true)]
async fn a_quiet_close_still_collects_the_usage_a_provider_reports_last() {
    tick_clock();
    let server = Server::bind().await;
    let mut fake = Fake::new(&server.url);
    fake.usage_on_close = true;
    let mut client = Client::start_with(fake);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;
    peer.listen_for(QUIET_BEFORE_CLOSE).await;

    let paused_at = Instant::now();
    client.pause.send_replace(true);
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    peer.send("done:30").await;
    client.expect(Event::Usage(30)).await;
    let at = client.expect(status(SessionState::Paused)).await;
    assert!(
        at - paused_at < Duration::from_millis(500),
        "waited {:?} after the usage",
        at - paused_at
    );

    // Resumed, quiet again, and this time the provider never answers.
    client.pause.send_replace(false);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;
    peer.listen_for(QUIET_BEFORE_CLOSE).await;
    let stopped_at = Instant::now();
    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    assert_eq!(peer.recv().await, Frame::Close);
    let waited = Instant::now() - stopped_at;
    assert!(
        waited >= USAGE_DRAIN_TIMEOUT && waited < CLOSE_DRAIN_TIMEOUT,
        "waited {waited:?}"
    );
    client.finished().await;
}

/// #376: a Resume that comes while a Pause is still closing the socket is never looked at by
/// that connection. It must not then end the backoff of the next one, which fails at once.
#[tokio::test(start_paused = true)]
async fn a_resume_during_the_close_does_not_skip_the_next_backoff() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("text:hello").await;
    client.expect(interim("hello")).await;

    client.pause.send_replace(true);
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    client.pause.send_replace(false);
    peer.send("final").await;
    client.expect(final_("hello")).await;

    client.expect(status(SessionState::Connecting)).await;
    let mut refused = server.accept().await;
    let failed_at = Instant::now();
    refused.send("retry").await;
    client
        .expect(Event::Status(
            SessionState::Reconnecting,
            Some(id::PROVIDER_RECONNECTING),
        ))
        .await;
    // Nor does one sent while it waits.
    client.pause.send_modify(|_| {});
    let at = client.expect(status(SessionState::Reconnecting)).await;
    assert!(
        at - failed_at >= INITIAL_BACKOFF,
        "reconnected after {:?}",
        at - failed_at
    );

    client.cancel.cancel();
    client.finished().await;
}

/// Gemini Live Translate closes a caption at every sentence and may never say it has finished:
/// the drain goes on past the first sentence, waits for the translation of source text already
/// shown, and ends once the translation has been still, well before its four seconds.
#[tokio::test(start_paused = true)]
async fn a_drain_without_a_signal_ends_once_the_caption_text_is_still() {
    const QUIET_AFTER: Duration = Duration::from_millis(500);
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start_with(Fake {
        drain_quiet_after: Some(QUIET_AFTER),
        ..Fake::new(&server.url)
    });
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;
    peer.send("more:First").await;
    client.expect(interim("First")).await;

    let paused_at = Instant::now();
    client.pause.send_replace(true);
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    peer.send("final").await;
    client.expect(final_("First")).await;
    peer.send("source:seconde").await;
    client.expect(interim("")).await;
    sleep(QUIET_AFTER * 2).await;
    peer.send("more:Second").await;
    let last = client.expect(interim("Second")).await;
    assert_eq!(peer.recv().await, Frame::Close);
    client.expect(final_("Second")).await;
    let at = client.expect(status(SessionState::Paused)).await;
    assert!(
        at - last >= QUIET_AFTER && at - paused_at < CLOSE_DRAIN_TIMEOUT,
        "took {:?}, {:?} after the last text",
        at - paused_at,
        at - last
    );

    client.cancel.cancel();
    client.finished().await;
}

/// The turn was finalized a moment ago, so nothing is pending, but the provider may still be
/// working on the speech that followed it: the drain runs, here to its deadline.
#[tokio::test(start_paused = true)]
async fn pause_straight_after_a_caption_still_drains() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.listen_for(QUIET_BEFORE_CLOSE).await;
    peer.send("text:just said").await;
    peer.send("final").await;
    client.expect(interim("just said")).await;
    client.expect(final_("just said")).await;

    let paused_at = Instant::now();
    client.pause.send_replace(true);
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    assert_eq!(peer.recv().await, Frame::Close);
    let at = client.expect(status(SessionState::Paused)).await;
    assert!(at - paused_at >= CLOSE_DRAIN_TIMEOUT);

    client.cancel.cancel();
    client.finished().await;
}

/// An interim left open is speech the provider has not finished with, however long ago it
/// last changed: the drain waits for its final.
#[tokio::test(start_paused = true)]
async fn pause_with_a_turn_still_open_drains_until_its_final() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("text:still open").await;
    client.expect(interim("still open")).await;
    peer.listen_for(QUIET_BEFORE_CLOSE).await;

    let paused_at = Instant::now();
    client.pause.send_replace(true);
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    sleep(Duration::from_secs(1)).await;
    peer.send("final").await;
    client.expect(final_("still open")).await;
    assert_eq!(peer.recv().await, Frame::Close);
    let at = client.expect(status(SessionState::Paused)).await;
    assert!(
        at - paused_at >= Duration::from_secs(1),
        "closed before the provider's final"
    );

    client.cancel.cancel();
    client.finished().await;
}

/// B2: the old socket is drained before the move, so the words it was still working on come
/// back as text instead of being dropped with it. The speech that goes on meanwhile is held
/// for the new socket rather than sent to one that has stopped listening, and the new one
/// then gets the whole gap in order.
#[tokio::test(start_paused = true)]
async fn a_planned_handover_drains_then_reconnects_at_once_and_replays_the_gap_in_order() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    client.speak(1);
    client.speak(2);
    assert_eq!(peer.listen_for(STABLE_CONNECTION).await, [1, 2]);
    peer.send("text:before the move").await;
    client.expect(interim("before the move")).await;

    let moved_at = Instant::now();
    peer.send("goaway").await;
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    // Speaking on while the old socket drains.
    client.speak(3);
    client.speak(4);
    sleep(Duration::from_millis(200)).await;
    peer.send("more: and its last words").await;
    client
        .expect(interim("before the move and its last words"))
        .await;
    peer.send("final").await;
    client
        .expect(final_("before the move and its last words"))
        .await;
    // Nothing more reached the old socket: the audio after the stream end is not in this.
    assert_eq!(peer.recv().await, Frame::Close);
    let mut next = server.accept().await;
    assert!(Instant::now() - moved_at < INITIAL_BACKOFF, "no backoff");

    // A second of speech while the new session sets up: twice what the producer queue holds.
    for tag in 5..=14 {
        client.speak(tag);
        sleep(Duration::from_millis(100)).await;
    }
    next.send("ready").await;
    // The source stayed Running throughout: no Reconnecting before this.
    client.expect(status(SessionState::Running)).await;
    client.speak(15);
    assert_eq!(
        next.listen_for(Duration::from_secs(1)).await,
        (3..=15).collect::<Vec<u8>>()
    );

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// The speaker's first words, spoken while the session opens and the provider confirms its
/// setup, go out in order once it streams.
#[tokio::test(start_paused = true)]
async fn speech_while_a_fresh_session_sets_up_is_sent_once_it_streams() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    // A second of speech while the provider takes its time to confirm the setup: twice what
    // the producer queue holds on its own.
    for tag in 1..=10 {
        client.speak(tag);
        sleep(Duration::from_millis(100)).await;
    }
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;
    client.speak(11);
    assert_eq!(
        peer.listen_for(Duration::from_secs(1)).await,
        (1..=11).collect::<Vec<u8>>()
    );

    drop(peer);
    client.cancel.cancel();
    client.finished().await;
}

/// A frame the provider sends after a chunk (OpenAI's commit) follows that chunk's audio, and
/// no other chunk's: live, and when a handover's gap is replayed on the next socket.
#[tokio::test(start_paused = true)]
async fn a_frame_after_a_chunk_follows_its_audio_live_and_in_a_replay() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    for tag in [1, COMMIT, 2] {
        client.speak(tag);
    }
    assert_eq!(peer.recv().await, Frame::Audio(1));
    assert_eq!(peer.recv().await, Frame::Audio(COMMIT));
    assert_eq!(peer.recv().await, Frame::Text("commit".into()));
    assert_eq!(peer.recv().await, Frame::Audio(2));
    assert!(peer.listen_for(STABLE_CONNECTION).await.is_empty());
    peer.send("text:moving").await;
    client.expect(interim("moving")).await;

    peer.send("goaway").await;
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    client.speak(COMMIT);
    client.speak(3);
    sleep(Duration::from_millis(200)).await;
    peer.send("final").await;
    client.expect(final_("moving")).await;
    assert_eq!(peer.recv().await, Frame::Close);
    let mut next = server.accept().await;
    next.ready().await;
    client.expect(status(SessionState::Running)).await;
    assert_eq!(next.recv().await, Frame::Audio(COMMIT));
    assert_eq!(next.recv().await, Frame::Text("commit".into()));
    assert_eq!(next.recv().await, Frame::Audio(3));

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// A chunk of `len` bytes, `tag` first. One larger than what the systems buffer for a socket makes
/// its send wait until the server reads, as a network that stands still does.
fn large(tag: u8, len: usize) -> AudioChunk {
    AudioChunk {
        pcm_le: vec![tag; len],
    }
}

/// A network that stands still for less than `SEND_TIMEOUT` delays the speech and loses none of it.
/// It used to lose all but the last tenth of a second, and nothing said so.
#[tokio::test(start_paused = true)]
async fn a_short_stall_of_the_network_delays_the_speech_and_loses_none() {
    tick_clock();
    let server = Server::bind().await;
    let (client, mut peer, _) = running(&server).await;
    client.audio.try_send(large(1, 6 << 20)).unwrap();
    // Two seconds, four times what the producer queue holds, in which the server reads nothing.
    for tag in 2..=21 {
        sleep(Duration::from_millis(100)).await;
        client.speak(tag);
    }
    assert_eq!(
        peer.listen_for(Duration::from_secs(2)).await,
        (1..=21).collect::<Vec<u8>>()
    );

    drop(peer);
    client.cancel.cancel();
    // Running throughout.
    client.finished().await;
}

/// Hand over with four seconds of speech in the gap, in chunks too large for the systems to buffer:
/// the client, the new connection, and when it began to stream.
async fn replaying_large(server: &Server) -> (Client, Peer, Instant) {
    let (mut client, mut peer, _) = running(server).await;
    peer.listen_for(STABLE_CONNECTION).await;
    peer.send("goaway").await;
    let mut next = server.accept().await;
    for tag in 1..=40 {
        client.audio.try_send(large(tag, 600_000)).unwrap();
        sleep(Duration::from_millis(100)).await;
    }
    next.ready().await;
    let at = client.expect(status(SessionState::Running)).await;
    (client, next, at)
}

/// What is said while a handover's gap is sent, however slowly, is sent after it: it used to be lost
/// beyond the half second that the producer queue holds.
#[tokio::test(start_paused = true)]
async fn speech_during_a_slow_replay_is_kept() {
    tick_clock();
    let server = Server::bind().await;
    let (client, mut peer, _) = replaying_large(&server).await;
    let speaking = async {
        for tag in 41..=70 {
            client.speak(tag);
            sleep(Duration::from_millis(100)).await;
        }
    };
    let hearing = async {
        let mut heard = Vec::new();
        while heard.last() != Some(&70) {
            let Frame::Audio(tag) = peer.recv().await else {
                panic!("expected audio after {heard:?}");
            };
            heard.push(tag);
            sleep(Duration::from_millis(80)).await;
        }
        heard
    };
    let ((), heard) = tokio::join!(speaking, hearing);
    assert_eq!(heard, (1..=70).collect::<Vec<u8>>());

    drop(peer);
    client.cancel.cancel();
    client.finished().await;
}

/// A Pause while a handover's gap is being sent takes no longer than any other: it used to wait
/// until all of it was out.
#[tokio::test(start_paused = true)]
async fn a_pause_during_a_slow_replay_is_obeyed() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = replaying_large(&server).await;
    let paused_at = Instant::now();
    client.pause.send_replace(true);
    // Twelve seconds for all of it.
    let listening = tokio::spawn(async move {
        while let Frame::Audio(_) = peer.recv().await {
            sleep(Duration::from_millis(300)).await;
        }
    });
    let at = client.expect(status(SessionState::Paused)).await;
    let waited = at - paused_at;
    assert!(
        waited < CLOSE_DRAIN_TIMEOUT + Duration::from_millis(500),
        "paused after {waited:?}"
    );

    listening.await.unwrap();
    client.cancel.cancel();
    client.finished().await;
}

/// DeepL's own replay pace.
const PACE: Duration = Duration::from_millis(60);

/// Connect, hand over with chunks 1 to `last` spoken in the gap, and return as the first of them
/// reaches the new socket: a paced replay under way, with the rest still held.
async fn replaying(server: &Server, last: u8, pace: Duration) -> (Client, Peer) {
    let mut client = Client::start_with(Fake {
        backlog_pace: Some(pace),
        ..Fake::new(&server.url)
    });
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;
    peer.listen_for(STABLE_CONNECTION).await;
    peer.send("goaway").await;
    // Nothing captioned lately, so the old socket closes at once.
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    assert_eq!(peer.recv().await, Frame::Close);
    let mut next = server.accept().await;
    for tag in 1..=last {
        client.speak(tag);
        sleep(Duration::from_millis(20)).await;
    }
    next.ready().await;
    client.expect(status(SessionState::Running)).await;
    assert_eq!(next.recv().await, Frame::Audio(1));
    (client, next)
}

/// Speech still waiting in a paced replay is sent before the socket closes for a Pause or Stop,
/// and its caption waited for; it used to be dropped.
#[tokio::test(start_paused = true)]
async fn a_pause_during_a_paced_replay_sends_the_rest_first() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer) = replaying(&server, 10, PACE).await;
    let paused_at = Instant::now();
    client.pause.send_replace(true);
    for tag in 2..=10 {
        assert_eq!(peer.recv().await, Frame::Audio(tag));
    }
    assert!(Instant::now() - paused_at >= PACE * 9);
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    peer.send("text:the gap").await;
    peer.send("final").await;
    client.expect(interim("the gap")).await;
    client.expect(final_("the gap")).await;
    assert_eq!(peer.recv().await, Frame::Close);
    client.expect(status(SessionState::Paused)).await;

    client.cancel.cancel();
    client.finished().await;
}

/// However much is held, sending it leaves the provider half the drain to caption it in, and a
/// close takes no longer than ever.
#[tokio::test(start_paused = true)]
async fn a_long_paced_replay_does_not_lengthen_a_close() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer) = replaying(&server, 60, PACE).await;
    let paused_at = Instant::now();
    client.pause.send_replace(true);
    while let Frame::Audio(_) = peer.recv().await {}
    let sent = Instant::now() - paused_at;
    assert!(
        sent >= CLOSE_DRAIN_TIMEOUT / 2
            && sent < CLOSE_DRAIN_TIMEOUT / 2 + Duration::from_millis(100),
        "sent for {sent:?}"
    );
    assert_eq!(peer.recv().await, Frame::Close);
    let at = client.expect(status(SessionState::Paused)).await;
    assert!(at - paused_at < CLOSE_DRAIN_TIMEOUT + Duration::from_millis(100));

    client.cancel.cancel();
    client.finished().await;
}

/// A second handover during a paced replay takes what is left of it to the next socket, ahead of
/// what is spoken since.
#[tokio::test(start_paused = true)]
async fn a_handover_during_a_paced_replay_keeps_the_rest() {
    tick_clock();
    let server = Server::bind().await;
    // Slow enough that the replay outlasts `STABLE_CONNECTION`, so the move is a planned one.
    let (mut client, mut peer) = replaying(&server, 10, Duration::from_secs(7)).await;
    let mut sent = vec![1];
    sent.extend(peer.listen_for(STABLE_CONNECTION).await);
    peer.send("closed").await;
    let mut next = server.accept().await;
    client.speak(11);
    next.ready().await;
    client.expect(status(SessionState::Running)).await;
    sent.extend(next.listen_for(STABLE_CONNECTION * 2).await);
    assert_eq!(sent, (1..=11).collect::<Vec<u8>>());

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// A provider that answers nothing after the stream end holds the handover for no longer than
/// the time it said it had left; the turn so far is still kept.
#[tokio::test(start_paused = true)]
async fn a_handover_drain_lasts_no_longer_than_the_time_left() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.listen_for(STABLE_CONNECTION).await;
    peer.send("text:cut short").await;
    client.expect(interim("cut short")).await;

    let moved_at = Instant::now();
    peer.send("goaway:500").await;
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    assert_eq!(peer.recv().await, Frame::Close);
    let at = client.expect(final_("cut short")).await;
    let drained = at - moved_at;
    assert!(
        drained >= Duration::from_millis(500) && drained < Duration::from_millis(600),
        "drained for {drained:?}"
    );
    let mut next = server.accept().await;
    next.ready().await;
    client.expect(status(SessionState::Running)).await;

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// B14: Stop aborts a cloud client still draining after its deadline. The turn it had open is
/// finalized as the task is dropped, so the windows never keep an interim no final replaces.
#[tokio::test(start_paused = true)]
async fn a_client_cut_off_mid_turn_still_finalizes_it() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("text:cut off").await;
    client.expect(interim("cut off")).await;

    client.task.abort();
    let ended = timeout(GUARD, &mut client.task).await.unwrap();
    assert!(ended.unwrap_err().is_cancelled());
    client.expect(final_("cut off")).await;
    assert!(client.events.try_recv().is_err(), "nothing more");
}

/// B11: a Stop during a handover's drain ends it at once, rather than waiting out the provider's
/// flush for up to `CLOSE_DRAIN_TIMEOUT`; the turn so far is still kept.
#[tokio::test(start_paused = true)]
async fn stop_during_a_handover_drain_takes_effect_at_once() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.listen_for(STABLE_CONNECTION).await;
    peer.send("text:interrupted").await;
    client.expect(interim("interrupted")).await;

    peer.send("goaway").await;
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    let stopped_at = Instant::now();
    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Close);
    let at = client.expect(final_("interrupted")).await;
    assert!(
        at - stopped_at < Duration::from_millis(100),
        "took {:?}",
        at - stopped_at
    );
    client.finished().await;
}

#[tokio::test(start_paused = true)]
async fn a_handover_straight_after_connecting_backs_off() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.listen_for(Duration::from_secs(2)).await;

    peer.send("goaway").await;
    let lost_at = client
        .expect_lost("Fake ended the session soon after it opened")
        .await;
    client.expect(status(SessionState::Reconnecting)).await;
    let _next = server.accept().await;
    assert!(Instant::now() - lost_at >= INITIAL_BACKOFF);

    client.cancel.cancel();
    client.finished().await;
}

/// OpenAI's `session.closed` and Mistral's `transcription.done` mid-session used to end the
/// source for good, with Idle and capture cancelled.
#[tokio::test(start_paused = true)]
async fn a_provider_ending_its_session_mid_stream_moves_to_a_new_one() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.listen_for(STABLE_CONNECTION).await;
    peer.send("text:last words").await;
    client.expect(interim("last words")).await;

    peer.send("closed").await;
    client.expect(final_("last words")).await;
    let mut next = server.accept().await;
    next.ready().await;
    client.expect(status(SessionState::Running)).await;

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

#[tokio::test(start_paused = true)]
async fn a_server_close_mid_stream_reconnects() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.0.close(None).await.unwrap();

    client.expect_lost("Fake closed the connection").await;
    client.expect(status(SessionState::Reconnecting)).await;
    let mut next = server.accept().await;
    next.ready().await;
    client.expect(status(SessionState::Running)).await;

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// A transient error is said as it happens, with the provider's words: the source used to keep
/// showing Running through the whole backoff, up to 16 seconds without captions, and then
/// reconnect without a reason.
#[tokio::test(start_paused = true)]
async fn a_transient_error_mid_stream_is_reported_before_the_backoff() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    let failed_at = Instant::now();
    peer.send("retry").await;
    let at = client.expect_lost("Fake — busy").await;
    assert!(at - failed_at < INITIAL_BACKOFF);
    let at = client.expect(status(SessionState::Reconnecting)).await;
    assert!(at - failed_at >= INITIAL_BACKOFF);

    client.cancel.cancel();
    client.finished().await;
}

/// B3: a close that carries a code says why. One worth retrying reconnects with backoff and
/// puts its code and reason in the Reconnecting detail; the open turn is kept.
#[tokio::test(start_paused = true)]
async fn a_coded_close_mid_stream_reconnects_and_says_why() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("text:cut off").await;
    client.expect(interim("cut off")).await;
    let closed_at = Instant::now();
    peer.close(1011, "Internal error encountered.").await;

    client
        .expect(Event::Status(
            SessionState::Reconnecting,
            Some(id::PROVIDER_RECONNECTING),
        ))
        .await;
    client.expect(final_("cut off")).await;
    client.expect(status(SessionState::Reconnecting)).await;
    let mut next = server.accept().await;
    assert!(Instant::now() - closed_at >= INITIAL_BACKOFF, "backed off");
    next.ready().await;
    client.expect(status(SessionState::Running)).await;

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// B3: a 1007 or 1008 after setup used to reconnect with backoff for ever. It is the server
/// refusing what it is sent, so it ends the source with the reason, keeping the turn so far.
#[tokio::test(start_paused = true)]
async fn a_refusing_close_mid_stream_ends_the_source() {
    for (code, reason) in [
        (1007, "Invalid JSON payload received."),
        (1008, "Policy violation."),
        (1011, "API key expired."),
    ] {
        tick_clock();
        let server = Server::bind().await;
        let (mut client, mut peer, _) = running(&server).await;
        peer.send("text:last words").await;
        client.expect(interim("last words")).await;
        peer.close(code, reason).await;

        client.expect(final_("last words")).await;
        client
            .expect(Event::Status(
                SessionState::Error,
                Some(id::PROVIDER_STOPPED),
            ))
            .await;
        client.finished().await;
    }
}

/// B12: a Normal Closure with no reason during setup says no more than the socket ending, so it
/// is retried within the cap rather than ending the source.
#[tokio::test(start_paused = true)]
async fn a_bare_normal_closure_during_setup_is_retried() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.close(1000, "").await;

    client
        .expect(Event::Status(
            SessionState::Reconnecting,
            Some(id::PROVIDER_RECONNECTING),
        ))
        .await;
    client.expect(status(SessionState::Reconnecting)).await;
    let mut next = server.accept().await;
    next.ready().await;
    client.expect(status(SessionState::Running)).await;

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// A socket the server drops mid-setup, with no closing handshake, arrives as a read error. It
/// is a failed setup like any other, so it counts towards the cap instead of reconnecting every
/// 16 seconds for the rest of the event.
#[tokio::test(start_paused = true)]
async fn a_socket_dropped_during_setup_counts_towards_the_setup_cap() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    for attempt in 1..=MAX_SETUP_FAILURES {
        drop(server.accept().await);
        if attempt < MAX_SETUP_FAILURES {
            client
                .expect(Event::Status(
                    SessionState::Reconnecting,
                    Some(id::PROVIDER_RECONNECTING),
                ))
                .await;
            client.expect(status(SessionState::Reconnecting)).await;
        } else {
            client
                .expect(Event::Status(
                    SessionState::Error,
                    Some(id::PROVIDER_STOPPED),
                ))
                .await;
        }
    }
    client.finished().await;
}

/// The operator's detail and the log name the close's code and reason, in setup and after.
#[test]
fn a_close_is_reported_with_its_code_and_reason() {
    let frame = |code: u16, reason: &str| CloseFrame {
        code: CloseCode::from(code),
        reason: reason.to_string().into(),
    };
    let RunEnd::Failed(error) = socket::stream_closed::<Fake>(Some(&frame(1011, "Busy."))) else {
        panic!("a retryable close reconnects");
    };
    assert_eq!(
        error.to_string(),
        "Fake closed the connection (close code 1011: Busy.)"
    );
    let RunEnd::Failed(error) = socket::stream_closed::<Fake>(None) else {
        panic!("a bare close reconnects");
    };
    assert_eq!(error.to_string(), "Fake closed the connection");
    let RunEnd::Fatal(message) = socket::stream_closed::<Fake>(Some(&frame(1008, "No."))) else {
        panic!("a policy close ends the source");
    };
    assert_eq!(message, "Fake closed the session (close code 1008: No.)");
    let RunEnd::SetupFailed { reason, close_code } =
        socket::setup_closed::<Fake>(Some(&frame(1000, "")))
    else {
        panic!("a bare normal closure during setup is retried");
    };
    assert_eq!(
        (reason.as_str(), close_code),
        (
            "Fake closed the connection during setup (close code 1000)",
            Some(1000)
        )
    );
}

/// A setup timeout is retried like any failure, but a setup that is never confirmed, however
/// often it is tried, still ends the source rather than reconnecting for the rest of the event.
#[tokio::test(start_paused = true)]
async fn a_setup_that_is_never_confirmed_ends_the_source_after_a_few_tries() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    let mut peers = Vec::new();
    for attempt in 1..=MAX_SETUP_FAILURES {
        // Held open and never answered.
        let started = Instant::now();
        peers.push(server.accept().await);
        let (at, event) = timeout(GUARD, client.events.recv()).await.unwrap().unwrap();
        assert!(at - started >= SETUP_TIMEOUT, "attempt {attempt}");
        if attempt < MAX_SETUP_FAILURES {
            assert_eq!(
                event,
                Event::Status(SessionState::Reconnecting, Some(id::PROVIDER_RECONNECTING))
            );
            client.expect(status(SessionState::Reconnecting)).await;
        } else {
            assert_eq!(
                event,
                Event::Status(SessionState::Error, Some(id::PROVIDER_STOPPED))
            );
        }
    }
    client.finished().await;
}

/// B1: Gemini Transcribe goes through setup every ten minutes, and a 1011 or 1013 ("try again
/// later") at one of them used to leave the source in Error until the operator restarted it.
#[tokio::test(start_paused = true)]
async fn a_close_worth_retrying_during_setup_reconnects_with_backoff() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    let closed_at = Instant::now();
    peer.close(1011, "Internal error encountered.").await;

    client
        .expect(Event::Status(
            SessionState::Reconnecting,
            Some(id::PROVIDER_RECONNECTING),
        ))
        .await;
    client.expect(status(SessionState::Reconnecting)).await;
    let mut next = server.accept().await;
    assert!(Instant::now() - closed_at >= INITIAL_BACKOFF, "backed off");
    next.ready().await;
    client.expect(status(SessionState::Running)).await;

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// A provider's own transient error in answer to setup — Gemini's UNAVAILABLE, as
/// `classify_json` reads it — is a failed setup, not the end of the source; and once a setup
/// is accepted, the failures before it no longer count towards the cap.
#[tokio::test(start_paused = true)]
async fn a_transient_error_during_setup_is_retried_and_an_accepted_setup_resets_the_count() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    for _ in 1..MAX_SETUP_FAILURES {
        let mut peer = server.accept().await;
        peer.send("retry").await;
        client.expect_lost("busy").await;
        client.expect(status(SessionState::Reconnecting)).await;
    }
    let mut accepted = server.accept().await;
    accepted.ready().await;
    client.expect(status(SessionState::Running)).await;
    accepted.0.close(None).await.unwrap();
    client.expect_lost("Fake closed the connection").await;
    client.expect(status(SessionState::Reconnecting)).await;

    // As many failures again, and still retrying: the count started over.
    for _ in 1..MAX_SETUP_FAILURES {
        let mut peer = server.accept().await;
        peer.send("retry").await;
        client.expect_lost("busy").await;
        client.expect(status(SessionState::Reconnecting)).await;
    }

    client.cancel.cancel();
    client.finished().await;
}

#[tokio::test(start_paused = true)]
async fn a_policy_close_during_setup_ends_the_source_at_once() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.close(1008, "Requested entity was not found.").await;

    client
        .expect(Event::Status(
            SessionState::Error,
            Some(id::PROVIDER_STOPPED),
        ))
        .await;
    client.finished().await;
}

#[tokio::test(start_paused = true)]
async fn stop_during_setup_closes_the_socket() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;

    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Close);
    // Stop reports nothing per source: the session publishes Idle once every client drained.
    client.finished().await;
}

#[tokio::test(start_paused = true)]
async fn pause_during_setup_closes_without_reporting_running() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;

    client.pause.send_replace(true);
    assert_eq!(peer.recv().await, Frame::Close);
    client.expect(status(SessionState::Paused)).await;

    client.cancel.cancel();
    client.finished().await;
}

/// The server's listener never accepts, so the WebSocket handshake hangs as it would on a
/// captive portal or a dead route.
#[tokio::test(start_paused = true)]
async fn pause_during_a_slow_connect_takes_effect_at_once() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start(&server.url);
    client.expect(status(SessionState::Connecting)).await;
    sleep(Duration::from_secs(1)).await;

    let paused_at = Instant::now();
    client.pause.send_replace(true);
    let at = client.expect(status(SessionState::Paused)).await;
    assert!(at - paused_at < Duration::from_millis(100));

    client.pause.send_replace(false);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;

    drop(peer);
    client.cancel.cancel();
    client.finished().await;
}

/// A recovery starts from live audio. The half second that the producer queue keeps of what was said
/// while it opened is not that: what followed it is lost.
#[tokio::test(start_paused = true)]
async fn a_recovery_does_not_start_with_the_beginning_of_the_gap() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, peer, _) = running(&server).await;
    drop(peer);
    let lost = Event::Status(SessionState::Reconnecting, Some(id::PROVIDER_RECONNECTING));
    client.expect(lost).await;
    client.expect(status(SessionState::Reconnecting)).await;
    let mut next = server.accept().await;
    for tag in 1..=10 {
        let _ = client.audio.try_send(large(tag, 1));
        sleep(Duration::from_millis(100)).await;
    }
    next.ready().await;
    client.expect(status(SessionState::Running)).await;
    client.speak(11);
    assert_eq!(next.listen_for(Duration::from_secs(1)).await, [11]);

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// No reads, so no pongs: the path looks open to the operating system and is dead.
#[tokio::test(start_paused = true)]
async fn a_peer_that_goes_silent_is_abandoned_for_a_new_connection() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, _silent, running_at) = running(&server).await;

    let at = client
        .expect_lost("Fake sent nothing, not even a pong, for 30 seconds")
        .await;
    let waited = at - running_at;
    assert!(
        waited >= INBOUND_TIMEOUT && waited < INBOUND_TIMEOUT + Duration::from_secs(5),
        "reconnected after {waited:?}"
    );
    client.expect(status(SessionState::Reconnecting)).await;
    let mut next = server.accept().await;
    next.ready().await;
    client.expect(status(SessionState::Running)).await;

    drop(next);
    client.cancel.cancel();
    client.finished().await;
}

/// The peer stops reading, so once the socket buffers fill a send cannot complete. That has
/// to end in a reconnect well before the inbound-silence check would notice.
#[tokio::test(start_paused = true)]
async fn a_send_that_cannot_complete_reconnects() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, _stalled, running_at) = running(&server).await;
    let audio = client.audio.clone();
    tokio::spawn(async move {
        // At most 64 MB, more than any loopback socket buffers.
        for _ in 0..64 {
            let _ = audio.try_send(AudioChunk {
                pcm_le: vec![0; 1 << 20],
            });
            sleep(Duration::from_millis(100)).await;
        }
    });

    let at = client
        .expect_lost("failed to send audio chunk: no progress for 3 seconds")
        .await;
    assert!(
        at - running_at < INBOUND_TIMEOUT,
        "took {:?}",
        at - running_at
    );

    client.cancel.cancel();
    client.finished().await;
}

/// Gemini Translate may answer `audioStreamEnd` with an error or a close (a live check is
/// pending). Either must end the drain quietly, keeping the turn already accumulated.
#[tokio::test(start_paused = true)]
async fn a_provider_error_while_closing_keeps_the_caption_and_reports_nothing() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("text:almost done").await;
    client.expect(interim("almost done")).await;

    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    peer.send("fatal").await;
    assert_eq!(peer.recv().await, Frame::Close);
    client.expect(final_("almost done")).await;
    client.finished().await;
}

/// Mistral's `turn.end`: the turn closes a grace after it, although its last words arrive in
/// between and each would restart the idle timer. The deadline goes with the turn, so the next
/// one, with no end detected yet, falls back to the idle timer.
#[tokio::test(start_paused = true)]
async fn the_end_of_a_turn_finalizes_after_its_grace_whatever_text_follows() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("more:The last words").await;
    client.expect(interim("The last words")).await;

    peer.send("turnend").await;
    let ended = Instant::now();
    assert!(peer.listen_for(Duration::from_millis(300)).await.is_empty());
    peer.send("more:.").await;
    client.expect(interim("The last words.")).await;
    let at = client.expect(final_("The last words.")).await;
    let after = at - ended;
    assert!(
        after >= TURN_GRACE && after < TURN_GRACE + Duration::from_millis(50),
        "took {after:?}"
    );

    peer.send("more:Next").await;
    let spoke = client.expect(interim("Next")).await;
    let after = client.expect(final_("Next")).await - spoke;
    assert!(
        after >= FINALIZE_AFTER && after < FINALIZE_AFTER + Duration::from_millis(50),
        "took {after:?}"
    );

    // Quiet for long enough that Stop closes without waiting for a drain.
    assert!(peer.listen_for(QUIET_BEFORE_CLOSE).await.is_empty());
    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    assert_eq!(peer.recv().await, Frame::Close);
    client.finished().await;
}

/// Mid-sentence, the idle boundary leaves the turn open and looks again a boundary later; it
/// closes once the provider no longer holds it, or at the latest once the text has been still
/// for `MAX_HOLD`.
#[tokio::test(start_paused = true)]
async fn a_held_turn_stays_open_until_released_or_too_long_still() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("hold").await;
    peer.send("more:Utilisez cet").await;
    client.expect(interim("Utilisez cet")).await;
    assert!(peer.listen_for(FINALIZE_AFTER * 2).await.is_empty());
    peer.send("more: enregistrement").await;
    let spoke = client.expect(interim("Utilisez cet enregistrement")).await;
    peer.send("release").await;
    let after = client.expect(final_("Utilisez cet enregistrement")).await - spoke;
    assert!(
        after >= FINALIZE_AFTER && after < FINALIZE_AFTER + Duration::from_millis(50),
        "took {after:?}"
    );

    peer.send("hold").await;
    peer.send("more:Une").await;
    let spoke = client.expect(interim("Une")).await;
    let after = client.expect(final_("Une")).await - spoke;
    assert!(
        after >= MAX_HOLD && after < MAX_HOLD + FINALIZE_AFTER + Duration::from_millis(50),
        "took {after:?}"
    );

    assert!(peer.listen_for(QUIET_BEFORE_CLOSE).await.is_empty());
    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    assert_eq!(peer.recv().await, Frame::Close);
    client.finished().await;
}

/// What the provider holds of the turn but has not shown goes out with it whenever the runner
/// closes the turn itself: at the idle boundary, and when the connection ends.
#[tokio::test(start_paused = true)]
async fn the_runner_closes_a_turn_with_what_the_provider_holds_unshown() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("more:Buenos").await;
    let spoke = client.expect(interim("Buenos")).await;
    peer.send("unshown:Buenos días").await;
    let after = client.expect(final_("Buenos días")).await - spoke;
    assert!(
        after >= FINALIZE_AFTER && after < FINALIZE_AFTER + Duration::from_millis(50),
        "took {after:?}"
    );

    peer.send("unshown:Hoy").await;
    peer.send("retry").await;
    client.expect_lost("Fake — busy").await;
    client.expect(final_("Hoy")).await;
    client.expect(status(SessionState::Reconnecting)).await;
    client.cancel.cancel();
    client.finished().await;
}

/// A key with a space or a zero-width character in it made a header (or, for Gemini, a URL)
/// that could not be built, and the source retried it every 16 seconds for the rest of the
/// event. Here the address itself has the space.
#[tokio::test(start_paused = true)]
async fn a_request_that_cannot_be_built_ends_the_source_without_retrying() {
    tick_clock();
    let mut client = Client::start("ws://not a host");
    client.expect(status(SessionState::Connecting)).await;
    client
        .expect(Event::Status(
            SessionState::Error,
            Some(id::PROVIDER_REJECTED),
        ))
        .await;
    client.finished().await;
}

#[tokio::test(start_paused = true)]
async fn a_setup_that_cannot_be_built_ends_the_source_before_connecting() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start_with(Fake {
        broken_setup: true,
        ..Fake::new(&server.url)
    });
    client.expect(status(SessionState::Connecting)).await;
    client
        .expect(Event::Status(
            SessionState::Error,
            Some(id::PROVIDER_REJECTED),
        ))
        .await;
    client.finished().await;
    assert!(
        timeout(Duration::from_secs(1), server.listener.accept())
            .await
            .is_err(),
        "a socket was opened for a setup that could not be sent"
    );
}

/// The idle boundary from the turn's last text falls inside the grace that `turn.end` starts.
/// The turn still waits the grace out: closing at the idle boundary is what left the final
/// "." on a line of its own.
#[tokio::test(start_paused = true)]
async fn the_end_of_a_turn_waits_out_its_grace_when_the_idle_boundary_comes_first() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("more:The last words").await;
    client.expect(interim("The last words")).await;
    // The idle boundary is now 300 ms after the `turn.end` below, inside its 480 ms grace.
    assert!(
        peer.listen_for(FINALIZE_AFTER - Duration::from_millis(300))
            .await
            .is_empty()
    );

    peer.send("turnend").await;
    let ended = Instant::now();
    // Past that boundary, and still inside the grace.
    assert!(peer.listen_for(Duration::from_millis(400)).await.is_empty());
    peer.send("more:.").await;
    client.expect(interim("The last words.")).await;
    let after = client.expect(final_("The last words.")).await - ended;
    assert!(
        after >= TURN_GRACE && after < TURN_GRACE + Duration::from_millis(50),
        "took {after:?}"
    );

    assert!(peer.listen_for(QUIET_BEFORE_CLOSE).await.is_empty());
    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    assert_eq!(peer.recv().await, Frame::Close);
    client.finished().await;
}

/// Mistral's grace is its streaming delay, which can be 2.4 seconds: longer than the idle
/// boundary that text arriving inside it would set. That text must not bring the end forward.
#[tokio::test(start_paused = true)]
async fn text_inside_a_long_grace_does_not_close_the_turn_early() {
    const LONG_GRACE: Duration = Duration::from_millis(2_400);
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("more:Une phrase").await;
    client.expect(interim("Une phrase")).await;

    peer.send("turnend:2400").await;
    let ended = Instant::now();
    assert!(peer.listen_for(Duration::from_millis(500)).await.is_empty());
    peer.send("more: entière.").await;
    client.expect(interim("Une phrase entière.")).await;
    let after = client.expect(final_("Une phrase entière.")).await - ended;
    assert!(
        after >= LONG_GRACE && after < LONG_GRACE + Duration::from_millis(50),
        "took {after:?}"
    );

    assert!(peer.listen_for(QUIET_BEFORE_CLOSE).await.is_empty());
    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    assert_eq!(peer.recv().await, Frame::Close);
    client.finished().await;
}

/// A provider's step before connecting is cut short by Stop, and by Pause, as the handshake is;
/// one that hangs past the connect timeout is retried.
#[tokio::test(start_paused = true)]
async fn a_hanging_preparation_yields_to_pause_stop_and_its_timeout() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start_with(Fake {
        prepare: Prepare::Hang,
        ..Fake::new(&server.url)
    });
    client.expect(status(SessionState::Connecting)).await;
    let at = Instant::now();
    client
        .expect(Event::Status(
            SessionState::Reconnecting,
            Some(id::PROVIDER_RECONNECTING),
        ))
        .await;
    assert!(
        Instant::now() - at >= Duration::from_secs(15),
        "the connect timeout"
    );

    client.pause.send_replace(true);
    client.expect(status(SessionState::Paused)).await;
    client.pause.send_replace(false);
    client.expect(status(SessionState::Connecting)).await;
    let stopped_at = Instant::now();
    client.cancel.cancel();
    client.finished().await;
    assert!(Instant::now() - stopped_at < Duration::from_secs(1));
    assert!(
        timeout(Duration::from_secs(1), server.listener.accept())
            .await
            .is_err(),
        "no socket opens before the preparation is done"
    );
}

/// A preparation the provider refused ends the source as a refused handshake does.
#[tokio::test(start_paused = true)]
async fn a_refused_preparation_ends_the_source() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start_with(Fake {
        prepare: Prepare::Reject(403),
        ..Fake::new(&server.url)
    });
    client.expect(status(SessionState::Connecting)).await;
    client
        .expect(Event::Status(
            SessionState::Error,
            Some(id::PROVIDER_REJECTED),
        ))
        .await;
    client.finished().await;
}

/// A source that sends nothing — system audio while nothing plays — still sends the provider
/// silence before it gives up on the session, and only when nothing else went out.
#[tokio::test(start_paused = true)]
async fn a_quiet_source_sends_silence_to_a_provider_that_needs_it() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start_with(Fake {
        keepalive: Some(Duration::from_secs(5)),
        ..Fake::new(&server.url)
    });
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;

    assert_eq!(peer.listen_for(Duration::from_millis(11_500)).await, [0, 0]);
    // Speech resets the wait: nothing extra while audio flows.
    for tag in 1..=3 {
        client.speak(tag);
        sleep(Duration::from_secs(2)).await;
    }
    assert_eq!(
        peer.listen_for(Duration::from_millis(2_500)).await,
        [1, 2, 3]
    );
    assert_eq!(peer.listen_for(Duration::from_secs(5)).await, [0]);

    client.cancel.cancel();
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    drop(peer);
    client.finished().await;
}

/// A provider that confirms no setup and closes every socket as soon as it opens, saying
/// nothing, is refusing it: each such connection counts as a failed setup, and the fifth in a
/// row ends the source instead of reconnecting every 16 seconds for the rest of the event.
#[tokio::test(start_paused = true)]
async fn a_socket_closed_at_once_without_a_word_counts_towards_the_setup_cap() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start_with(Fake {
        setup_ack: false,
        ..Fake::new(&server.url)
    });
    client.expect(status(SessionState::Connecting)).await;
    for attempt in 1..=MAX_SETUP_FAILURES {
        let mut peer = server.accept().await;
        // Open is all the acceptance such a provider gives.
        client.expect(status(SessionState::Running)).await;
        peer.0.close(None).await.unwrap();
        if attempt < MAX_SETUP_FAILURES {
            client
                .expect(Event::Status(
                    SessionState::Reconnecting,
                    Some(id::PROVIDER_RECONNECTING),
                ))
                .await;
            client.expect(status(SessionState::Reconnecting)).await;
        } else {
            client
                .expect(Event::Status(
                    SessionState::Error,
                    Some(id::PROVIDER_STOPPED),
                ))
                .await;
        }
    }
    client.finished().await;
}

/// Only a connection that ends early and silent counts. One that stays open in a quiet room,
/// or that the provider spoke on before closing, reconnects as ever, however often.
#[tokio::test(start_paused = true)]
async fn a_quiet_socket_that_stays_open_or_one_that_spoke_is_not_a_failed_setup() {
    tick_clock();
    let server = Server::bind().await;
    let mut client = Client::start_with(Fake {
        setup_ack: false,
        ..Fake::new(&server.url)
    });
    client.expect(status(SessionState::Connecting)).await;
    for attempt in 0..=MAX_SETUP_FAILURES {
        let mut peer = server.accept().await;
        client.expect(status(SessionState::Running)).await;
        if attempt % 2 == 0 {
            assert!(peer.listen_for(UNCONFIRMED_OPEN).await.is_empty());
            peer.0.close(None).await.unwrap();
            client.expect_lost("Fake closed the connection").await;
        } else {
            peer.send("text:hola").await;
            peer.0.close(None).await.unwrap();
            client.expect(interim("hola")).await;
            client.expect_lost("Fake closed the connection").await;
            client.expect(final_("hola")).await;
        }
        client.expect(status(SessionState::Reconnecting)).await;
    }
    client.cancel.cancel();
    client.finished().await;
}

/// The tentative start of a sentence that a provider holds but has not shown (DeepL's, after a
/// concluded sentence) is speech still to come: a Pause drains for it, although the
/// accumulator is empty and nothing has been captioned for a while.
#[tokio::test(start_paused = true)]
async fn pause_drains_while_the_provider_holds_words_still_to_come() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;
    peer.send("hold").await;
    peer.listen_for(QUIET_BEFORE_CLOSE).await;

    client.pause.send_replace(true);
    assert_eq!(peer.recv().await, Frame::Text("end".into()));
    sleep(Duration::from_secs(1)).await;
    peer.send("text:the rest").await;
    peer.send("final").await;
    client.expect(interim("the rest")).await;
    client.expect(final_("the rest")).await;
    assert_eq!(peer.recv().await, Frame::Close);
    client.expect(status(SessionState::Paused)).await;

    client.cancel.cancel();
    client.finished().await;
}

/// One source's caption turns on the server's side: `text:` then `final`, once per line.
async fn caption_lines(client: &mut Client, peer: &mut Peer, lines: &[&str]) {
    for line in lines {
        peer.send(&format!("text:{line}")).await;
        client.expect(interim(line)).await;
        peer.send("final").await;
        client.expect(final_(line)).await;
        sleep(Duration::from_millis(200)).await;
    }
}

/// #248: the provider ends a source on its quota, and the operator continues it with another
/// engine, in the same session. The new client, on the same clock and turn counter, captions
/// with turn ids above every one the first used and times that never go back.
#[tokio::test(start_paused = true)]
async fn a_fatal_end_then_a_switch_continues_the_source_with_increasing_turn_ids() {
    tick_clock();
    let clock = SessionClock::start();
    let turns = TurnCounter::default();
    let first = Server::bind().await;
    let mut client = Client::start_on(Fake::new(&first.url), clock, turns.clone());
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = first.accept().await;
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;
    caption_lines(&mut client, &mut peer, &["one", "two"]).await;
    peer.send("fatal").await;
    client
        .expect(Event::Status(
            SessionState::Error,
            Some(id::PROVIDER_STOPPED),
        ))
        .await;
    let before = client.finals.lock().unwrap().clone();
    assert!(client.cancel.is_cancelled(), "the source ended");
    client.finished().await;

    let second = Server::bind().await;
    let mut replacement = Client::start_on(Fake::new(&second.url), clock, turns);
    replacement.expect(status(SessionState::Connecting)).await;
    let mut peer = second.accept().await;
    peer.ready().await;
    replacement.expect(status(SessionState::Running)).await;
    caption_lines(&mut replacement, &mut peer, &["three", "four"]).await;
    let after = replacement.finals.lock().unwrap().clone();

    let all: Vec<_> = before.iter().chain(&after).collect();
    assert_eq!(all.len(), 4);
    assert!(
        all.windows(2).all(|pair| pair[1].0 > pair[0].0),
        "turn ids went back: {all:?}"
    );
    assert!(
        all.windows(2).all(|pair| pair[1].1 >= pair[0].1),
        "times went back: {all:?}"
    );
    replacement.cancel.cancel();
    replacement.finished().await;
}

/// The other source captions on through the switch: its turn ids and its connection are its
/// own, and it reports nothing while the failed source is replaced beside it.
#[tokio::test(start_paused = true)]
async fn the_other_source_captions_through_a_switch() {
    tick_clock();
    let clock = SessionClock::start();
    let room = Server::bind().await;
    let mut microphone = Client::start_on(Fake::new(&room.url), clock, TurnCounter::default());
    microphone.expect(status(SessionState::Connecting)).await;
    let mut room_peer = room.accept().await;
    room_peer.ready().await;
    microphone.expect(status(SessionState::Running)).await;

    let remote = Server::bind().await;
    let system_turns = TurnCounter::default();
    let mut system = Client::start_on(Fake::new(&remote.url), clock, system_turns.clone());
    system.expect(status(SessionState::Connecting)).await;
    let mut remote_peer = remote.accept().await;
    remote_peer.ready().await;
    system.expect(status(SessionState::Running)).await;

    caption_lines(&mut microphone, &mut room_peer, &["hello"]).await;
    remote_peer.send("fatal").await;
    system
        .expect(Event::Status(
            SessionState::Error,
            Some(id::PROVIDER_STOPPED),
        ))
        .await;
    system.finished().await;
    caption_lines(&mut microphone, &mut room_peer, &["still here"]).await;

    let replaced = Server::bind().await;
    let mut system = Client::start_on(Fake::new(&replaced.url), clock, system_turns);
    system.expect(status(SessionState::Connecting)).await;
    let mut replaced_peer = replaced.accept().await;
    replaced_peer.ready().await;
    system.expect(status(SessionState::Running)).await;
    caption_lines(&mut microphone, &mut room_peer, &["and again"]).await;
    caption_lines(&mut system, &mut replaced_peer, &["back"]).await;

    let ids: Vec<u64> = microphone
        .finals
        .lock()
        .unwrap()
        .iter()
        .map(|f| f.0)
        .collect();
    assert_eq!(ids, [0, 1, 2], "the microphone's own ids, untouched");
    assert!(
        microphone.events.try_recv().is_err(),
        "no status from the microphone"
    );
    for client in [microphone, system] {
        client.cancel.cancel();
        client.finished().await;
    }
}

/// #337: a provider-emitted final caption disarms the turn timer so a stale idle boundary
/// cannot fire against the next turn's leading source text and emit an empty translation.
#[tokio::test(start_paused = true)]
async fn a_provider_final_disarms_the_turn_timer() {
    tick_clock();
    let server = Server::bind().await;
    let (mut client, mut peer, _) = running(&server).await;

    // Arm the idle timer on turn 0, then close turn 0 with a provider Final (`Signal::None`).
    peer.send("more:first").await;
    client.expect(interim("first")).await;
    peer.send("final").await;
    client.expect(final_("first")).await;

    // Leading source text for turn 1 arrives before the old idle boundary would have fired.
    sleep(Duration::from_millis(100)).await;
    peer.send("source:next").await;
    client.expect(interim("")).await;

    // Wait well past FINALIZE_AFTER: the timer was disarmed, so turn 1 stays open until its
    // translation arrives.
    sleep(FINALIZE_AFTER * 2).await;
    assert!(
        client.events.try_recv().is_err(),
        "stale turn timer finalized the next turn with empty translation text"
    );

    peer.send("more:translated").await;
    client.expect(interim("translated")).await;
    peer.send("final").await;
    client.expect(final_("translated")).await;

    drop(peer);
    client.cancel.cancel();
    client.finished().await;
}

/// #338: even when `closing_json` produces no new frame (e.g. OpenAI subtitles with an empty
/// buffer and a commit already in flight), a protocol whose `keeps_turn_open` is true still
/// drains before closing.
#[tokio::test(start_paused = true)]
async fn drain_waits_when_keeps_turn_open_even_without_a_closing_frame() {
    tick_clock();
    let server = Server::bind().await;
    let mut fake = Fake::new(&server.url);
    fake.no_close_frame = true;
    let mut client = Client::start_with(fake);
    client.expect(status(SessionState::Connecting)).await;
    let mut peer = server.accept().await;
    peer.ready().await;
    client.expect(status(SessionState::Running)).await;

    peer.send("hold").await;
    peer.listen_for(QUIET_BEFORE_CLOSE).await;

    client.pause.send_replace(true);
    sleep(Duration::from_secs(1)).await;
    peer.send("text:in flight").await;
    peer.send("final").await;
    client.expect(interim("in flight")).await;
    client.expect(final_("in flight")).await;
    assert_eq!(peer.recv().await, Frame::Close);
    client.expect(status(SessionState::Paused)).await;

    client.cancel.cancel();
    client.finished().await;
}

/// #345: uptime is measured from when streaming starts, not from before `prepare` and setup.
/// A slow prepare + setup whose total elapsed time exceeds `STABLE_CONNECTION` must still back
/// off on an immediate `goaway`.
#[tokio::test(start_paused = true)]
async fn slow_prepare_and_setup_do_not_count_as_stable_streaming_uptime() {
    tick_clock();
    let server = Server::bind().await;
    let mut fake = Fake::new(&server.url);
    fake.prepare = Prepare::Delay(Duration::from_secs(14));
    let mut client = Client::start_with(fake);
    client.expect(status(SessionState::Connecting)).await;

    let mut peer = server.accept().await;
    sleep(Duration::from_secs(14)).await;
    peer.send("ready").await;
    client.expect(status(SessionState::Running)).await;

    // 14 s prepare + 14 s setup + 5 s streaming = 33 s wall time (> STABLE_CONNECTION = 30 s),
    // but only 5 s of streaming uptime: an immediate handover must back off.
    peer.listen_for(Duration::from_secs(5)).await;
    let moved_at = Instant::now();
    peer.send("goaway").await;
    client
        .expect_lost("Fake ended the session soon after it opened")
        .await;
    client.expect(status(SessionState::Reconnecting)).await;
    let _next = server.accept().await;
    assert!(
        Instant::now() - moved_at >= INITIAL_BACKOFF,
        "handover after only 5 s of streaming must back off"
    );

    client.cancel.cancel();
    client.finished().await;
}
