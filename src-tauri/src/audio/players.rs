//! What plays on the PulseAudio or PipeWire server, and a recording of one application's part.
//!
//! Both servers can record a single stream on its way to the output, as volume mixers do for their
//! level meters. The client library that [`pulse`](super::pulse) uses can ask for that, but it has
//! no call that lists the streams, and it drops what the server says of a recording later: that it
//! has ended, or is of something else now. So the protocol, which the library exposes, is spoken
//! here, over a connection of its own.
//!
//! An application opens a stream when something starts to play, a browser one for each tab, and
//! closes it afterwards. So its streams are looked for again whenever the server says that one has
//! come or gone, and those that play at once are [mixed](super::mix).
//!
//! # Never anything else
//!
//! Once a stream has ended, PipeWire's session manager links its recording to the default input:
//! the microphone. A recording asked for a moment too late starts there. Two requests forbid it,
//! and both are made because each version heeds only one of them: "do not move" (WirePlumber 0.4)
//! and `node.dont-fallback` (0.5). A recording is also ended here if the server says that it is not
//! of an output, or that it has moved.

use std::collections::{HashMap, VecDeque};
use std::ffi::CString;
use std::io::{ErrorKind, Read};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use pulseaudio::protocol::{
    self, ChannelMap, ClientInfo, Command, CommandReply, CommandTag, CreateRecordStreamReply, Prop,
    Props, PulseError, RecordStreamParams, SampleFormat, SampleSpec, SinkInputInfo,
    SubscriptionEventType, SubscriptionMask, TagStructReader, stream,
};

use super::MONITOR_SUFFIX;
use super::mix::{Mixer, PATIENCE};
use super::pulse::{ANSWER_WITHIN, FRAGMENT_MS, reach_server, recording_name};

/// The rate everything is recorded at, whatever it plays at, so that it can be mixed.
pub(super) const RATE: u32 = 48_000;

/// How long the server's next message is waited for before the caller has its turn.
const TICK: Duration = Duration::from_millis(100);

/// How often the streams are looked for when the server has not said that they changed.
const LOOK_AGAIN: Duration = Duration::from_secs(1);

/// The descriptor's channel when it is not a recording's.
const NO_CHANNEL: u32 = u32::MAX;

/// A stream that an application plays, and what is known of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Player {
    stream: u32,
    /// The number of its process, as that process knows it.
    pub(super) pid: u32,
    /// The file name of the program it runs, if the application says.
    pub(super) program: Option<String>,
    /// What the application calls itself.
    pub(super) name: Option<String>,
}

impl Player {
    /// `None` for a stream of no process, which is one the server makes itself.
    fn new(input: &SinkInputInfo, clients: &[ClientInfo]) -> Option<Self> {
        // A program that plays through PipeWire's own interface describes itself once, in its
        // client, and not in each stream. The rest of what a client says is not to be mixed with
        // what the stream does: PipeWire fills it in with the name of a program of its own.
        let mut client = clients.iter();
        let client = client.find(|client| Some(client.index) == input.client_index);
        let process = [Some(&input.props), client.map(|client| &client.props)]
            .into_iter()
            .flatten()
            .find(|props| props.get(Prop::ApplicationProcessId).is_some())?;
        Some(Self {
            stream: input.index,
            pid: text(process, Prop::ApplicationProcessId)?.parse().ok()?,
            program: text(process, Prop::ApplicationProcessBinary),
            name: [&input.props, process]
                .into_iter()
                .find_map(|props| text(props, Prop::ApplicationName)),
        })
    }
}

#[cfg(test)]
impl Player {
    pub(super) fn of(pid: u32, program: Option<&str>) -> Self {
        Self {
            stream: 0,
            pid,
            program: program.map(str::to_owned),
            name: None,
        }
    }
}

