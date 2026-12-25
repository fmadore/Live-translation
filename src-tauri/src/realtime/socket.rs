//! One connection's life: `open` (connect and setup), `pump` (audio out, provider messages in)
//! and `graceful_close`. Every way it can end is a `RunEnd`; what happens next is the
//! policy's decision.

use std::collections::VecDeque;
use std::time::Duration;

use anyhow::Context;
use futures_util::{SinkExt, StreamExt, stream::SplitSink, stream::SplitStream};
use tokio::net::TcpStream;
use tokio::sync::mpsc::Receiver;
use tokio::time::{Instant, MissedTickBehavior, sleep, sleep_until, timeout, timeout_at};
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::{Bytes, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async_with_config};
use tokio_util::sync::CancellationToken;

use super::policy::{RunEnd, unconfirmed_end};
use super::send_timer::{Due, SendTimer};
use super::turn_timer::TurnTimer;
use super::wire::{Close, Verdict};
use super::{
    CaptionUpdate, Events, MessageControl, MessageOutcome, PauseRx, RealtimeProtocol, Signal,
    TurnAccumulator, apply_caption, close_turn, emit_caption,
};
use crate::audio::{AudioChunk, CHUNK_MS};
use crate::errors::{AppError, id};
use crate::types::{Origin, SessionState, StatusUpdate};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
pub(super) const SETUP_TIMEOUT: Duration = Duration::from_secs(15);
pub(super) const CLOSE_DRAIN_TIMEOUT: Duration = Duration::from_secs(4);
/// How long a connection must have produced no caption at all, with nothing pending, before a
/// close skips its drain. Speech still in flight surfaces as a caption within the providers'
/// one-to-three-second latency, so after three quiet seconds there is nothing to wait for — and
/// a Pause in a silent room should not hold the operator for the whole drain.
pub(super) const QUIET_BEFORE_CLOSE: Duration = Duration::from_secs(3);
/// How long a close with nothing left to caption waits for a provider that reports its usage only
/// as the session ends; see `RealtimeProtocol::wait_for_usage_on_close`. One round trip, with
/// room for a slow network, and short enough that Pause still feels immediate.
pub(super) const USAGE_DRAIN_TIMEOUT: Duration = Duration::from_millis(1_500);
/// One frame is at most a few kilobytes, so a send that has made no progress for this long is
/// a path that has stopped carrying data, not a slow one.
pub(super) const SEND_TIMEOUT: Duration = Duration::from_secs(3);
/// A healthy peer answers a ping even when it has nothing to say, so a quiet provider —
/// silence in the room, or a translation stream between turns — still proves the path works.
const PING_INTERVAL: Duration = Duration::from_secs(15);
/// Two unanswered pings: the path is gone (a Wi-Fi handoff, a dropped NAT entry) even though
/// the operating system has not noticed yet.
pub(super) const INBOUND_TIMEOUT: Duration = Duration::from_secs(30);
/// How many chunks a `Backlog` holds, about seven seconds: a handover's drain of the old socket (at
/// most `CLOSE_DRAIN_TIMEOUT`), then the new one's TLS handshake and setup round trip, with room to
/// spare. Beyond it the oldest audio goes while no socket takes any, so a stuck reconnect cannot
/// grow it; a socket that falls this far behind is given up (`Backlog::overflows`).
const BACKLOG: usize = 70;
/// The same in seconds, for what the operator is told.
const BACKLOG_SECONDS: usize = BACKLOG * CHUNK_MS / 1_000;

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// What one connection reads from and reports to, borrowed from `run_session` for its length.
pub(super) struct SocketIo<'a, E> {
    pub events: &'a E,
    pub cancel: &'a CancellationToken,
    pub pause: &'a mut PauseRx,
    /// Outlives a connection: a handover fills it while the old socket drains, and the new
    /// one sends it once set up. A Pause that is resumed while the old socket drains fills it too.
    pub backlog: &'a mut Backlog,
    /// Whether this connection takes over from a planned handover, whose source still says Running.
    pub handover: bool,
    /// Whether the speech that goes on while this connection opens is held for it.
    pub catch_up: bool,
}

impl<E: Events> SocketIo<'_, E> {
    /// Wait for one `step` of opening a connection, which can take as long as a slow network or
    /// provider does. Stop and Pause are obeyed meanwhile: `Err` is the end they bring, and the
    /// step is abandoned.
    async fn wait_for<T>(
        &mut self,
        step: impl Future<Output = T>,
        origin: Origin,
        lane: u8,
    ) -> Result<T, RunEnd> {
        tokio::pin!(step);
        loop {
            tokio::select! {
                _ = self.cancel.cancelled() => return Err(RunEnd::Stopped),
                Ok(()) = self.pause.changed() => {
                    if *self.pause.borrow_and_update() {
                        self.backlog.forget();
                        return Err(RunEnd::Paused);
                    }
                }
                Some(chunk) = self.backlog.audio_rx.recv(), if self.catch_up => {
                    self.hold(chunk, origin, lane);
                }
                done = &mut step => return Ok(done),
            }
        }
    }

    /// Hold a chunk for the connection being opened.
    fn hold(&mut self, chunk: AudioChunk, origin: Origin, lane: u8) {
        if self.backlog.push(chunk) && self.handover {
            report_lost_audio(self.events, origin, lane);
        }
    }
}

/// A handover has gone on for longer than its backlog holds, so speech is being lost: say so
/// while it is, rather than leave the source Running. The next connection reports Running again.
fn report_lost_audio(events: &impl Events, origin: Origin, lane: u8) {
    tracing::warn!(
        ?origin,
        "a handover is taking longer than {BACKLOG_SECONDS} s; dropping the oldest audio"
    );
    events.status(StatusUpdate::lane(
        origin,
        lane,
        SessionState::Reconnecting,
        Some(AppError::with(
            id::PROVIDER_RECONNECTING,
            format!("moving to a new connection is taking longer than {BACKLOG_SECONDS} seconds"),
        )),
    ));
}

struct Connection {
    write: SplitSink<Socket, Message>,
    read: SplitStream<Socket>,
    /// When the peer last sent anything at all, pongs included.
    last_inbound: Instant,
    /// Whether the peer has sent a message of its own (a text or binary frame, not a pong or
    /// a close) since setup: for a provider without a setup acknowledgement, the sign that it
    /// took the connection.
    heard: bool,
}

