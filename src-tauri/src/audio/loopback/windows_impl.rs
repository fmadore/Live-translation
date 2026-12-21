//! System audio on Windows: WASAPI loopback, of an output or of one application.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use tokio::sync::mpsc::Sender;
use tokio_util::sync::CancellationToken;
use wasapi::{DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

use crate::audio::applications::{ProcessGuard, ProcessIdentity, SystemCapture};
use crate::audio::capture::CaptureState;
use crate::audio::com::Apartment;
use crate::audio::devices::{PresenceCheck, REOPEN_DELAYS, reopen_with_backoff};
use crate::types::{AudioLevel, Origin};

/// `wasapi`'s fallible calls return `Box<dyn Error>`, which is neither `Send` nor
/// `Sync` and so cannot flow into `anyhow` through `?` or `.context()`. This bridges
/// them by stringifying the error behind a static context message.
trait WasapiCtx<T> {
    fn ctx(self, msg: &'static str) -> Result<T>;
}

impl<T, E: std::fmt::Display> WasapiCtx<T> for std::result::Result<T, E> {
    fn ctx(self, msg: &'static str) -> Result<T> {
        self.map_err(|e| anyhow::anyhow!("{msg}: {e}"))
    }
}

/// Sentinel indicating the default render endpoint changed while capturing system default.
#[derive(Debug)]
struct DefaultOutputChanged;

impl std::fmt::Display for DefaultOutputChanged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("default output device changed")
    }
}

impl std::error::Error for DefaultOutputChanged {}

/// A running loopback stream. One value, so that closing it releases every COM object it
/// holds at once: a driver switching Bluetooth profiles may not open the device again while
/// an old client is alive.
struct Loopback {
    source: Source,
    event: wasapi::Handle,
    reader: Reader,
    active_id: Option<String>,
}

impl Loopback {
    /// Stop the stream and release the device, before anything opens it again.
    fn close(self) {
        let _ = self.source.client.stop_stream();
    }
}

/// The failure to report when a lost stream could not be opened again. A default that
/// changed is why it was reopened, not what went wrong; any other interruption is the cause,
/// and may have a sentence of its own (a disconnected output).
fn recovery_failure(interruption: anyhow::Error, reopening: anyhow::Error) -> anyhow::Error {
    if interruption.is::<DefaultOutputChanged>() {
        reopening
    } else {
        interruption
    }
}

fn open_loopback(device_id: Option<&str>, capture: &SystemCapture) -> Result<Loopback> {
    let mut source = match capture {
        SystemCapture::Output => Source::output(device_id.map(str::to_owned))?,
        SystemCapture::Application { process } => Source::application(process.clone())?,
    };
    let active_id = source.device.as_ref().and_then(|d| d.get_id().ok());
    let (event, reader) = start(&mut source.client, &source.format)?;
    Ok(Loopback {
        source,
        event,
        reader,
        active_id,
    })
}