fn text(props: &Props, prop: Prop) -> Option<String> {
    let value = props.get(prop)?;
    let value = value.strip_suffix(b"\0").unwrap_or(value);
    Some(String::from_utf8_lossy(value).into_owned()).filter(|value| !value.is_empty())
}

/// Every stream that plays or is paused, or `None` when no sound server answers.
pub(super) fn playing() -> Result<Option<Vec<Player>>> {
    match Server::connect() {
        Ok(mut server) => server.players().map(Some),
        Err(error) => {
            tracing::info!("applications cannot be listed: {error:#}");
            Ok(None)
        }
    }
}

/// Records what one application plays, for as long as it is kept.
pub(super) struct Recorder {
    server: Server,
    /// The recordings asked for, by the number of the request, with the stream each is of.
    asked: HashMap<u32, u32>,
    /// The recordings under way, by their channel, with the stream each is of.
    recordings: HashMap<u32, u32>,
    mixer: Mixer,
    /// When something was last delivered.
    heard: Instant,
    look_at: Instant,
}

impl Recorder {
    pub(super) fn start() -> Result<Self> {
        Self::on(Server::connect()?)
    }

    fn on(mut server: Server) -> Result<Self> {
        server.send(&Command::Subscribe(SubscriptionMask::SINK_INPUT))?;
        Ok(Self {
            server,
            asked: HashMap::new(),
            recordings: HashMap::new(),
            mixer: Mixer::default(),
            heard: Instant::now(),
            look_at: Instant::now(),
        })
    }

    /// Whether the streams may have changed since [`record`](Self::record).
    pub(super) fn is_due(&self) -> bool {
        Instant::now() >= self.look_at
    }

    /// Record the streams that are `wanted` now, and no other.
    pub(super) fn record(&mut self, wanted: impl Fn(&Player) -> bool) -> Result<()> {
        self.look_at = Instant::now() + LOOK_AGAIN;
        let players = self.server.players()?;
        let wanted: Vec<_> = players.into_iter().filter(wanted).collect();

        let gone = |stream: &u32| wanted.iter().all(|player| player.stream != *stream);
        let ended: Vec<_> = self.recordings.extract_if(|_, of| gone(of)).collect();
        for (channel, stream) in ended {
            self.end(channel, stream)?;
        }
        for Player { stream, .. } in wanted {
            let mut known = self.asked.values().chain(self.recordings.values());
            if !known.any(|&known| known == stream) {
                let number = self.server.send(&record_stream(stream))?;
                self.asked.insert(number, stream);
            }
        }
        Ok(())
    }

    /// Wait a moment for what the server sends, and return what the application has played.
    pub(super) fn listen(&mut self) -> Result<Option<&[f32]>> {
        if let Some(message) = self.server.next()? {
            self.heed(message)?;
        }
        Ok(self.mixer.take(Instant::now()))
    }

    /// Whether the application has been playing nothing: it is paused, or has no stream.
    pub(super) fn hears_nothing(&self) -> bool {
        self.heard.elapsed() >= PATIENCE
    }

    fn heed(&mut self, message: Message) -> Result<()> {
        match message {
            Message::Sound(channel, samples) => {
                if let Some(&stream) = self.recordings.get(&channel) {
                    let (samples, _) = samples.as_chunks();
                    let samples = samples.iter().copied().map(f32::from_le_bytes);
                    self.heard = Instant::now();
                    self.mixer.push(stream, samples, self.heard);
                }
            }
            Message::Answer(number, answer) => {
                if let Some(stream) = self.asked.remove(&number) {
                    match answer {
                        Ok(answer) => self.started(stream, &answer)?,
                        // As a rule it has ended in the meantime.
                        Err(error) => tracing::debug!(stream, %error, "a stream was not recorded"),
                    }
                }
            }
            Message::Notice(notice) => match *notice {
                Command::RecordStreamKilled(channel) => {
                    if let Some(stream) = self.recordings.remove(&channel) {
                        self.mixer.end(stream);
                    }
                    self.look_at = Instant::now();
                }
                // What it is of now is not what was asked for.
                Command::RecordStreamMoved(moved) => {
                    // Its channel, whatever the library calls it.
                    let channel = moved.stream_index;
                    if let Some(stream) = self.recordings.remove(&channel) {
                        tracing::info!(stream, to = ?moved.device_name, "a recording was moved");
                        self.end(channel, stream)?;
                    }
                    self.look_at = Instant::now();
                }
                Command::SubscribeEvent(event)
                    if event.event_type != SubscriptionEventType::Changed =>
                {
                    self.look_at = Instant::now();
                }
                _ => {}
            },
        }
        Ok(())
    }