impl Connection {
    /// Send one frame, bounded. On a dead path a send otherwise waits until Windows gives up
    /// retransmitting, minutes in which the client sees neither Pause nor Stop.
    async fn send(&mut self, message: Message, what: &'static str) -> Result<(), RunEnd> {
        match timeout(SEND_TIMEOUT, self.write.send(message)).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) => Err(anyhow::Error::from(error).context(what).into()),
            Err(_) => Err(RunEnd::Failed(anyhow::anyhow!(
                "{what}: no progress for {} seconds",
                SEND_TIMEOUT.as_secs()
            ))),
        }
    }

    /// One chunk's audio frame, then whatever the provider sends after it
    /// (`RealtimeProtocol::after_audio`). Both are built before either is sent: a borrow of the
    /// protocol held across a send would make every client future require a `Sync` protocol.
    async fn send_chunk<P: RealtimeProtocol>(
        &mut self,
        proto: &mut P,
        pcm_le: &[u8],
    ) -> Result<(), RunEnd> {
        let frame = P::audio_frame(pcm_le);
        let after = proto.after_audio(pcm_le);
        for frame in std::iter::once(frame).chain(after) {
            self.send(Message::Text(frame.into()), "failed to send audio chunk")
                .await?;
        }
        Ok(())
    }

    /// Best effort: the connection is ending either way.
    async fn close(&mut self) {
        let _ = timeout(SEND_TIMEOUT, self.write.send(Message::Close(None))).await;
    }
}

/// One source's audio on its way to the provider: what the producer has queued, and what is held
/// here until it can be sent, while a socket opens, the one before it drains, or the network keeps
/// a send waiting. The producer's five slots alone keep half a second and drop the rest, so the
/// gap becomes latency instead.
pub(super) struct Backlog {
    audio_rx: Receiver<AudioChunk>,
    chunks: VecDeque<AudioChunk>,
    dropped: usize,
}

impl Backlog {
    pub(super) fn new(audio_rx: Receiver<AudioChunk>) -> Self {
        Self {
            audio_rx,
            chunks: VecDeque::new(),
            dropped: 0,
        }
    }

    fn is_full(&self) -> bool {
        self.chunks.len() == BACKLOG
    }

    /// Whether no audio waits to be sent, here or with the producer.
    fn is_empty(&self) -> bool {
        self.chunks.is_empty() && self.audio_rx.is_empty()
    }

    /// Whether the producer has no room left either, so that what is said now is lost. The network
    /// has then carried less than was said for a while, and the captions are as late as they may get.
    fn overflows(&self) -> bool {
        self.is_full() && self.audio_rx.capacity() == 0
    }

    /// Wait for a `send`, and hold what is said meanwhile. What finds no room stays with the
    /// producer.
    async fn hold_while<T>(&mut self, send: impl Future<Output = T>) -> T {
        tokio::pin!(send);
        loop {
            tokio::select! {
                biased;
                sent = &mut send => return sent,
                Some(chunk) = self.audio_rx.recv(), if !self.is_full() => {
                    self.chunks.push_back(chunk);
                }
            }
        }
    }

    /// Hold `chunk`. True when it is the first that made the oldest go.
    fn push(&mut self, chunk: AudioChunk) -> bool {
        let full = self.is_full();
        if full {
            self.chunks.pop_front();
            self.dropped += 1;
        }
        self.chunks.push_back(chunk);
        full && self.dropped == 1
    }

    /// Forget all that was said up to now, and return how many chunks that was: after a failure or
    /// a pause it is stale, not a handover's gap.
    pub(super) fn forget(&mut self) -> usize {
        let mut forgotten = std::mem::take(&mut self.chunks).len();
        self.dropped = 0;
        while self.audio_rx.try_recv().is_ok() {
            forgotten += 1;
        }
        forgotten
    }
}

/// How one connection ended, whether the provider had accepted its setup first, and how long it
/// streamed once setup completed: the policy's cap on setup failures counts only those in a row,
/// and stability / backoff resets are judged on streaming uptime rather than time spent in
/// `prepare`, connecting, or waiting for setup. For a provider that confirms no setup, a
/// connection it ended at once without a word is counted as a failed setup
/// (`policy::unconfirmed_end`).
pub(super) struct Ended {
    pub end: RunEnd,
    pub established: bool,
    pub streamed: Duration,
}

pub(super) async fn connect_and_run<P: RealtimeProtocol, E: Events>(
    mut io: SocketIo<'_, E>,
    proto: &mut P,
    acc: &mut TurnAccumulator,
) -> Ended {
    let mut conn = match open(&mut io, proto, acc).await {
        Ok(conn) => conn,
        Err(end) => {
            return Ended {
                end,
                established: false,
                streamed: Duration::ZERO,
            };
        }
    };
    let opened = Instant::now();
    let end = stream(io, proto, acc, &mut conn).await;
    let streamed = opened.elapsed();
    if proto.wait_for_setup_complete() {
        return Ended {
            end,
            established: true,
            streamed,
        };
    }
    let end = unconfirmed_end(end, streamed, conn.heard, P::NAME);
    Ended {
        established: !matches!(end, RunEnd::SetupFailed { .. }),
        end,
        streamed,
    }
}

/// Everything after setup: report Running, then pump.
async fn stream<P: RealtimeProtocol, E: Events>(
    io: SocketIo<'_, E>,
    proto: &mut P,
    acc: &mut TurnAccumulator,
    conn: &mut Connection,
) -> RunEnd {
    // Paused while this connection was being set up. Nothing has been streamed on it, so there
    // is nothing to flush, and reporting Running first would only make the status flicker.
    if *io.pause.borrow_and_update() {
        io.backlog.forget();
        conn.close().await;
        return RunEnd::Paused;
    }

    let origin = proto.origin();
    tracing::info!(?origin, "{} setup complete; streaming audio", P::NAME);
    io.events.status(StatusUpdate::lane(
        origin,
        acc.lane,
        SessionState::Running,
        None,
    ));

    let dropped = std::mem::take(&mut io.backlog.dropped);
    if dropped > 0 {
        tracing::warn!(
            ?origin,
            dropped,
            "the connection took longer than its backlog holds; dropped the oldest audio"
        );
    }
    // A recovery starts from live audio, which a full producer queue is not: it holds the first half
    // second of what was said while this connection opened, and the rest is lost.
    if !io.catch_up && io.backlog.audio_rx.capacity() == 0 {
        io.backlog.forget();
    }

    pump(io, proto, acc, conn).await
}

