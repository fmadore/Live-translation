//! A recording on the PulseAudio or PipeWire server that stays on the source it was opened on.
//!
//! Unless told not to, both servers move a recording. One on the default input goes along when
//! the default changes, and with no microphone the default input is the default output's
//! monitor: a headset plugged in during a call turned system audio into its microphone. One
//! whose device is unplugged goes to another. cpal lists the devices ([`host`](super::host)) but
//! has no setting for this, so the recording is made here, with the client library cpal uses.
//!
//! Each has a connection of its own, which is closed with it. A client that is only dropped
//! leaves its connection open (see [`host`](super::host)).

use std::ffi::CString;
use std::future::Future;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use anyhow::{Context, Result};
use cpal::traits::DeviceTrait;
use pulseaudio::protocol::{RecordStreamParams, SampleFormat, SampleSpec, stream};
use pulseaudio::{Client, ClientError};
use tauri::async_runtime;

use crate::sync::wait_at_most;

/// How long the server has for each answer; as long as cpal gives it.
pub(super) const ANSWER_WITHIN: Duration = Duration::from_secs(2);

/// How often a recording is asked after. The client library drops the server's word that it has
/// ended.
const CHECK_INTERVAL: Duration = Duration::from_secs(1);

/// How many milliseconds of sound the server delivers at a time. Left to its default that is its
/// whole buffer, about two seconds, so speech reached the provider seconds late and in bursts.
pub(super) const FRAGMENT_MS: u32 = 30;

/// A new connection to the server, and what it knows this user by, if it asks.
pub(super) fn reach_server() -> Result<(UnixStream, Option<Vec<u8>>)> {
    let path = pulseaudio::socket_path_from_env().context("no sound server")?;
    let socket = UnixStream::connect(path).context("the sound server does not answer")?;
    let cookie = pulseaudio::cookie_path_from_env().and_then(|path| std::fs::read(path).ok());
    Ok((socket, cookie))
}

/// What the server is told that a recording is called. No two have the same name, so that no volume
/// or device set for one is restored to the next.
pub(super) fn recording_name() -> Result<CString> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = format!("live-translation-{}-{number}", std::process::id());
    Ok(CString::new(name)?)
}

/// The name of the source `device` stands for, when it is one of the server's.
pub(super) fn source_of(device: &cpal::Device) -> Option<String> {
    let id = device.id().ok()?;
    (id.host() == cpal::HostId::PulseAudio).then(|| id.id().to_owned())
}

/// A recording, for as long as it is kept.
pub(super) struct Recording {
    _connection: Connection,
    watch: async_runtime::JoinHandle<()>,
}

/// The app's end of a connection, to close it by: the client library holds the other handle to
/// it, in a thread that ends once the connection has.
struct Connection(UnixStream);

impl Drop for Connection {
    fn drop(&mut self) {
        let _ = self.0.shutdown(Shutdown::Both);
    }
}

impl Recording {
    /// Record `source` at `rate`, in the channels it has. `deliver` gets their interleaved
    /// samples as little-endian f32, and how many channels there are, on the connection's
    /// thread; `failed` is told once if the recording ends by itself.
    pub(super) fn start(
        source: &str,
        rate: u32,
        mut deliver: impl FnMut(&[u8], usize) + Send + 'static,
        failed: impl FnOnce(cpal::Error) + Send + 'static,
    ) -> Result<Self> {
        let (socket, cookie) = reach_server()?;
        // For the greeting, which the library waits for; it does not wait on the socket later.
        socket.set_read_timeout(Some(ANSWER_WITHIN))?;
        socket.set_write_timeout(Some(ANSWER_WITHIN))?;
        let connection = Connection(socket.try_clone()?);
        let client = Client::new_unix(recording_name()?, socket, cookie)
            .context("the sound server refused the app")?;

        let source = CString::new(source)?;
        let found = answer(client.source_info_by_name(source.clone()))
            .context("the source is not there")?;
        let channels = found.channel_map.num_channels();
        let sample_spec = SampleSpec {
            format: SampleFormat::Float32Le,
            channels,
            sample_rate: rate,
        };
        let recording = answer(client.create_record_stream(
            RecordStreamParams {
                sample_spec,
                channel_map: found.channel_map,
                // By name: from a number, PipeWire does not learn that a monitor is meant.
                source_name: Some(source),
                buffer_attr: stream::BufferAttr {
                    // As much as the server can hold. It drops, without a word, a piece of
                    // sound that does not fit.
                    max_length: u32::MAX,
                    fragment_size: rate * FRAGMENT_MS / 1000 * u32::from(channels) * 4,
                    ..Default::default()
                },
                flags: stream::StreamFlags {
                    no_move: true,
                    adjust_latency: true,
                    ..Default::default()
                },
                ..Default::default()
            },
            move |samples: &[u8]| deliver(samples, usize::from(channels)),
        ))
        .context("the recording could not be started")?;

        let watch = async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(CHECK_INTERVAL).await;
                // A server that does not answer has not said that the recording is over.
                if let Ok(Err(error)) =
                    tokio::time::timeout(ANSWER_WITHIN, recording.timing_info()).await
                {
                    failed(cpal::Error::with_message(
                        cpal::ErrorKind::StreamInvalidated,
                        format!("the sound server ended the recording: {error}"),
                    ));
                    return;
                }
            }
        });
        Ok(Self {
            _connection: connection,
            watch,
        })
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        self.watch.abort();
    }
}

pub(super) fn answer<T>(asked: impl Future<Output = Result<T, ClientError>>) -> Result<T> {
    wait_at_most(ANSWER_WITHIN, asked)
        .context("the sound server did not answer")?
        .map_err(Into::into)
}
