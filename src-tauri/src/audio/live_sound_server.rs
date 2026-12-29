//! The captures against a real PulseAudio or PipeWire server, ignored by default. With one
//! running, and `pactl` and `pacat` installed:
//!
//! ```sh
//! cargo test --all-features -- --ignored live_sound_server
//! ```
//!
//! They add devices of their own, move the server's defaults, and put everything back.

use std::ffi::CString;
use std::io::Write;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::Result;
use pulseaudio::protocol::{ChannelMap, PlaybackStreamParams, SampleFormat, SampleSpec};
use pulseaudio::{AsPlaybackSource, Client, PlaybackStream};
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio_util::sync::CancellationToken;

use super::applications::{self, Application, SystemCapture};
use super::capture::run_microphone;
use super::loopback::run_system_loopback;
use super::pulse::{answer, reach_server};
use super::sink::AudioSink;
use super::{AudioChunk, CaptureLost, chunk_samples, devices, list_input_devices};
use crate::sync::lock;
use crate::types::AudioLevel;

const RATE: u32 = 16_000;
/// A device that has changed is noticed within two seconds and the next one opened within two
/// more; a busy machine gets half as long again.
const SOON: Duration = Duration::from_secs(6);
/// Louder than this is the tone, and quieter than a tenth of it is silence.
const HEARD: f32 = 0.2;

/// One test at a time has the server.
static SERVER: Mutex<()> = Mutex::new(());

fn pactl(arguments: &[&str]) -> String {
    let done = Command::new("pactl").args(arguments).output().unwrap();
    let error = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "pactl {arguments:?}: {error}");
    String::from_utf8(done.stdout).unwrap().trim().to_owned()
}