/// The provider's own step before connecting (`RealtimeProtocol::prepare`), then the handshake
/// and, where the provider asks for it, the wait for its setup acknowledgement. Pause and
/// Stop are honoured throughout; a slow handshake must not hold either for up to 30 seconds.
async fn open<P: RealtimeProtocol, E: Events>(
    io: &mut SocketIo<'_, E>,
    proto: &mut P,
    acc: &mut TurnAccumulator,
) -> Result<Connection, RunEnd> {
    let (origin, lane) = (proto.origin(), acc.lane);
    let preparing = timeout(CONNECT_TIMEOUT, proto.prepare());
    io.wait_for(preparing, origin, lane).await?.map_err(|_| {
        RunEnd::Failed(anyhow::anyhow!(
            "{} did not prepare the connection within {} seconds",
            P::NAME,
            CONNECT_TIMEOUT.as_secs()
        ))
    })??;
    // Both are built from the source's settings alone, so one that cannot be built now never
    // can: through the ordinary error path, a key with a space in it reconnected every 16
    // seconds for the rest of the event. Built before connecting, so failing costs no socket.
    let request = proto.connect_request().map_err(RunEnd::Malformed)?;
    let setup = proto.setup_json().map_err(RunEnd::Malformed)?;
    // Nagle off: each 100 ms audio frame ends in a part-filled segment, which Nagle would hold
    // until the provider acknowledged the previous one — a round trip of added latency, or a
    // delayed-ACK timer, on every chunk of live speech.
    let connecting = timeout(
        CONNECT_TIMEOUT,
        connect_async_with_config(request, None, true),
    );
    // Abandoning the handshake drops the half-open socket; there is no session to close.
    let (ws, _response) = io
        .wait_for(connecting, origin, lane)
        .await?
        .context("WebSocket connect timed out")?
        .context("WebSocket connect failed")?;
    let (write, read) = ws.split();
    let mut conn = Connection {
        write,
        read,
        last_inbound: Instant::now(),
        heard: false,
    };
    if let Some(setup) = setup {
        conn.send(Message::Text(setup.into()), "failed to send setup")
            .await
            .map_err(|end| match end {
                RunEnd::Failed(error) => RunEnd::SetupFailed {
                    reason: format!("{error:#}"),
                    close_code: None,
                },
                end => end,
            })?;
    }

    tracing::info!(?origin, "connected to {}; waiting for setup", P::NAME);
    if !proto.wait_for_setup_complete() {
        return Ok(conn);
    }

    let deadline = Instant::now() + SETUP_TIMEOUT;
    loop {
        let answer = timeout_at(deadline, conn.read.next());
        let message = match io.wait_for(answer, origin, lane).await {
            Ok(Ok(message)) => message,
            // A slow setup is a provider having a bad moment as often as one refusing it, and
            // Gemini Transcribe goes through setup every ten minutes: retried, within a cap.
            Ok(Err(_)) => {
                conn.close().await;
                return Err(RunEnd::SetupFailed {
                    reason: format!(
                        "{} did not confirm session setup within {} seconds",
                        P::NAME,
                        SETUP_TIMEOUT.as_secs()
                    ),
                    close_code: None,
                });
            }
            Err(end) => {
                conn.close().await;
                return Err(end);
            }
        };

        // A socket dropped without a closing handshake is a read error, not the stream's end.
        let message = match message {
            Some(Ok(message)) => message,
            Some(Err(error)) => {
                return Err(RunEnd::SetupFailed {
                    reason: format!("WebSocket read error during setup: {error}"),
                    close_code: None,
                });
            }
            None => {
                return Err(RunEnd::SetupFailed {
                    reason: format!(
                        "{} closed the connection before accepting session setup",
                        P::NAME
                    ),
                    close_code: None,
                });
            }
        };
        conn.last_inbound = Instant::now();
        match &message {
            Message::Close(frame) => return Err(setup_closed::<P>(frame.as_ref())),
            Message::Ping(_) | Message::Pong(_) => continue,
            _ => {}
        }

        let outcome = handle_socket_message(io.events, proto, message, acc);
        match outcome.control {
            MessageControl::Continue if outcome.signal == Signal::SetupComplete => return Ok(conn),
            MessageControl::Continue => {}
            MessageControl::Fatal(message) => return Err(RunEnd::Fatal(message)),
            // The provider's own transient error.
            MessageControl::Reconnect(reason) => {
                conn.close().await;
                return Err(RunEnd::SetupFailed {
                    reason,
                    close_code: None,
                });
            }
            // Its session ending before it began.
            MessageControl::Handover { .. } | MessageControl::Closed => {
                conn.close().await;
                return Err(RunEnd::SetupFailed {
                    reason: format!(
                        "{} closed the connection before accepting session setup",
                        P::NAME
                    ),
                    close_code: None,
                });
            }
        }
    }
}

/// " (close code 1011: Internal error.)", or nothing for a Close that carried neither.
fn close_detail(close: &Close) -> String {
    let described = close.describe();
    if described.is_empty() {
        described
    } else {
        format!(" ({described})")
    }
}

/// A Close frame in answer to setup, read by `Close::verdict`: 1007, 1008 or a reason about
/// the key or the quota end the source; anything else, a bare Normal Closure included, is
/// retried like any setup failure, within the cap.
pub(super) fn setup_closed<P: RealtimeProtocol>(frame: Option<&CloseFrame>) -> RunEnd {
    let close = Close::of(frame);
    let detail = close_detail(&close);
    match close.verdict() {
        Verdict::Fatal => RunEnd::Fatal(format!("{} rejected session setup{detail}", P::NAME)),
        Verdict::Retry | Verdict::Handover => RunEnd::SetupFailed {
            reason: format!("{} closed the connection during setup{detail}", P::NAME),
            close_code: close.code,
        },
    }
}

/// A Close frame once streaming, read the same way as during setup. A refusal ends the source
/// with the provider's reason; any other close reconnects with backoff, and the code and reason
/// it carried are the Reconnecting detail, so a provider that keeps closing says why.
pub(super) fn stream_closed<P: RealtimeProtocol>(frame: Option<&CloseFrame>) -> RunEnd {
    let close = Close::of(frame);
    let detail = close_detail(&close);
    match close.verdict() {
        Verdict::Fatal => RunEnd::Fatal(format!("{} closed the session{detail}", P::NAME)),
        Verdict::Retry | Verdict::Handover => connection_closed::<P>(&detail),
    }
}

fn connection_closed<P: RealtimeProtocol>(detail: &str) -> RunEnd {
    RunEnd::Failed(anyhow::anyhow!("{} closed the connection{detail}", P::NAME))
}