pub fn run(
    device_id: Option<&str>,
    capture: &SystemCapture,
    target_rate: u32,
    level_tx: &Sender<AudioLevel>,
    chunk_tx: &crate::audio::sink::AudioSink,
    cancel: &CancellationToken,
) -> Result<()> {
    // COM must be initialised on the capture thread, and left only after every COM
    // object below is released.
    let _apartment = Apartment::mta().context("failed to initialise COM (MTA)")?;

    let follow_default = matches!(capture, SystemCapture::Output) && device_id.is_none();
    let mut active = open_loopback(device_id, capture)?;

    loop {
        let mut state = CaptureState::new(
            Origin::System,
            active.reader.rate,
            target_rate,
            level_tx.clone(),
            chunk_tx.clone(),
        );
        // The loop wakes on every device period (~100 Hz); the endpoint's state only needs
        // asking when Windows reports a change, or once a second in case it did not.
        let mut presence = PresenceCheck::new(Duration::from_secs(1));

        let loop_error: Option<anyhow::Error> = loop {
            if cancel.is_cancelled() {
                break None;
            }
            if let Err(error) = ensure_present(
                active.source.device.as_ref(),
                active.active_id.as_deref(),
                follow_default,
                active.source.process.as_ref(),
                &mut presence,
            ) {
                break Some(error);
            }
            if let Err(error) = active.reader.drain(&mut state) {
                break Some(error);
            }

            // Wake on the audio event; short timeout keeps cancellation responsive.
            if active.event.wait_for_event(100).is_err() {
                // Timeout — loop and re-check cancellation.
            }
        };

        active.close();
        drop(state);

        let Some(error) = loop_error else {
            tracing::info!("WASAPI loopback capture stopped");
            return Ok(());
        };
        if cancel.is_cancelled() {
            tracing::info!("WASAPI loopback capture stopped");
            return Ok(());
        }
        // Application exit is never widened or retried.
        if matches!(capture, SystemCapture::Application { .. }) {
            return Err(error);
        }

        if error.is::<DefaultOutputChanged>() {
            tracing::info!("default audio output changed; rebinding WASAPI loopback");
            match open_loopback(device_id, capture) {
                Ok(reopened) => {
                    active = reopened;
                    continue;
                }
                Err(reopen_err) => {
                    tracing::warn!(
                        "immediate rebind to new default output failed ({reopen_err:#}); retrying"
                    );
                }
            }
        } else {
            tracing::warn!("WASAPI loopback interrupted ({error:#}); attempting recovery");
        }

        match reopen_with_backoff(cancel, REOPEN_DELAYS, || open_loopback(device_id, capture)) {
            Ok(Some(reopened)) => {
                tracing::info!("WASAPI loopback recovered");
                active = reopened;
            }
            Ok(None) => {
                tracing::info!("WASAPI loopback stopped during recovery");
                return Ok(());
            }
            Err(reopening) => return Err(recovery_failure(error, reopening)),
        }
    }
}

/// How much audio the endpoint buffer holds, in 100 ns units: 200 ms. It used to be the
/// device's minimum period, a few milliseconds, so a capture thread that woke one period
/// late (starved by local Whisper's busy workers, say) found the buffer already full and
/// lost what came next. 200 ms rides out a long stall; the event still fires every period,
/// so it adds no latency.
const BUFFER_DURATION_HNS: i64 = 2_000_000;

/// The most packets one wake reads before looking at cancellation again. A buffer of
/// `BUFFER_DURATION_HNS` holds about twenty 10 ms packets, so this only bounds a device
/// that never stops reporting one.
const MAX_PACKETS_PER_WAKE: usize = 64;

/// What loopback captures, and the client and format it opens with.
struct Source {
    /// The output endpoint, watched for removal. `None` when capturing an application.
    device: Option<wasapi::Device>,
    /// The captured application, watched for exit. `None` when capturing an output.
    process: Option<ProcessGuard>,
    client: wasapi::AudioClient,
    format: WaveFormat,
}

impl Source {
    /// The mix of every application playing to the selected output, or the default one.
    fn output(device_id: Option<String>) -> Result<Self> {
        let enumerator = DeviceEnumerator::new().ctx("failed to create device enumerator")?;
        let device = match device_id {
            // An id Windows no longer knows is an output that has gone: the operator
            // gets the sentence for that, as when it goes mid-session, and the log keeps
            // what Windows said.
            Some(id) => enumerator.get_device(&id).map_err(|error| {
                tracing::warn!(%error, "selected output device unavailable");
                crate::audio::CaptureLost::OutputDisconnected
            })?,
            None => enumerator
                .get_default_device(Direction::Render)
                .ctx("no default render device")?,
        };
        anyhow::ensure!(
            device.get_direction() == Direction::Render,
            "selected device is not an output endpoint"
        );
        let client = device
            .get_iaudioclient()
            .ctx("failed to get IAudioClient")?;
        let format = client.get_mixformat().ctx("failed to get mix format")?;
        Ok(Self {
            device: Some(device),
            process: None,
            client,
            format,
        })
    }

    /// One application's output, through a process loopback client.
    fn application(process: Option<ProcessIdentity>) -> Result<Self> {
        let identity = process.context("select an application before starting capture")?;
        let guard = ProcessGuard::selected(&identity)?;
        let client = wasapi::AudioClient::new_application_loopback_client(identity.pid, true)
            .ctx("failed to capture selected application")?;
        // Process clients have no device mix format.
        let format = WaveFormat::new(32, 32, SampleType::Float, 48000, 2, None);
        Ok(Self {
            device: None,
            process: Some(guard),
            client,
            format,
        })
    }
}