/// What a test adds to the server, and its defaults from before. All of it is put back.
struct Server {
    _alone: MutexGuard<'static, ()>,
    defaults: [(&'static str, String); 2],
    added: Vec<(&'static str, String)>,
    playing: Vec<Child>,
}

impl Server {
    /// The server with an output of the test's as its default, and no microphone but the
    /// computer's own, if it has one.
    fn with_default_output(name: &'static str) -> Self {
        let alone = lock(&SERVER);
        let mut server = Self {
            _alone: alone,
            defaults: [
                ("set-default-sink", pactl(&["get-default-sink"])),
                ("set-default-source", pactl(&["get-default-source"])),
            ],
            added: Vec::new(),
            playing: Vec::new(),
        };
        server.add_output(name);
        pactl(&["set-default-sink", name]);
        server
    }

    fn add(&mut self, name: &'static str, kind: &str, module: &[&str]) {
        let module = pactl(&[&["load-module"], module].concat());
        self.added.push((name, module));
        wait_for(name, || pactl(&["list", "short", kind]).contains(name));
    }

    fn add_output(&mut self, name: &'static str) {
        let module = ["module-null-sink", &format!("sink_name={name}")];
        self.add(name, "sinks", &module);
    }

    /// A microphone that hears what plays to `room`, made the default as a headset's is.
    fn plug_in_microphone(&mut self, name: &'static str, room: &str) {
        let (source, hears) = (
            format!("source_name={name}"),
            format!("master={room}.monitor"),
        );
        self.add(name, "sources", &["module-remap-source", &source, &hears]);
        pactl(&["set-default-source", name]);
    }

    fn unplug(&mut self, name: &str) {
        let index = self.added.iter().position(|(added, _)| *added == name);
        let (_, module) = self.added.remove(index.unwrap());
        pactl(&["unload-module", &module]);
    }

    /// Play a square wave to an output for as long as the test runs, as a player does of which
    /// PulseAudio dropped most while a recording had room for only one piece of 30 ms.
    fn play_to(&mut self, output: &str) -> u32 {
        self.play(output, 12_000)
    }

    /// The same, this loud. Returns the process that plays.
    fn play(&mut self, output: &str, loud: i16) -> u32 {
        let mut player = Command::new("pacat")
            .args(["--raw", "--rate=44100", "--channels=2", "--format=s16le"])
            .arg("--latency-msec=300")
            .arg(format!("--device={output}"))
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut sound = player.stdin.take().unwrap();
        let pid = player.id();
        self.playing.push(player);
        let wave: Vec<u8> = (0..88_200)
            .flat_map(|i| if i / 200 % 2 == 0 { loud } else { -loud }.to_le_bytes())
            .collect();
        std::thread::spawn(move || while sound.write_all(&wave).is_ok() {});
        wait_for("the player", || stream_of(pid).is_some());
        pid
    }

    fn close(&mut self, pid: u32) {
        let index = self.playing.iter().position(|player| player.id() == pid);
        let mut player = self.playing.remove(index.unwrap());
        player.kill().unwrap();
        player.wait().unwrap();
    }
}

/// The server's number for the stream a process plays.
fn stream_of(pid: u32) -> Option<String> {
    let streams = pactl(&["list", "sink-inputs"]);
    let its_own = format!("application.process.id = \"{pid}\"");
    let stream = streams.split("Sink Input #").find(|s| s.contains(&its_own));
    Some(stream?.lines().next()?.to_owned())
}

/// Plays a square wave from this process, which is an application like any other then, for as long
/// as it is kept. Two of them at once are not as loud as [`Server::play`] can be.
struct Playing {
    stream: PlaybackStream,
    connection: UnixStream,
}

impl Playing {
    fn to(output: &str) -> Self {
        let (socket, cookie) = reach_server().unwrap();
        let connection = socket.try_clone().unwrap();
        let client = Client::new_unix(c"tests", socket, cookie).unwrap();
        let params = PlaybackStreamParams {
            sample_spec: SampleSpec {
                format: SampleFormat::Float32Le,
                channels: 1,
                sample_rate: 44_100,
            },
            channel_map: ChannelMap::mono(),
            sink_name: Some(CString::new(output).unwrap()),
            ..Default::default()
        };
        let wave = |i| if i / 200 % 2 == 0 { 0.25f32 } else { -0.25 };
        let mut wave = (0u32..).flat_map(move |i| wave(i).to_le_bytes());
        let play = move |sound: &mut [u8]| {
            sound.fill_with(|| wave.next().unwrap());
            sound.len()
        };
        let stream = client.create_playback_stream(params, play.as_playback_source());
        let playing = Self {
            stream: answer(stream).unwrap(),
            connection,
        };
        wait_for("the stream", || stream_of(std::process::id()).is_some());
        playing
    }

    fn pause(&self) {
        answer(self.stream.cork()).unwrap();
    }

    fn resume(&self) {
        answer(self.stream.uncork()).unwrap();
    }
}

impl Drop for Playing {
    fn drop(&mut self) {
        let _ = self.connection.shutdown(Shutdown::Both);
    }
}

fn wait_for(what: &str, done: impl Fn() -> bool) {
    let waiting = Instant::now();
    while !done() {
        assert!(waiting.elapsed() < SOON, "waited in vain for {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn listed(pid: u32) -> Option<Application> {
    let list = applications::list().unwrap();
    assert!(list.supported);
    let mut applications = list.applications.into_iter();
    applications.find(|application| application.process.pid == pid)
}

impl Drop for Server {
    fn drop(&mut self) {
        for player in &mut self.playing {
            let _ = player.kill();
            let _ = player.wait();
        }
        let undo = |arguments: [&str; 2]| {
            let _ = Command::new("pactl")
                .args(arguments)
                .stderr(Stdio::null())
                .status();
        };
        for (set, default) in &self.defaults {
            // With no microphone the server names a monitor. Set by us, it would stay the default.
            if !default.ends_with(super::MONITOR_SUFFIX) {
                undo([set, default]);
            }
        }
        for (_, module) in self.added.iter().rev() {
            undo(["unload-module", module]);
        }
    }
}

/// A capture on a thread of its own, as a session runs it.
struct Capture {
    levels: Receiver<AudioLevel>,
    chunks: Receiver<AudioChunk>,
    cancel: CancellationToken,
    thread: JoinHandle<Result<()>>,
}

impl Capture {
    fn start(
        run: impl FnOnce(Sender<AudioLevel>, AudioSink, &CancellationToken) -> Result<()>
        + Send
        + 'static,
    ) -> Self {
        let (level_tx, levels) = channel(4096);
        let (chunk_tx, chunks) = channel(4096);
        let cancel = CancellationToken::new();
        let stop = cancel.clone();
        let thread = std::thread::spawn(move || run(level_tx, chunk_tx.into(), &stop));
        let mut capture = Self {
            levels,
            chunks,
            cancel,
            thread,
        };
        let started = Instant::now();
        while capture.levels.try_recv().is_err() {
            assert!(started.elapsed() < SOON, "nothing was captured");
            std::thread::sleep(Duration::from_millis(20));
        }
        capture
    }

    fn of_system_audio(output: Option<&str>) -> Self {
        let output = output.map(|name| format!("pulseaudio:{name}"));
        Self::start(move |levels, chunks, cancel| {
            run_system_loopback(output, SystemCapture::Output, RATE, levels, chunks, cancel)
        })
    }

    fn of_application(pid: u32) -> Self {
        let process = Some(listed(pid).unwrap().process);
        let capture = SystemCapture::Application { process };
        Self::start(move |levels, chunks, cancel| {
            run_system_loopback(None, capture, RATE, levels, chunks, cancel)
        })
    }

    fn of_microphone(name: Option<&str>) -> Self {
        let microphone = name.map(|name| format!("pulseaudio:{name}"));
        Self::start(move |levels, chunks, cancel| {
            run_microphone(microphone.as_deref(), RATE, levels, chunks, cancel)
        })
    }

    /// The loudest of the next `time`, or of less once `enough` has been heard.
    fn loudest(&mut self, time: Duration, enough: f32) -> f32 {
        while self.levels.try_recv().is_ok() {}
        let (listening, mut loudest) = (Instant::now(), 0f32);
        while listening.elapsed() < time && loudest <= enough {
            std::thread::sleep(Duration::from_millis(50));
            while let Ok(level) = self.levels.try_recv() {
                loudest = loudest.max(level.peak);
            }
        }
        loudest
    }

    fn assert_heard(&mut self) {
        let loudest = self.loudest(SOON, HEARD);
        assert!(loudest > HEARD, "nothing heard (peak {loudest})");
    }

    /// Long enough for a change of the devices to have been noticed.
    fn assert_silent(&mut self) {
        let loudest = self.loudest(SOON / 2, HEARD / 10.0);
        assert!(
            loudest < HEARD / 10.0,
            "something else was heard (peak {loudest})"
        );
    }

    /// Sound goes on arriving without a gap, and none of it twice: PulseAudio drops, without a
    /// word, what a recording has no room for.
    fn assert_whole(&mut self) {
        while self.chunks.try_recv().is_ok() {}
        std::thread::sleep(Duration::from_secs(5));
        let mut received = 0;
        while let Ok(chunk) = self.chunks.try_recv() {
            assert_eq!(chunk.pcm_le.len(), 2 * chunk_samples(RATE));
            received += 1;
        }
        assert!((48..=52).contains(&received), "{received} chunks in 5 s");
    }

    /// It ends by itself for that reason, and no microphone is heard before it does.
    fn assert_ends(mut self, reason: CaptureLost) {
        let loudest = self.loudest(SOON, HEARD / 10.0);
        assert!(
            loudest < HEARD / 10.0,
            "the microphone was heard ({loudest})"
        );
        wait_for("the end", || self.thread.is_finished());
        let error = self.stop().unwrap_err();
        let lost = error.downcast_ref::<CaptureLost>();
        assert_eq!(lost, Some(&reason), "{error:#}");
    }

    fn stop(self) -> Result<()> {
        self.cancel.cancel();
        self.thread.join().unwrap()
    }
}

#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn system_audio_is_what_plays_to_the_default_output() {
    let mut server = Server::with_default_output("speakers");
    let outputs = devices::list_outputs().unwrap();
    let default = outputs.iter().find(|output| output.is_default).unwrap();
    assert_eq!(default.id, "pulseaudio:speakers");
    let microphones = list_input_devices().unwrap();
    assert!(
        microphones
            .iter()
            .all(|input| !input.id.ends_with(super::MONITOR_SUFFIX)),
        "{microphones:?}"
    );

    server.play_to("speakers");
    let mut capture = Capture::of_system_audio(None);
    capture.assert_heard();
    capture.assert_whole();
    capture.stop().unwrap();
}

/// As when a headset is put on in the middle of a call.
#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn a_new_default_output_is_followed_unless_one_was_chosen() {
    let mut server = Server::with_default_output("speakers");
    server.add_output("headset");
    server.play_to("headset");
    let mut following = Capture::of_system_audio(None);
    let mut chosen = Capture::of_system_audio(Some("speakers"));
    following.assert_silent();
    pactl(&["set-default-sink", "headset"]);
    following.assert_heard();
    chosen.assert_silent();
    following.stop().unwrap();
    chosen.stop().unwrap();
}

/// PulseAudio moves a recording that is on the default input along with it, and with no
/// microphone the default input is the default output's monitor.
#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn system_audio_does_not_become_a_microphone_that_is_plugged_in() {
    let mut server = Server::with_default_output("speakers");
    server.add_output("room");
    server.play_to("room");
    let mut capture = Capture::of_system_audio(None);
    capture.assert_silent();
    server.plug_in_microphone("webcam", "room");
    capture.assert_silent();
    capture.stop().unwrap();
}

#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn system_audio_ends_with_its_output_and_does_not_become_a_microphone() {
    let mut server = Server::with_default_output("room");
    server.play_to("room");
    server.plug_in_microphone("webcam", "room");
    server.add_output("headset");
    let mut capture = Capture::of_system_audio(Some("headset"));
    capture.assert_silent();
    server.unplug("headset");
    capture.assert_ends(CaptureLost::OutputDisconnected);
}

/// As when a call is captured while music plays.
#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn one_application_is_captured_and_nothing_that_plays_beside_it() {
    let mut server = Server::with_default_output("speakers");
    let music = server.play_to("speakers");
    let call = server.play("speakers", 0);
    let mut of_the_call = Capture::of_application(call);
    let mut of_the_music = Capture::of_application(music);
    of_the_music.assert_heard();
    of_the_call.assert_silent();
    // To a headset that is put on: PulseAudio ends the recording, PipeWire takes it along.
    server.add_output("headset");
    pactl(&["move-sink-input", &stream_of(music).unwrap(), "headset"]);
    of_the_music.assert_heard();
    of_the_music.assert_whole();
    of_the_call.stop().unwrap();
    of_the_music.stop().unwrap();
}