async fn pump<P: RealtimeProtocol, E: Events>(
    io: SocketIo<'_, E>,
    proto: &mut P,
    acc: &mut TurnAccumulator,
    conn: &mut Connection,
) -> RunEnd {
    let SocketIo {
        events,
        cancel,
        pause,
        backlog,
        handover: _,
        catch_up: _,
    } = io;
    let origin = proto.origin();
    // When the open turn is finalized on a timer; `finalize` sleeps until its deadline.
    let mut timer = TurnTimer::new(proto.finalize_after(), Instant::now());
    let finalize = sleep_until(timer.deadline());
    tokio::pin!(finalize);
    let mut ping = tokio::time::interval_at(Instant::now() + PING_INTERVAL, PING_INTERVAL);
    ping.set_missed_tick_behavior(MissedTickBehavior::Delay);
    // Re-armed lazily from `last_inbound` when it fires, rather than reset on every frame.
    let silence = sleep_until(conn.last_inbound + INBOUND_TIMEOUT);
    tokio::pin!(silence);
    // When this connection last changed a caption. Starts at the connection, not at "never":
    // audio sent in its first seconds may still be on its way back.
    let mut last_caption = Instant::now();
    // What goes out while no audio arrives; `quiet` sleeps until something may be due.
    let keepalive = proto.keepalive();
    let mut sends = SendTimer::new(
        proto.audio_idle_after(),
        proto.silence_after_audio(),
        keepalive.as_ref().map(|keepalive| keepalive.after),
        Instant::now(),
    );
    let quiet = sleep_until(sends.deadline(Instant::now()));
    tokio::pin!(quiet);
    // All audio goes through the backlog, the oldest first: what a handover's gap or a stalled
    // network left there, then what is said now. A provider's pace keeps two chunks apart.
    let pace = proto.backlog_pace();
    let mut next_send = Instant::now();

    loop {
        if backlog.overflows() {
            return RunEnd::Failed(anyhow::anyhow!(
                "the network is too slow for the audio, which is {BACKLOG_SECONDS} seconds behind"
            ));
        }
        tokio::select! {
            _ = cancel.cancelled() => {
                graceful_close(events, proto, conn, acc, last_caption, backlog, None).await;
                return RunEnd::Stopped;
            }

            // Closed rather than left idle: an open socket can still bill, some providers
            // drop one that goes quiet, and Gemini's session cap keeps counting.
            Ok(()) = pause.changed() => {
                if *pause.borrow_and_update() {
                    let closing_for = Some(ClosingFor::Pause(&*pause));
                    graceful_close(events, proto, conn, acc, last_caption, backlog, closing_for)
                        .await;
                    return RunEnd::Paused;
                }
            }

            maybe_chunk = backlog.audio_rx.recv(), if !backlog.is_full() => {
                let Some(chunk) = maybe_chunk else {
                    graceful_close(events, proto, conn, acc, last_caption, backlog, None).await;
                    return RunEnd::Stopped;
                };
                backlog.chunks.push_back(chunk);
            }

            () = sleep_until(next_send), if !backlog.chunks.is_empty() => {
                if let Some(chunk) = backlog.chunks.pop_front() {
                    let sending = conn.send_chunk(proto, &chunk.pcm_le);
                    if let Err(end) = backlog.hold_while(sending).await {
                        return end;
                    }
                    let now = Instant::now();
                    sends.live(now);
                    quiet.as_mut().reset(sends.deadline(now));
                    if let Some(pace) = pace {
                        next_send = now + pace;
                    }
                }
            }

            maybe_message = conn.read.next() => {
                let message = match maybe_message {
                    None => return connection_closed::<P>(""),
                    Some(Err(error)) => {
                        return anyhow::Error::from(error).context("WebSocket read error").into();
                    }
                    Some(Ok(message)) => message,
                };
                conn.last_inbound = Instant::now();
                // Keep-alive traffic proves the path and nothing else; tungstenite answers
                // the provider's pings itself.
                match &message {
                    Message::Ping(_) | Message::Pong(_) => continue,
                    Message::Close(frame) => return stream_closed::<P>(frame.as_ref()),
                    _ => conn.heard = true,
                }
                let outcome = handle_socket_message(events, proto, message, acc);
                let now = Instant::now();
                if outcome.caption != CaptionUpdate::None {
                    last_caption = now;
                }
                if outcome.caption == CaptionUpdate::Final {
                    timer.reset(now);
                    finalize.as_mut().reset(timer.deadline());
                }
                match outcome.signal {
                    Signal::TranscriptActivity => {
                        timer.activity(now);
                        finalize.as_mut().reset(timer.deadline());
                    }
                    Signal::EndOfTurn(grace) => {
                        timer.end_of_turn(now, grace);
                        finalize.as_mut().reset(timer.deadline());
                    }
                    Signal::None | Signal::SetupComplete => {}
                }
                match outcome.control {
                    MessageControl::Continue => {}
                    MessageControl::Reconnect(reason) => {
                        return RunEnd::Failed(anyhow::anyhow!("{} — {reason}", P::NAME));
                    }
                    // The last one to three seconds of audio sent are still being worked on,
                    // and dropping the socket now lost them as text once per handover. Drain
                    // it first, within the time the provider says it has left, holding the
                    // speech that goes on meanwhile for the next socket.
                    MessageControl::Handover { time_left } => {
                        let limit = time_left
                            .map_or(CLOSE_DRAIN_TIMEOUT, |left| left.min(CLOSE_DRAIN_TIMEOUT));
                        let closing_for = ClosingFor::Handover(cancel);
                        let queue = Queue { backlog, closing_for };
                        tracing::info!(?origin, ?limit, "{} draining before the handover", P::NAME);
                        drain(events, proto, conn, acc, last_caption, limit, Some(queue))
                            .await;
                        // A Stop during the drain ended it: the source is over, not moving.
                        if cancel.is_cancelled() {
                            return RunEnd::Stopped;
                        }
                        return RunEnd::Handover;
                    }
                    // A provider ending its session mid-stream (OpenAI's `session.closed`,
                    // Mistral's `transcription.done`) is not the operator's Stop, so it moves
                    // the source to a new session like `goAway` does, with nothing left to
                    // drain. The policy turns one straight after connecting into an ordinary
                    // backoff.
                    MessageControl::Closed => return RunEnd::Handover,
                    MessageControl::Fatal(message) => return RunEnd::Fatal(message),
                }
            }

            _ = ping.tick() => {
                let sending = conn.send(Message::Ping(Bytes::new()), "failed to send ping");
                if let Err(end) = backlog.hold_while(sending).await {
                    return end;
                }
            }

            () = &mut silence => {
                let deadline = conn.last_inbound + INBOUND_TIMEOUT;
                if deadline > Instant::now() {
                    silence.as_mut().reset(deadline);
                } else {
                    return RunEnd::Failed(anyhow::anyhow!(
                        "{} sent nothing, not even a pong, for {} seconds",
                        P::NAME,
                        INBOUND_TIMEOUT.as_secs()
                    ));
                }
            }

            // Not while speech waits: a send held up for longer than the deadline is a slow
            // network, not a speaker who stopped.
            () = &mut quiet, if backlog.is_empty() => {
                match (sends.due(Instant::now()), &keepalive) {
                    (Due::AudioIdle, _) => {
                        let frames = match proto.on_audio_idle() {
                            Ok(frames) => frames,
                            Err(error) => return error.into(),
                        };
                        for frame in frames {
                            let frame = Message::Text(frame.into());
                            let sending = conn.send(frame, "failed to send idle frame");
                            if let Err(end) = backlog.hold_while(sending).await {
                                return end;
                            }
                            sends.filler(Instant::now());
                        }
                    }
                    (Due::Silence, Some(keepalive)) => {
                        let sending = conn.send_chunk(proto, &keepalive.silence.pcm_le);
                        if let Err(end) = backlog.hold_while(sending).await {
                            return end;
                        }
                        sends.filler(Instant::now());
                    }
                    _ => {}
                }
                quiet.as_mut().reset(sends.deadline(Instant::now()));
            }

            () = &mut finalize => {
                if timer.fire(Instant::now(), || proto.keeps_turn_open(acc)) {
                    close_turn(events, proto, acc);
                }
                finalize.as_mut().reset(timer.deadline());
            }
        }
    }
}