/// Log the stream's format, then initialise `client` for event-driven shared capture and
/// start it. Returns the event that signals each period and the reader for its packets.
fn start(
    client: &mut wasapi::AudioClient,
    format: &WaveFormat,
) -> Result<(wasapi::Handle, Reader)> {
    let in_rate = format.get_samplespersec();
    let channels = usize::from(format.get_nchannels());
    let bits = format.get_bitspersample();
    let sample_type = format.get_subformat().unwrap_or(SampleType::Float);

    tracing::info!(
        in_rate,
        channels,
        bits,
        ?sample_type,
        "starting WASAPI loopback capture"
    );

    // Refused here, once, as a system-capture failure: decoded, it would only ever be
    // silence while the source reported Running.
    anyhow::ensure!(
        super::decodes_samples(matches!(sample_type, SampleType::Float), bits),
        "unsupported loopback sample format: {sample_type:?}/{bits}-bit"
    );

    // Loopback = render endpoint opened for capture.
    let mode = StreamMode::EventsShared {
        autoconvert: true,
        buffer_duration_hns: BUFFER_DURATION_HNS,
    };
    client
        .initialize_client(format, Direction::Capture, mode, None)
        .ctx("failed to initialise loopback client")?;

    let event = client
        .set_get_eventhandle()
        .ctx("failed to set event handle")?;
    let capture = client
        .get_audiocaptureclient()
        .ctx("failed to get capture client")?;

    client
        .start_stream()
        .ctx("failed to start loopback stream")?;

    let reader = Reader {
        capture,
        rate: in_rate,
        channels,
        bits,
        sample_type,
        raw: VecDeque::new(),
        frame: Vec::new(),
        discontinuities: Discontinuities::default(),
    };
    Ok((event, reader))
}

/// Fail once what is being captured has gone, or signal [`DefaultOutputChanged`] when
/// capturing the system default (`follow_default`) and Windows switched the default render
/// endpoint (for example when Bluetooth headphones connect mid-meeting). An explicitly
/// chosen output stays pinned to that endpoint.
fn ensure_present(
    device: Option<&wasapi::Device>,
    active_id: Option<&str>,
    follow_default: bool,
    process: Option<&ProcessGuard>,
    presence: &mut PresenceCheck,
) -> Result<()> {
    if presence.due() {
        if follow_default
            && let Some(active) = active_id
            && let Ok(enumerator) = DeviceEnumerator::new()
            && let Ok(default) = enumerator.get_default_device(Direction::Render)
            && let Ok(default_id) = default.get_id()
            && default_id != active
        {
            return Err(anyhow::Error::new(DefaultOutputChanged));
        }
        anyhow::ensure!(
            device.is_none_or(|d| matches!(d.get_state(), Ok(wasapi::DeviceState::Active))),
            crate::audio::CaptureLost::OutputDisconnected
        );
    }
    anyhow::ensure!(
        process.is_none_or(ProcessGuard::running),
        crate::audio::CaptureLost::ApplicationClosed
    );
    Ok(())
}

/// The capture side of a started stream, with the layout of its samples and buffers
/// reused across wakes.
struct Reader {
    capture: wasapi::AudioCaptureClient,
    rate: u32,
    channels: usize,
    bits: u16,
    sample_type: SampleType,
    raw: VecDeque<u8>,
    frame: Vec<f32>,
    discontinuities: Discontinuities,
}

impl Reader {
    /// Decode every packet the endpoint holds and feed each to `state`.
    /// `read_from_device_to_deque` reads one packet per call, so reading once per wake
    /// fell behind for good after any wake that came late: the backlog never cleared and
    /// the buffer overflowed. So this reads until `get_next_packet_size` reports none.
    fn drain(&mut self, state: &mut CaptureState) -> Result<()> {
        for _ in 0..MAX_PACKETS_PER_WAKE {
            let waiting = self
                .capture
                .get_next_packet_size()
                .ctx("failed to query loopback packet size")?;
            // `None` only in exclusive mode, which loopback never opens.
            if waiting.unwrap_or(0) == 0 {
                break;
            }
            let info = self
                .capture
                .read_from_device_to_deque(&mut self.raw)
                .ctx("failed to read loopback buffer")?;
            if info.flags.data_discontinuity
                && let Some(earlier) = self.discontinuities.note(Instant::now())
            {
                tracing::warn!(
                    "loopback capture lost audio (data discontinuity; {earlier} more \
                     since the last report)"
                );
            }
            self.forward_packet(info.flags.silent, state);
        }
        Ok(())
    }