    /// The server records `stream`, if it is that.
    fn started(&mut self, stream: u32, answer: &[u8]) -> Result<()> {
        let recording: CreateRecordStreamReply = self.server.read(answer)?;
        let of = recording.sink_name.unwrap_or_default();
        if !of.to_bytes().ends_with(MONITOR_SUFFIX.as_bytes()) {
            tracing::warn!(stream, ?of, "refused a recording of something else");
            return self.end(recording.channel, stream);
        }
        tracing::debug!(stream, ?of, "recording a stream");
        self.recordings.insert(recording.channel, stream);
        self.mixer.add(stream);
        Ok(())
    }

    fn end(&mut self, channel: u32, stream: u32) -> Result<()> {
        self.mixer.end(stream);
        self.server.send(&Command::DeleteRecordStream(channel))?;
        Ok(())
    }
}

/// The request to record one stream and, when it ends, nothing else.
fn record_stream(stream: u32) -> Command {
    let mut props = Props::new();
    props.set_bytes(c"node.dont-fallback", c"true".to_bytes_with_nul());
    Command::CreateRecordStream(RecordStreamParams {
        sample_spec: SampleSpec {
            format: SampleFormat::Float32Le,
            channels: 1,
            sample_rate: RATE,
        },
        channel_map: ChannelMap::mono(),
        direct_on_input_index: Some(stream),
        // As for every recording: see `pulse.rs`.
        buffer_attr: stream::BufferAttr {
            max_length: u32::MAX,
            fragment_size: RATE * FRAGMENT_MS / 1000 * 4,
            ..Default::default()
        },
        flags: stream::StreamFlags {
            no_move: true,
            adjust_latency: true,
            ..Default::default()
        },
        props,
        ..Default::default()
    })
}

/// A connection to the sound server, closed when it is dropped.
struct Server {
    socket: UnixStream,
    version: u16,
    next_number: u32,
    /// The beginning of what has not been read as a message yet.
    received: Vec<u8>,
    /// Messages that came before an answer that was waited for.
    kept: VecDeque<Message>,
}

enum Message {
    /// The answer to a request, by the request's number.
    Answer(u32, Result<Vec<u8>, PulseError>),
    /// Something the server says of its own accord.
    Notice(Box<Command>),
    /// Samples of a recording, by its channel.
    Sound(u32, Vec<u8>),
}

impl Server {
    fn connect() -> Result<Self> {
        let (socket, cookie) = reach_server()?;
        Self::greet(socket, cookie.unwrap_or_default())
    }

    fn greet(socket: UnixStream, cookie: Vec<u8>) -> Result<Self> {
        socket.set_read_timeout(Some(TICK))?;
        socket.set_write_timeout(Some(ANSWER_WITHIN))?;
        let mut server = Self {
            socket,
            version: protocol::MAX_VERSION,
            next_number: 0,
            received: Vec::new(),
            kept: VecDeque::new(),
        };
        let greeting: protocol::AuthReply = server.ask(&Command::Auth(protocol::AuthParams {
            version: protocol::MAX_VERSION,
            supports_shm: false,
            supports_memfd: false,
            cookie,
        }))?;
        server.version = greeting.version.min(protocol::MAX_VERSION);
        let mut props = Props::new();
        props.set(Prop::ApplicationName, recording_name()?);
        props.set(
            Prop::ApplicationProcessId,
            CString::new(std::process::id().to_string())?,
        );
        let _: protocol::SetClientNameReply = server.ask(&Command::SetClientName(props))?;
        Ok(server)
    }