fn handle_socket_message<P: RealtimeProtocol, E: Events>(
    events: &E,
    proto: &mut P,
    message: Message,
    acc: &mut TurnAccumulator,
) -> MessageOutcome {
    let mut outcome = match message {
        Message::Text(text) => proto.handle_message(&text, acc),
        // Parsed in place: Gemini sends its JSON as binary frames, and Live Translate's carry
        // the (discarded) output audio, so copying each frame first was the larger cost.
        Message::Binary(bytes) => std::str::from_utf8(&bytes)
            .map(|text| proto.handle_message(text, acc))
            .unwrap_or_default(),
        // Only during a drain, which it ends: setup and streaming read a Close themselves.
        Message::Close(_) => MessageOutcome::control(MessageControl::Closed),
        _ => MessageOutcome::default(),
    };
    if let Some(usage) = outcome.usage
        && usage.cost_usd.is_finite()
        && usage.cost_usd > 0.0
    {
        tracing::debug!(
            origin = ?proto.origin(),
            lane = acc.lane,
            cost_usd = usage.cost_usd,
            input_tokens = ?usage.input_tokens,
            output_tokens = ?usage.output_tokens,
            audio_seconds = ?usage.audio_seconds,
            "{} reported usage",
            P::NAME
        );
        events.usage(crate::types::UsageUpdate {
            origin: proto.origin(),
            lane: acc.lane,
            cost_usd: usage.cost_usd,
            input_tokens: usage.input_tokens,
            output_tokens: usage.output_tokens,
            audio_seconds: usage.audio_seconds,
        });
    }
    apply_caption::<P>(&mut outcome, acc, |acc, final_| {
        emit_caption(events, proto.origin(), acc, final_);
    });
    outcome
}

/// Where a drain puts the audio that arrives while it runs: the next socket's.
struct Queue<'a> {
    backlog: &'a mut Backlog,
    closing_for: ClosingFor<'a>,
}

/// Why a socket that another will follow is draining.
#[derive(Clone, Copy)]
enum ClosingFor<'a> {
    /// The speaker goes on. The source's Stop ends the drain at once.
    Handover(&'a CancellationToken),
    /// The operator paused, and may resume before the drain is over: what is said from then on is
    /// for the next socket. What was still queued as they paused is not.
    Pause(&'a PauseRx),
}

impl Queue<'_> {
    fn take(&mut self, chunk: AudioChunk, events: &impl Events, origin: Origin, lane: u8) {
        match self.closing_for {
            ClosingFor::Handover(_) => {
                if self.backlog.push(chunk) {
                    report_lost_audio(events, origin, lane);
                }
            }
            ClosingFor::Pause(paused) => {
                if !*paused.borrow() {
                    self.backlog.push(chunk);
                }
            }
        }
    }
}

/// The next chunk that arrives while a socket drains; never, for a Stop.
async fn next_queued(queue: &mut Option<Queue<'_>>) -> Option<AudioChunk> {
    match queue {
        Some(queue) => queue.backlog.audio_rx.recv().await,
        None => std::future::pending().await,
    }
}

/// Wait for a `step` of a close, with the audio that arrives meanwhile put where `queue` says.
async fn queueing<T>(
    queue: &mut Option<Queue<'_>>,
    events: &impl Events,
    origin: Origin,
    lane: u8,
    step: impl Future<Output = T>,
) -> T {
    tokio::pin!(step);
    loop {
        tokio::select! {
            biased;
            done = &mut step => return done,
            Some(chunk) = next_queued(queue) => {
                if let Some(queue) = queue {
                    queue.take(chunk, events, origin, lane);
                }
            }
        }
    }
}

/// When a Stop arrives during a handover's drain; never, for the drain of a Pause or Stop,
/// which is that Stop's own flush.
async fn stopped(cancel: Option<&CancellationToken>) {
    match cancel {
        Some(cancel) => cancel.cancelled().await,
        None => std::future::pending().await,
    }
}