/// PipeWire records the microphone for a stream that has ended, unless it is told not to.
#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn an_application_that_falls_silent_is_heard_when_it_plays_again() {
    let mut server = Server::with_default_output("room");
    server.play("room", 30_000);
    server.plug_in_microphone("webcam", "room");
    server.add_output("headset");
    let after = |capture: &mut Capture| {
        // The last of the application's own, and not for a moment anything louder.
        let loudest = capture.loudest(Duration::from_secs(1), 0.7);
        assert!(loudest < 0.7, "the microphone was heard ({loudest})");
        capture.assert_silent();
    };
    let video = Playing::to("headset");
    let mut capture = Capture::of_application(std::process::id());
    capture.assert_heard();
    video.pause();
    after(&mut capture);
    video.resume();
    capture.assert_heard();
    // Two at once make one sound.
    let second = Playing::to("headset");
    std::thread::sleep(Duration::from_secs(1));
    capture.assert_whole();
    drop((video, second));
    after(&mut capture);
    let _third = Playing::to("headset");
    capture.assert_heard();
    capture.stop().unwrap();
}

#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn an_applications_capture_ends_with_it_and_does_not_become_a_microphone() {
    let mut server = Server::with_default_output("room");
    server.play_to("room");
    server.plug_in_microphone("webcam", "room");
    server.add_output("headset");
    let call = server.play("headset", 0);
    let mut capture = Capture::of_application(call);
    capture.assert_silent();
    server.close(call);
    capture.assert_ends(CaptureLost::ApplicationClosed);
}