    /// Decode the packet just read into `raw` and feed it to `state`.
    fn forward_packet(&mut self, silent: bool, state: &mut CaptureState) {
        if self.raw.is_empty() {
            return;
        }
        zero_if_silent(&mut self.raw, silent);
        self.frame.clear();
        decode_interleaved(&mut self.raw, self.sample_type, self.bits, &mut self.frame);
        self.raw.clear();
        state.push_samples(&self.frame, self.channels);
    }
}

/// A packet flagged `AUDCLNT_BUFFERFLAGS_SILENT` is to be read as silence whatever its
/// buffer holds: Windows does not promise to have written the samples. All-zero bytes are
/// silence in every format `decode_interleaved` reads, the float one included.
fn zero_if_silent(raw: &mut VecDeque<u8>, silent: bool) {
    if silent {
        raw.iter_mut().for_each(|byte| *byte = 0);
    }
}

/// How often a data discontinuity is reported. One means audio was lost, which matters
/// when someone asks why the captions skipped; a starved thread can produce one per
/// packet, which would bury everything else in the log.
const DISCONTINUITY_REPORT_INTERVAL: Duration = Duration::from_secs(10);

/// Rate-limits the discontinuity report.
#[derive(Debug, Default)]
struct Discontinuities {
    last_report: Option<Instant>,
    /// Seen since the last report, and not reported yet.
    unreported: u32,
}

impl Discontinuities {
    /// Record one at `now`. When it is time to report, how many came between the last
    /// report and this one (zero for the first).
    fn note(&mut self, now: Instant) -> Option<u32> {
        let due = self.last_report.is_none_or(|last| {
            now.saturating_duration_since(last) >= DISCONTINUITY_REPORT_INTERVAL
        });
        if !due {
            self.unreported = self.unreported.saturating_add(1);
            return None;
        }
        self.last_report = Some(now);
        Some(std::mem::take(&mut self.unreported))
    }
}