/// Close on a Pause or Stop, within `CLOSE_DRAIN_TIMEOUT`. What the backlog still holds is sent
/// first, at the provider's pace, for up to half of that: the rest of the time is the provider's
/// to caption it. For a Pause, the backlog is then the next socket's; see `ClosingFor::Pause`.
async fn graceful_close<P: RealtimeProtocol, E: Events>(
    events: &E,
    proto: &mut P,
    conn: &mut Connection,
    acc: &mut TurnAccumulator,
    mut last_caption: Instant,
    backlog: &mut Backlog,
    closing_for: Option<ClosingFor<'_>>,
) {
    let closing = Instant::now();
    let (origin, lane) = (proto.origin(), acc.lane);
    let pace = proto.backlog_pace();
    let mut held = std::mem::take(&mut backlog.chunks);
    let mut queue = closing_for.map(|closing_for| Queue {
        backlog,
        closing_for,
    });
    while closing.elapsed() < CLOSE_DRAIN_TIMEOUT / 2
        && let Some(chunk) = held.pop_front()
    {
        let sending = async {
            if let Some(pace) = pace {
                sleep(pace).await;
            }
            conn.send_chunk(proto, &chunk.pcm_le).await
        };
        if queueing(&mut queue, events, origin, lane, sending)
            .await
            .is_err()
        {
            return;
        }
        // Its caption is still to come, however quiet the connection has been.
        last_caption = Instant::now();
    }
    if !held.is_empty() {
        tracing::warn!(
            provider = P::NAME,
            dropped = held.len(),
            "closed before all the audio held for it was sent"
        );
    }
    let limit = CLOSE_DRAIN_TIMEOUT.saturating_sub(closing.elapsed());
    drain(events, proto, conn, acc, last_caption, limit, queue).await;
}

/// Flush what the provider still holds, then close. Ends on the provider's own signal that it
/// has finished (`drain_complete`, or `Closed`), on its close or error, once its caption text
/// has stopped (`drain_quiet_after`, for one that may send no signal), or after `limit` — or does not wait at all when the turn is empty, the provider holds nothing still to come
/// (`expects_more_on_close`), and nothing has been captioned for `QUIET_BEFORE_CLOSE`. A
/// provider that reports its usage only at the end is then still waited for, for
/// `USAGE_DRAIN_TIMEOUT`.
/// Whatever happens here is reported as the Pause, Stop or handover that started it: a provider
/// that rejects a closing frame must not turn a clean stop into an
/// error, and the accumulated turn is finalized by the runner either way. A handover and a Pause
/// pass a `queue`, so the speech that goes on or resumes meanwhile waits for the next socket
/// rather than being sent to one that has stopped listening; a Stop ends a handover's drain at once.
async fn drain<P: RealtimeProtocol, E: Events>(
    events: &E,
    proto: &mut P,
    conn: &mut Connection,
    acc: &mut TurnAccumulator,
    last_caption: Instant,
    limit: Duration,
    mut queue: Option<Queue<'_>>,
) {
    // DeepL can hold the tentative start of a sentence that is not on screen yet, and OpenAI
    // subtitles can hold a just-committed turn or buffered speech: the accumulator may be empty,
    // and the drain lets the provider conclude those words (were it cut short, DeepL's runner
    // close would show tentative words as they stand via `before_finalize`).
    let expects_more = proto.expects_more_on_close(acc);
    let quiet = acc.is_empty() && !expects_more && last_caption.elapsed() >= QUIET_BEFORE_CLOSE;
    let frames = match proto.closing_json() {
        Ok(frames) => frames,
        Err(error) => {
            tracing::warn!(provider = P::NAME, "failed to build closing frame: {error}");
            Vec::new()
        }
    };

    if frames.is_empty() && !expects_more {
        conn.close().await;
        return;
    }
    let (origin, lane) = (proto.origin(), acc.lane);
    for frame in frames {
        let sending = conn.send(Message::Text(frame.into()), "failed to send closing frame");
        if queueing(&mut queue, events, origin, lane, sending)
            .await
            .is_err()
        {
            return;
        }
    }
    // Still sent, best effort, so the provider ends its session cleanly; just not waited on.
    // Also stop immediately if the protocol already considers the drain complete (e.g. an
    // unfinished sentence with nothing buffered or in flight on the server).
    let usage_only = quiet && proto.wait_for_usage_on_close();
    if (quiet && !usage_only) || proto.drain_complete(&MessageOutcome::default()) {
        conn.close().await;
        return;
    }

    let deadline = sleep(if usage_only {
        limit.min(USAGE_DRAIN_TIMEOUT)
    } else {
        limit
    });
    tokio::pin!(deadline);
    let quiet_after = proto.drain_quiet_after();
    let flushed = sleep(super::turn_timer::IDLE);
    tokio::pin!(flushed);
    let cancel = queue.as_ref().and_then(|queue| match queue.closing_for {
        ClosingFor::Handover(cancel) => Some(cancel),
        ClosingFor::Pause(_) => None,
    });
    loop {
        tokio::select! {
            _ = &mut deadline => break,
            () = &mut flushed, if quiet_after.is_some() => break,
            () = stopped(cancel) => break,
            Some(chunk) = next_queued(&mut queue) => {
                if let Some(queue) = &mut queue {
                    queue.take(chunk, events, origin, lane);
                }
            }
            message = conn.read.next() => {
                let Some(Ok(message)) = message else { break; };
                match message {
                    Message::Ping(_) | Message::Pong(_) => continue,
                    Message::Text(_) | Message::Binary(_) => conn.heard = true,
                    _ => {}
                }
                let outcome = handle_socket_message(events, proto, message, acc);
                if proto.drain_complete(&outcome) {
                    break;
                }
                if let Some(after) = quiet_after
                    && outcome.caption != CaptionUpdate::None
                {
                    let captioned = outcome.caption == CaptionUpdate::Final
                        || outcome.signal == Signal::TranscriptActivity;
                    let wait = if captioned { after } else { super::turn_timer::IDLE };
                    flushed.as_mut().reset(Instant::now() + wait);
                }
                match outcome.control {
                    // A `goAway` now changes nothing: the socket is closing anyway.
                    MessageControl::Continue | MessageControl::Handover { .. } => {}
                    MessageControl::Closed | MessageControl::Reconnect(_) => break,
                    MessageControl::Fatal(message) => {
                        tracing::info!(
                            provider = P::NAME,
                            %message,
                            "provider error while closing; ending the drain"
                        );
                        break;
                    }
                }
            }
        }
    }
    conn.close().await;
}

#[cfg(test)]
mod tests {
    use tokio::sync::{mpsc, watch};
    use tokio_tungstenite::accept_async;

    use super::super::test_support::{Event, recorder, status, unread};
    use super::*;
    use crate::timing::SessionClock;

    /// A provider like DeepL: no setup acknowledgement, so `open` returns as the socket opens
    /// and `stream` is where a Pause is first looked at.
    struct NoAck;

    impl RealtimeProtocol for NoAck {
        const NAME: &'static str = "NoAck";
        const AUDIO_FRAME: (&'static str, &'static str) = ("", "");

        fn origin(&self) -> Origin {
            Origin::Microphone
        }

        fn connect_request(
            &self,
        ) -> anyhow::Result<tokio_tungstenite::tungstenite::handshake::client::Request> {
            anyhow::bail!("these tests open their own sockets")
        }