    fn players(&mut self) -> Result<Vec<Player>> {
        let inputs: Vec<SinkInputInfo> = self.ask(&Command::GetSinkInputInfoList)?;
        let clients: Vec<ClientInfo> = if inputs.is_empty() {
            Vec::new()
        } else {
            self.ask(&Command::GetClientInfoList)?
        };
        Ok(inputs
            .iter()
            .filter_map(|input| Player::new(input, &clients))
            .collect())
    }

    /// Make a request, whose answer comes under the number returned.
    fn send(&mut self, request: &Command) -> Result<u32> {
        let number = self.next_number;
        self.next_number = number.wrapping_add(1);
        protocol::write_command_message(&mut self.socket, number, request, self.version)
            .context("the sound server takes no requests")?;
        Ok(number)
    }

    /// Make a request and wait for its answer. What else arrives is kept for [`next`](Self::next).
    fn ask<T: CommandReply>(&mut self, request: &Command) -> Result<T> {
        let number = self.send(request)?;
        let asked = Instant::now();
        while asked.elapsed() < ANSWER_WITHIN {
            match self.receive()? {
                Some(Message::Answer(answered, answer)) if answered == number => {
                    let answer = answer
                        .map_err(|error| anyhow!("the sound server refused a request: {error}"))?;
                    return self.read(&answer);
                }
                Some(other) => self.kept.push_back(other),
                None => {}
            }
        }
        bail!("the sound server did not answer")
    }

    /// Read what a request was answered with.
    fn read<T: CommandReply>(&self, mut answer: &[u8]) -> Result<T> {
        TagStructReader::new(&mut answer, self.version)
            .read()
            .context("the sound server's answer could not be read")
    }

    /// The next message, or `None` when a moment passes without one.
    fn next(&mut self) -> Result<Option<Message>> {
        match self.kept.pop_front() {
            Some(message) => Ok(Some(message)),
            None => self.receive(),
        }
    }

    fn receive(&mut self) -> Result<Option<Message>> {
        let mut part = [0; 16 * 1024];
        loop {
            if let Some(message) = self.split_off_message()? {
                return Ok(Some(message));
            }
            match self.socket.read(&mut part) {
                Ok(0) => bail!("the sound server ended the connection"),
                Ok(length) => self.received.extend_from_slice(&part[..length]),
                Err(error) => match error.kind() {
                    ErrorKind::WouldBlock | ErrorKind::TimedOut => return Ok(None),
                    ErrorKind::Interrupted => {}
                    _ => return Err(error).context("the connection to the sound server failed"),
                },
            }
        }
    }

    /// The first message received, once all of it has been.
    fn split_off_message(&mut self) -> Result<Option<Message>> {
        while self.received.len() >= protocol::DESCRIPTOR_SIZE {
            let descriptor = protocol::read_descriptor(&mut self.received.as_slice())?;
            let end = protocol::DESCRIPTOR_SIZE + descriptor.length as usize;
            if self.received.len() < end {
                break;
            }
            let rest = self.received.split_off(end);
            let mut body = std::mem::replace(&mut self.received, rest);
            body.drain(..protocol::DESCRIPTOR_SIZE);
            if descriptor.channel != NO_CHANNEL {
                return Ok(Some(Message::Sound(descriptor.channel, body)));
            }
            match self.message(&body) {
                Ok(message) => return Ok(Some(message)),
                // One the library does not know, which nothing here waits for.
                Err(error) => tracing::debug!(%error, "a message of the sound server was skipped"),
            }
        }
        Ok(None)
    }