/// Decode raw interleaved endpoint bytes into f32 samples in [-1, 1].
/// `make_contiguous` rotates the deque in place instead of copying it out. Reads the
/// layouts `decodes_samples` accepts; `start` refuses any other.
fn decode_interleaved(bytes: &mut VecDeque<u8>, ty: SampleType, bits: u16, out: &mut Vec<f32>) {
    let buf: &[u8] = bytes.make_contiguous();
    match (ty, bits) {
        (SampleType::Float, 32) => {
            for c in buf.as_chunks::<4>().0 {
                out.push(f32::from_le_bytes(*c));
            }
        }
        (SampleType::Int, 16) => {
            for c in buf.as_chunks::<2>().0 {
                out.push(f32::from(i16::from_le_bytes(*c)) / 32768.0);
            }
        }
        (SampleType::Int, 32) => {
            for c in buf.as_chunks::<4>().0 {
                let v = i32::from_le_bytes(*c);
                out.push(v as f32 / 2_147_483_648.0);
            }
        }
        (_, b) => {
            // Unreachable after `start`'s check: silence of the right length rather than a
            // panic, and no log line, as this would run a hundred times a second.
            let bytes_per = (b / 8).max(1) as usize;
            for _ in 0..(buf.len() / bytes_per) {
                out.push(0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(bytes: &[u8], ty: SampleType, bits: u16) -> Vec<f32> {
        let mut raw: VecDeque<u8> = bytes.iter().copied().collect();
        let mut out = Vec::new();
        decode_interleaved(&mut raw, ty, bits, &mut out);
        out
    }

    fn bytes<const N: usize>(samples: impl IntoIterator<Item = [u8; N]>) -> Vec<u8> {
        samples.into_iter().flatten().collect()
    }

    /// #372: after a default switch, the error to show is why the new output would not open;
    /// a disconnected output keeps its own sentence.
    #[test]
    fn a_failed_recovery_reports_what_went_wrong() {
        let reopening = || anyhow::anyhow!("failed to initialise loopback client");
        let failure = recovery_failure(anyhow::Error::new(DefaultOutputChanged), reopening());
        assert_eq!(failure.to_string(), reopening().to_string());
        let lost = anyhow::Error::new(crate::audio::CaptureLost::OutputDisconnected);
        let failure = recovery_failure(lost, reopening());
        assert!(failure.is::<crate::audio::CaptureLost>());
    }

    #[test]
    fn float_samples_are_read_as_they_are() {
        let input = [0.0_f32, 0.5, -1.0, 1.0, -0.25];
        let raw = bytes(input.map(f32::to_le_bytes));
        assert_eq!(decode(&raw, SampleType::Float, 32), input);
    }

    #[test]
    fn integer_samples_are_scaled_into_the_unit_range() {
        for (raw, bits, expected) in [
            (
                bytes([0_i16, 16384, -32768, 32767].map(i16::to_le_bytes)),
                16,
                vec![0.0, 0.5, -1.0, 32767.0 / 32768.0],
            ),
            (
                bytes([0_i32, 1 << 30, i32::MIN].map(i32::to_le_bytes)),
                32,
                vec![0.0, 0.5, -1.0],
            ),
        ] {
            assert_eq!(decode(&raw, SampleType::Int, bits), expected, "{bits}-bit");
        }
        // The largest i32 is not quite 1.0, but f32 cannot tell.
        let top = decode(&i32::MAX.to_le_bytes(), SampleType::Int, 32);
        assert!((top[0] - 1.0).abs() < 1e-6, "{top:?}");
    }

    /// A trailing partial sample is dropped rather than read past.
    #[test]
    fn a_partial_sample_is_left_out() {
        let mut raw = bytes([0.5_f32].map(f32::to_le_bytes));
        raw.extend([1, 2]);
        assert_eq!(decode(&raw, SampleType::Float, 32), [0.5]);
        assert_eq!(decode(&[0, 64, 7], SampleType::Int, 16), [0.5]);
    }

    /// An unexpected format gives silence of the right length, never a panic.
    #[test]
    fn an_unknown_format_decodes_to_silence_of_the_same_length() {
        for (ty, bits, len, samples) in [
            (SampleType::Int, 24, 12, 4),
            (SampleType::Float, 64, 16, 2),
            (SampleType::Int, 8, 5, 5),
            // A zero bit depth counts as one byte per sample rather than dividing by zero.
            (SampleType::Int, 0, 3, 3),
        ] {
            // `start` refuses every one of these before a packet is read.
            assert!(!super::super::decodes_samples(
                matches!(ty, SampleType::Float),
                bits
            ));
            assert_eq!(
                decode(&vec![0x7f; len], ty, bits),
                vec![0.0; samples],
                "{ty:?}/{bits}"
            );
        }
    }

    #[test]
    fn a_silent_packet_is_zeroed_whatever_its_buffer_holds() {
        let loud = bytes([1.0_f32, -1.0].map(f32::to_le_bytes));
        let mut raw: VecDeque<u8> = loud.iter().copied().collect();
        zero_if_silent(&mut raw, true);
        assert_eq!(raw.len(), loud.len(), "the packet keeps its length");
        let mut out = Vec::new();
        decode_interleaved(&mut raw, SampleType::Float, 32, &mut out);
        assert_eq!(out, [0.0, 0.0]);

        // A packet that is not flagged is left alone.
        let mut raw: VecDeque<u8> = loud.iter().copied().collect();
        zero_if_silent(&mut raw, false);
        assert_eq!(raw.iter().copied().collect::<Vec<_>>(), loud);
    }

    #[test]
    fn discontinuities_are_reported_at_most_once_per_interval_with_a_count() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut seen = Discontinuities::default();
        // The first is reported at once.
        assert_eq!(seen.note(at(0)), Some(0));
        // A starved thread's burst is counted, not logged.
        for ms in [10, 20, 30, 9_999] {
            assert_eq!(seen.note(at(ms)), None);
        }
        // The next report carries the count, which then starts again.
        assert_eq!(seen.note(at(10_000)), Some(4));
        assert_eq!(seen.note(at(10_001)), None);
        assert_eq!(seen.note(at(25_000)), Some(1));
    }
}