        fn setup_json(&self) -> anyhow::Result<Option<String>> {
            Ok(None)
        }

        fn audio_idle_after(&self) -> Option<Duration> {
            None
        }

        fn handle_message(&mut self, _text: &str, _acc: &mut TurnAccumulator) -> MessageOutcome {
            MessageOutcome::default()
        }
    }

    /// An open connection, and the server's end of it.
    async fn connected() -> (Connection, WebSocketStream<TcpStream>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let (client, server) = tokio::join!(connect_async_with_config(url, None, true), async {
            let (stream, _) = listener.accept().await.unwrap();
            accept_async(stream).await.unwrap()
        });
        let (write, read) = client.unwrap().0.split();
        let conn = Connection {
            write,
            read,
            last_inbound: Instant::now(),
            heard: false,
        };
        (conn, server)
    }

    /// `stream` on `conn` with `backlog` to replay, paused or not; how it ended and what it
    /// reported.
    async fn stream_with(
        conn: &mut Connection,
        backlog: &mut Backlog,
        paused: bool,
    ) -> (RunEnd, Vec<Event>) {
        let (events, mut reports) = recorder();
        let cancel = CancellationToken::new();
        let (_pause_tx, mut pause) = watch::channel(paused);
        let io = SocketIo {
            events: &events,
            cancel: &cancel,
            pause: &mut pause,
            backlog,
            handover: false,
            catch_up: true,
        };
        let mut acc = TurnAccumulator::new(
            SessionClock::start(),
            0,
            crate::realtime::TurnCounter::default(),
        );
        let end = stream(io, &mut NoAck, &mut acc, conn).await;
        let reports = unread(&mut reports);
        (
            end,
            reports.into_iter().map(|report| report.event).collect(),
        )
    }

    /// A Pause that lands once the socket is open but before streaming starts: for a provider
    /// without a setup acknowledgement there is no setup wait to catch it, so `stream` closes
    /// the socket, reports nothing, and sends none of the handover's backlog.
    #[tokio::test]
    async fn a_pause_as_the_socket_opens_closes_it_before_running() {
        let (mut conn, mut server) = connected().await;
        let (_audio, mut backlog) = holding(1);
        let (end, reported) = stream_with(&mut conn, &mut backlog, true).await;
        assert!(matches!(end, RunEnd::Paused), "{end:?}");
        assert!(reported.is_empty(), "{reported:?}");
        assert!(matches!(server.next().await, Some(Ok(Message::Close(_)))));
    }

    /// A write the socket refuses during a handover's replay ends the connection there, with
    /// nothing pumped.
    #[tokio::test]
    async fn a_failure_in_the_backlog_replay_ends_the_connection() {
        let (mut conn, _server) = connected().await;
        conn.write.close().await.unwrap();
        let (_audio, mut backlog) = holding(2);
        let (end, reported) = stream_with(&mut conn, &mut backlog, false).await;
        let RunEnd::Failed(error) = end else {
            panic!("expected a failure, got {end:?}");
        };
        assert_eq!(error.to_string(), "failed to send audio chunk");
        assert_eq!(reported, [status(SessionState::Running)]);
    }

    /// With seven seconds behind it and the producer dropping what is said now, a connection has
    /// lost speech and will lose more: it ends, so that the source says so and the next one starts
    /// from live audio.
    #[tokio::test]
    async fn a_connection_slower_than_the_speech_ends() {
        let (mut conn, _server) = connected().await;
        let (audio, mut backlog) = holding(70);
        while audio.try_send(chunk(0)).is_ok() {}
        let (end, _) = stream_with(&mut conn, &mut backlog, false).await;
        let RunEnd::Failed(error) = end else {
            panic!("expected a failure, got {end:?}");
        };
        assert_eq!(
            error.to_string(),
            "the network is too slow for the audio, which is 7 seconds behind"
        );
    }

    fn chunk(tag: u8) -> AudioChunk {
        AudioChunk { pcm_le: vec![tag] }
    }

    /// A backlog that holds chunks 1 to `last`, and its producer's end.
    fn holding(last: u8) -> (mpsc::Sender<AudioChunk>, Backlog) {
        let (audio, audio_rx) = mpsc::channel(5);
        let mut backlog = Backlog::new(audio_rx);
        for tag in 1..=last {
            backlog.push(chunk(tag));
        }
        (audio, backlog)
    }

    #[test]
    fn the_backlog_keeps_the_newest_seven_seconds() {
        let (audio, mut backlog) = holding(75);
        assert_eq!(backlog.dropped, 5);
        let kept: Vec<u8> = backlog.chunks.iter().map(|c| c.pcm_le[0]).collect();
        assert_eq!(kept, (6..=75).collect::<Vec<u8>>());

        audio.try_send(chunk(76)).unwrap();
        assert_eq!(backlog.forget(), 71);
        assert!(backlog.chunks.is_empty());
        assert_eq!(backlog.dropped, 0);
    }

    /// A protocol with `audio_idle_after` + `on_audio_idle`: fires once after live audio stops,
    /// does not loop during silence, and re-arms once new live audio arrives.
    struct IdleFlush {
        after: Duration,
        flushes: usize,
        pace: Option<Duration>,
    }

    impl RealtimeProtocol for IdleFlush {
        const NAME: &'static str = "IdleFlush";
        const AUDIO_FRAME: (&'static str, &'static str) = ("", "");

        fn origin(&self) -> Origin {
            Origin::System
        }

        fn connect_request(
            &self,
        ) -> anyhow::Result<tokio_tungstenite::tungstenite::handshake::client::Request> {
            anyhow::bail!("tests open their own sockets")
        }

        fn setup_json(&self) -> anyhow::Result<Option<String>> {
            Ok(None)
        }

        fn audio_idle_after(&self) -> Option<Duration> {
            Some(self.after)
        }

        fn on_audio_idle(&mut self) -> anyhow::Result<Vec<String>> {
            self.flushes += 1;
            Ok(vec![format!("flush-{}", self.flushes)])
        }

        fn backlog_pace(&self) -> Option<Duration> {
            self.pace
        }

        fn handle_message(&mut self, _text: &str, _acc: &mut TurnAccumulator) -> MessageOutcome {
            MessageOutcome::default()
        }
    }