#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn an_application_is_listed_once_it_has_played_and_until_it_is_closed() {
    let mut server = Server::with_default_output("speakers");
    let player = server.play("speakers", 0);
    assert_eq!(listed(player).unwrap().name, "pacat");
    let this = Playing::to("speakers");
    assert!(listed(std::process::id()).is_some());
    drop(this);
    std::thread::sleep(Duration::from_secs(1));
    assert!(listed(std::process::id()).is_some(), "it still runs");
    server.close(player);
    assert!(listed(player).is_none());
}

#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn a_new_default_microphone_is_followed_unless_one_was_chosen() {
    let mut server = Server::with_default_output("quiet-room");
    server.add_output("room");
    server.play_to("room");
    server.plug_in_microphone("desk", "quiet-room");
    let mut following = Capture::of_microphone(None);
    let mut chosen = Capture::of_microphone(Some("desk"));
    following.assert_silent();
    server.plug_in_microphone("webcam", "room");
    following.assert_heard();
    chosen.assert_silent();
    following.stop().unwrap();
    chosen.stop().unwrap();
}

/// Every check and list once left a connection open, and its thread with it, until the
/// server had no more to give. Only an optimised build did (`audio/host.rs`), so to see it
/// fail this needs `--release`.
#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn a_hundred_checks_lists_and_captures_leave_no_connection_behind() {
    let mut server = Server::with_default_output("speakers");
    let threads = || std::fs::read_dir("/proc/self/task").unwrap().count();
    let connections = || pactl(&["list", "short", "clients"]).lines().count();
    let (output, _) = devices::pick_monitor(None).unwrap();
    let player = server.play("speakers", 0);
    Capture::of_system_audio(None).stop().unwrap();
    let before = (threads(), connections());
    for _ in 0..100 {
        assert!(devices::output_and_default(&output).unwrap().0);
        devices::list_outputs().unwrap();
        list_input_devices().unwrap();
        applications::list().unwrap();
    }
    for _ in 0..10 {
        Capture::of_system_audio(None).stop().unwrap();
        Capture::of_application(player).stop().unwrap();
    }
    // The tests beside this one have a few threads of their own.
    let after = (threads(), connections());
    assert!(
        after.0 < before.0 + 9 && after.1 < before.1 + 5,
        "threads and connections: {before:?}, then {after:?}"
    );
}

#[test]
#[ignore = "needs a PulseAudio or PipeWire server"]
fn an_output_that_is_not_there_is_reported_as_disconnected() {
    let _server = Server::with_default_output("speakers");
    let error = devices::pick_monitor(Some("pulseaudio:no-such-output"))
        .err()
        .unwrap();
    assert_eq!(
        error.downcast_ref::<CaptureLost>(),
        Some(&CaptureLost::OutputDisconnected),
        "{error:#}"
    );
}
