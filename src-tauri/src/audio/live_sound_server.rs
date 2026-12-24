//! The captures against a real PulseAudio or PipeWire server, ignored by default. With one
//! running, and `pactl` and `pacat` installed:
//!
//! ```sh
//! cargo test --all-features -- --ignored live_sound_server
//! ```
//!
//! They add devices of their own, move the server's defaults, and put everything back.

use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::Result;
use tokio::sync::mpsc::{Receiver, Sender, channel};
use tokio_util::sync::CancellationToken;

use super::applications::SystemCapture;
use super::capture::run_microphone;
use super::loopback::run_system_loopback;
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
        let added = Instant::now();
        while !pactl(&["list", "short", kind]).contains(name) {
            assert!(added.elapsed() < SOON, "{name} was not added");
            std::thread::sleep(Duration::from_millis(50));
        }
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
    fn play_to(&mut self, output: &str) {
        let mut player = Command::new("pacat")
            .args(["--raw", "--rate=44100", "--channels=2", "--format=s16le"])
            .arg("--latency-msec=300")
            .arg(format!("--device={output}"))
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut sound = player.stdin.take().unwrap();
        self.playing.push(player);
        let wave: Vec<u8> = (0..88_200)
            .flat_map(|i| if i / 200 % 2 == 0 { 12_000i16 } else { -12_000 }.to_le_bytes())
            .collect();
        std::thread::spawn(move || while sound.write_all(&wave).is_ok() {});
    }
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
    // All of it: PulseAudio drops, without a word, what a recording has no room for.
    while capture.chunks.try_recv().is_ok() {}
    std::thread::sleep(Duration::from_secs(5));
    let mut received = 0;
    while let Ok(chunk) = capture.chunks.try_recv() {
        assert_eq!(chunk.pcm_le.len(), 2 * chunk_samples(RATE));
        received += 1;
    }
    assert!((48..=52).contains(&received), "{received} chunks in 5 s");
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
    let loudest = capture.loudest(SOON, HEARD / 10.0);
    assert!(
        loudest < HEARD / 10.0,
        "the microphone was heard ({loudest})"
    );
    let ended = Instant::now();
    while !capture.thread.is_finished() {
        assert!(ended.elapsed() < SOON, "the capture goes on");
        std::thread::sleep(Duration::from_millis(50));
    }
    let error = capture.stop().unwrap_err();
    assert_eq!(
        error.downcast_ref::<CaptureLost>(),
        Some(&CaptureLost::OutputDisconnected),
        "{error:#}"
    );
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
    let _server = Server::with_default_output("speakers");
    let threads = || std::fs::read_dir("/proc/self/task").unwrap().count();
    let connections = || pactl(&["list", "short", "clients"]).lines().count();
    let (output, _) = devices::pick_monitor(None).unwrap();
    Capture::of_system_audio(None).stop().unwrap();
    let before = (threads(), connections());
    for _ in 0..100 {
        assert!(devices::output_and_default(&output).unwrap().0);
        devices::list_outputs().unwrap();
        list_input_devices().unwrap();
    }
    for _ in 0..10 {
        Capture::of_system_audio(None).stop().unwrap();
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