    #[tokio::test]
    async fn audio_idle_fires_once_after_audio_stops_and_rearms_on_next_chunk() {
        let (mut conn, mut server) = connected().await;
        let (events, _reports) = recorder();
        let (audio_tx, mut backlog) = holding(0);
        let cancel = CancellationToken::new();
        let (_pause_tx, mut pause) = watch::channel(false);
        let mut proto = IdleFlush {
            after: Duration::from_millis(60),
            flushes: 0,
            pace: None,
        };
        let mut acc = TurnAccumulator::new(
            SessionClock::start(),
            0,
            crate::realtime::TurnCounter::default(),
        );
        let cancel_driver = cancel.clone();
        let runner = tokio::spawn(async move {
            let io = SocketIo {
                events: &events,
                cancel: &cancel_driver,
                pause: &mut pause,
                backlog: &mut backlog,
                handover: false,
                catch_up: false,
            };
            let end = stream(io, &mut proto, &mut acc, &mut conn).await;
            (end, proto.flushes)
        });

        // One chunk, then silence: flush fires once and does not repeat.
        audio_tx.send(chunk(1)).await.unwrap();
        assert_eq!(server.next().await.unwrap().unwrap(), Message::text("AQ=="));
        assert_eq!(
            timeout(Duration::from_secs(1), server.next())
                .await
                .unwrap()
                .unwrap()
                .unwrap(),
            Message::text("flush-1")
        );
        assert!(
            timeout(Duration::from_millis(140), server.next())
                .await
                .is_err(),
            "idle flush must not loop while silence continues"
        );

        // Next speech chunk re-arms the one-shot flush.
        audio_tx.send(chunk(2)).await.unwrap();
        assert_eq!(server.next().await.unwrap().unwrap(), Message::text("Ag=="));
        assert_eq!(
            timeout(Duration::from_secs(1), server.next())
                .await
                .unwrap()
                .unwrap()
                .unwrap(),
            Message::text("flush-2")
        );

        cancel.cancel();
        let (end, flushes) = runner.await.unwrap();
        assert!(matches!(end, RunEnd::Stopped), "{end:?}");
        assert_eq!(flushes, 2);
    }

    /// Speech that waits longer than the idle delay, as it does while the network holds up a ping,
    /// has not stopped: the provider is told so only once all of it is out. The pace stands in for
    /// the network here, and the last chunk still waits with the producer.
    #[tokio::test]
    async fn audio_that_waits_is_sent_before_the_provider_is_told_that_it_stopped() {
        let (mut conn, mut server) = connected().await;
        let (events, _reports) = recorder();
        let (audio, mut backlog) = holding(3);
        audio.try_send(chunk(4)).unwrap();
        let cancel = CancellationToken::new();
        let (_pause_tx, mut pause) = watch::channel(false);
        let mut proto = IdleFlush {
            after: Duration::from_millis(20),
            flushes: 0,
            pace: Some(Duration::from_millis(60)),
        };
        let mut acc = TurnAccumulator::new(
            SessionClock::start(),
            0,
            crate::realtime::TurnCounter::default(),
        );
        let io = SocketIo {
            events: &events,
            cancel: &cancel,
            pause: &mut pause,
            backlog: &mut backlog,
            handover: false,
            catch_up: true,
        };
        let hearing = async {
            let mut heard = Vec::new();
            for _ in 0..5 {
                heard.push(server.next().await.unwrap().unwrap().into_text().unwrap());
            }
            cancel.cancel();
            heard
        };
        let (end, heard) = tokio::join!(stream(io, &mut proto, &mut acc, &mut conn), hearing);
        assert!(matches!(end, RunEnd::Stopped), "{end:?}");
        assert_eq!(heard, ["AQ==", "Ag==", "Aw==", "BA==", "flush-1"]);
    }

    /// A protocol with `backlog_pace` paces backlog chunks and preserves live chunks arriving
    /// during the replay in chronological order.
    struct Paced(Duration);

    impl RealtimeProtocol for Paced {
        const NAME: &'static str = "Paced";
        const AUDIO_FRAME: (&'static str, &'static str) = ("", "");

        fn origin(&self) -> Origin {
            Origin::System
        }

        fn connect_request(
            &self,
        ) -> anyhow::Result<tokio_tungstenite::tungstenite::handshake::client::Request> {
            anyhow::bail!("tests open their own sockets")
        }

        fn setup_json(&self) -> anyhow::Result<Option<String>> {
            Ok(None)
        }

        fn audio_idle_after(&self) -> Option<Duration> {
            None
        }

        fn backlog_pace(&self) -> Option<Duration> {
            Some(self.0)
        }

        fn handle_message(&mut self, _text: &str, _acc: &mut TurnAccumulator) -> MessageOutcome {
            MessageOutcome::default()
        }
    }

    #[tokio::test]
    async fn paced_backlog_spaces_chunks_and_keeps_live_audio_in_order() {
        let (mut conn, mut server) = connected().await;
        let (events, _reports) = recorder();
        let (audio_tx, mut backlog) = holding(3);
        let cancel = CancellationToken::new();
        let (_pause_tx, mut pause) = watch::channel(false);
        let mut proto = Paced(Duration::from_millis(45));
        let mut acc = TurnAccumulator::new(
            SessionClock::start(),
            0,
            crate::realtime::TurnCounter::default(),
        );
        let cancel_driver = cancel.clone();
        let runner = tokio::spawn(async move {
            let io = SocketIo {
                events: &events,
                cancel: &cancel_driver,
                pause: &mut pause,
                backlog: &mut backlog,
                handover: false,
                catch_up: true,
            };
            stream(io, &mut proto, &mut acc, &mut conn).await
        });

        // Push a live chunk while the 3-chunk backlog is still being replayed.
        let started = Instant::now();
        assert_eq!(server.next().await.unwrap().unwrap(), Message::text("AQ=="));
        audio_tx.send(chunk(4)).await.unwrap();
        let mut received = vec!["AQ==".to_string()];
        for _ in 0..3 {
            let Message::Text(text) = timeout(Duration::from_secs(1), server.next())
                .await
                .unwrap()
                .unwrap()
                .unwrap()
            else {
                panic!("expected text frame");
            };
            received.push(text.to_string());
        }
        let elapsed = started.elapsed();
        // 3 intervals of 45 ms between 4 chunks -> at least ~100 ms (allowing timer jitter).
        assert!(
            elapsed >= Duration::from_millis(90),
            "replay was not paced: {elapsed:?}"
        );
        assert_eq!(received, ["AQ==", "Ag==", "Aw==", "BA=="]);

        cancel.cancel();
        assert!(matches!(runner.await.unwrap(), RunEnd::Stopped));
    }
}