    fn message(&self, body: &[u8]) -> Result<Message> {
        let mut rest = body;
        let mut tags = TagStructReader::new(&mut rest, self.version);
        let (kind, number) = (tags.read_enum()?, tags.read_u32()?);
        Ok(match kind {
            CommandTag::Error => Message::Answer(number, Err(tags.read_enum()?)),
            CommandTag::Reply => Message::Answer(number, Ok(rest.to_vec())),
            _ => {
                let (_, notice) = Command::read_tag_prefixed(&mut &*body, self.version)?;
                Message::Notice(Box::new(notice))
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Write};

    use pulseaudio::protocol::{
        AuthReply, RecordStreamMovedParams, SetClientNameReply, SubscriptionEvent,
        SubscriptionEventFacility,
    };

    use super::*;

    const VERSION: u16 = protocol::MAX_VERSION;
    const BROWSER: u32 = 100;
    const RADIO: u32 = 200;

    /// The server's end of a connection. Requests are numbered from nought, so an answer can be
    /// sent before its request, and no test needs a second thread.
    struct FakeServer {
        socket: BufReader<UnixStream>,
        next_answer: u32,
    }

    impl FakeServer {
        fn with_recorder() -> (Self, Recorder) {
            let (ours, theirs) = UnixStream::pair().unwrap();
            theirs.set_read_timeout(Some(ANSWER_WITHIN)).unwrap();
            let mut server = Self {
                socket: BufReader::new(theirs),
                next_answer: 0,
            };
            server.answer(&AuthReply {
                version: VERSION,
                ..Default::default()
            });
            server.answer(&SetClientNameReply { client_id: 1 });
            let recorder = Recorder::on(Server::greet(ours, Vec::new()).unwrap()).unwrap();
            let subscribed = server.number();
            protocol::write_ack_message(server.socket.get_mut(), subscribed).unwrap();
            (server, recorder)
        }

        fn number(&mut self) -> u32 {
            self.next_answer += 1;
            self.next_answer - 1
        }

        fn answer(&mut self, answer: &impl CommandReply) {
            let number = self.number();
            protocol::write_reply_message(self.socket.get_mut(), number, answer, VERSION).unwrap();
        }

        fn refuse(&mut self) {
            let number = self.number();
            protocol::write_error(self.socket.get_mut(), number, &PulseError::NoEntity).unwrap();
        }

        /// Answer the next question of what plays, with streams and their processes.
        fn plays(&mut self, streams: &[(u32, u32)]) {
            let inputs: Vec<_> = streams.iter().map(|&(id, pid)| input(id, pid)).collect();
            self.answer(&inputs);
            if !inputs.is_empty() {
                self.answer(&Vec::<ClientInfo>::new());
            }
        }

        /// Answer the next request for a recording: it has a channel, and is of that source.
        fn records(&mut self, channel: u32, source: &str) {
            self.answer(&CreateRecordStreamReply {
                channel,
                sink_name: Some(CString::new(source).unwrap()),
                ..Default::default()
            });
        }

        fn sends(&mut self, channel: u32, samples: &[f32]) {
            let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
            protocol::write_memblock(self.socket.get_mut(), channel, &bytes, 0).unwrap();
        }

        fn says(&mut self, notice: &Command) {
            let socket = self.socket.get_mut();
            protocol::write_command_message(socket, u32::MAX, notice, VERSION).unwrap();
        }

        /// The streams the app has asked to record, and the recordings it has ended, since the
        /// last look. Lists and greetings are passed over.
        fn requests(&mut self) -> (Vec<RecordStreamParams>, Vec<u32>) {
            let (mut asked, mut ended) = (Vec::new(), Vec::new());
            self.socket.get_ref().set_nonblocking(true).unwrap();
            while let Ok((_, command)) = protocol::read_command_message(&mut self.socket, VERSION) {
                match command {
                    Command::CreateRecordStream(params) => asked.push(params),
                    Command::DeleteRecordStream(channel) => ended.push(channel),
                    _ => {}
                }
            }
            self.socket.get_ref().set_nonblocking(false).unwrap();
            (asked, ended)
        }
    }

    fn input(index: u32, pid: u32) -> SinkInputInfo {
        let mut props = Props::new();
        let pid = CString::new(pid.to_string()).unwrap();
        props.set(Prop::ApplicationProcessId, pid);
        SinkInputInfo {
            index,
            props,
            ..Default::default()
        }
    }

    /// What is heard until a moment passes without a message.
    fn heard(recorder: &mut Recorder) -> Vec<f32> {
        let mut heard = Vec::new();
        loop {
            let waiting = Instant::now();
            heard.extend_from_slice(recorder.listen().unwrap().unwrap_or_default());
            if waiting.elapsed() >= TICK {
                return heard;
            }
        }
    }

    fn of_the_browser(player: &Player) -> bool {
        player.pid == BROWSER
    }

    #[test]
    fn only_the_wanted_stream_is_recorded_and_nothing_may_take_its_place() {
        let (mut server, mut recorder) = FakeServer::with_recorder();
        assert!(recorder.is_due());
        server.plays(&[(7, BROWSER), (8, RADIO)]);
        recorder.record(of_the_browser).unwrap();
        assert!(!recorder.is_due());
        let (asked, _) = server.requests();
        let [asked] = asked.as_slice() else {
            panic!("{asked:?}")
        };
        assert_eq!(asked.direct_on_input_index, Some(7));
        assert!(asked.flags.no_move);
        let fallback = asked.props.get_bytes(c"node.dont-fallback");
        assert_eq!(fallback, Some(c"true".to_bytes_with_nul()));

        server.records(0, "speakers.monitor");
        server.sends(0, &[0.5, -0.25]);
        // Not a recording of ours.
        server.sends(3, &[1.0]);
        server.sends(0, &[0.125]);
        assert_eq!(heard(&mut recorder), [0.5, -0.25, 0.125]);
        // Asked for once.
        server.plays(&[(7, BROWSER)]);
        recorder.record(of_the_browser).unwrap();
        assert_eq!(server.requests(), (vec![], vec![]));
    }

    #[test]
    fn a_recording_of_a_microphone_is_ended_and_not_heard() {
        let (mut server, mut recorder) = FakeServer::with_recorder();
        server.plays(&[(7, BROWSER)]);
        recorder.record(of_the_browser).unwrap();
        server.records(4, "webcam");
        server.sends(4, &[1.0]);
        assert!(heard(&mut recorder).is_empty());
        assert_eq!(server.requests().1, [4]);
    }

    #[test]
    fn a_recording_that_is_moved_is_ended_and_started_again() {
        let (mut server, mut recorder) = FakeServer::with_recorder();
        server.plays(&[(7, BROWSER)]);
        recorder.record(of_the_browser).unwrap();
        server.records(4, "speakers.monitor");
        server.sends(4, &[0.5]);
        server.says(&Command::RecordStreamMoved(RecordStreamMovedParams {
            stream_index: 4,
            device_index: 2,
            device_name: c"webcam".into(),
            device_suspended: false,
            buffer_attr: stream::BufferAttr::default(),
            configured_source_latency: 0,
        }));
        server.sends(4, &[1.0]);
        assert_eq!(heard(&mut recorder), [0.5]);
        assert!(recorder.is_due());
        assert_eq!(server.requests().1, [4]);
        server.refuse();

        server.plays(&[(7, BROWSER)]);
        recorder.record(of_the_browser).unwrap();
        assert_eq!(server.requests().0.len(), 1);
    }

    #[test]
    fn a_stream_that_comes_goes_or_was_refused_is_looked_for_again() {
        let (mut server, mut recorder) = FakeServer::with_recorder();
        let says = |event_type| {
            Command::SubscribeEvent(SubscriptionEvent {
                event_facility: SubscriptionEventFacility::SinkInput,
                event_type,
                index: Some(7),
            })
        };
        server.plays(&[]);
        recorder.record(of_the_browser).unwrap();
        // Its volume, say.
        server.says(&says(SubscriptionEventType::Changed));
        assert!(heard(&mut recorder).is_empty() && !recorder.is_due());
        server.says(&says(SubscriptionEventType::New));
        assert!(heard(&mut recorder).is_empty() && recorder.is_due());

        server.plays(&[(7, BROWSER)]);
        recorder.record(of_the_browser).unwrap();
        server.refuse();
        assert!(heard(&mut recorder).is_empty());
        server.plays(&[(7, BROWSER)]);
        recorder.record(of_the_browser).unwrap();
        assert_eq!(server.requests().0.len(), 2);

        // Ended by the server, and by us when the server goes on without the stream.
        server.records(0, "speakers.monitor");
        server.says(&Command::RecordStreamKilled(0));
        assert!(heard(&mut recorder).is_empty() && recorder.is_due());
        server.plays(&[(7, BROWSER)]);
        recorder.record(of_the_browser).unwrap();
        server.records(1, "speakers.monitor");
        assert!(heard(&mut recorder).is_empty());
        server.plays(&[(8, RADIO)]);
        recorder.record(of_the_browser).unwrap();
        assert_eq!(server.requests().1, [1]);
    }

    /// A message can come in pieces, as sound of any length does.
    #[test]
    fn a_message_is_read_once_all_of_it_has_come() {
        let (mut server, mut recorder) = FakeServer::with_recorder();
        server.plays(&[(7, BROWSER)]);
        recorder.record(of_the_browser).unwrap();
        server.records(0, "speakers.monitor");
        assert!(heard(&mut recorder).is_empty());
        let mut message = Vec::new();
        protocol::write_memblock(&mut message, 0, &0.5f32.to_le_bytes(), 0).unwrap();
        for part in message.chunks(9) {
            assert_eq!(recorder.listen().unwrap(), None);
            server.socket.get_mut().write_all(part).unwrap();
        }
        assert_eq!(recorder.listen().unwrap(), Some([0.5].as_slice()));
        drop(server);
        assert!(recorder.listen().is_err());
    }

    #[test]
    fn a_program_that_describes_itself_once_is_known_by_its_client() {
        let described = |properties: &[(Prop, &str)]| {
            let mut props = Props::new();
            for &(prop, value) in properties {
                props.set(prop, CString::new(value).unwrap());
            }
            props
        };
        let client = |properties: &[(Prop, &str)]| {
            [ClientInfo {
                index: 5,
                props: described(properties),
                ..Default::default()
            }]
        };
        let stream = |properties: &[(Prop, &str)]| SinkInputInfo {
            index: 7,
            client_index: Some(5),
            props: described(properties),
            ..Default::default()
        };
        let player = |program: Option<&str>| {
            Some(Player {
                stream: 7,
                pid: 4242,
                program: program.map(Into::into),
                name: Some("Player: news".into()),
            })
        };

        let news = stream(&[(Prop::ApplicationName, "Player: news")]);
        let native = client(&[
            (Prop::ApplicationName, "Player"),
            (Prop::ApplicationProcessId, "4242"),
            (Prop::ApplicationProcessBinary, "player"),
        ]);
        assert_eq!(Player::new(&news, &native), player(Some("player")));
        // The server's own, such as sound passed from one device to another.
        assert_eq!(Player::new(&news, &[]), None);

        // One that does not say which program it is, and whom PipeWire says it is instead.
        let quiet = stream(&[
            (Prop::ApplicationName, "Player: news"),
            (Prop::ApplicationProcessId, "4242"),
        ]);
        let filled_in = client(&[
            (Prop::ApplicationProcessId, "4242"),
            (Prop::ApplicationProcessBinary, "pipewire"),
        ]);
        assert_eq!(Player::new(&quiet, &filled_in), player(None));
    }
}
