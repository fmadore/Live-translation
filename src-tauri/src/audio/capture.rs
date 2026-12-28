//! Microphone capture via cpal. Cross-platform; this is the presenter-at-the-laptop path.
//!
//! The cpal stream callback runs on its own thread and is `!Send`, so `run_microphone`
//! is designed to be invoked inside a dedicated `std::thread`: it builds the stream,
//! starts it, then parks until cancelled, keeping the stream alive for its lifetime.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, I24, Sample, SampleFormat, SizedSample, U24};
use tokio::sync::mpsc::{Sender, error::TrySendError};
use tokio_util::sync::CancellationToken;

use super::devices::park_while_present;
use super::host;
use super::resample::{Resampler, downmix_to_mono, f32_to_pcm16_le, f64_to_f32};
use super::supervisor::{Rebind, Supervisor};
use super::{AudioChunk, chunk_samples};
use crate::types::{AudioDevice, AudioLevel, Origin};

/// How often the microphone re-enumerates inputs when Windows has reported no change. A
/// device change triggers the check at once; this only covers a watcher that failed.
const MIC_PRESENCE_FALLBACK: Duration = Duration::from_secs(5);

/// Distinguish a stream that failed while running from a device that could not open.
#[derive(Debug)]
pub struct MicrophoneRuntimeError(pub cpal::Error);

impl std::fmt::Display for MicrophoneRuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "microphone stream error: {}", self.0)
    }
}

impl std::error::Error for MicrophoneRuntimeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

fn handle_stream_error(
    error: cpal::Error,
    describe: fn(cpal::Error) -> anyhow::Error,
    errors: &std::sync::mpsc::SyncSender<anyhow::Error>,
    cancel: &CancellationToken,
) {
    // CPAL continues delivering buffers after an xrun or denied realtime priority.
    // These are quality notifications, not a disconnected or invalid stream.
    if matches!(
        error.kind(),
        cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied
    ) {
        return;
    }
    let _ = errors.try_send(describe(error));
    cancel.cancel();
}

/// Enumerate available input devices for the operator UI.
pub fn list_input_devices() -> Result<Vec<AudioDevice>> {
    host::ask(input_devices)
}

fn input_devices(host: &cpal::Host) -> Result<Vec<AudioDevice>> {
    let default_id = host
        .default_input_device()
        .and_then(|device| device.id().ok());

    let mut out = Vec::new();
    {
        let devices = host
            .input_devices()
            .context("failed to enumerate microphones")?;
        for device in devices {
            let name = device.to_string();
            if let Ok(id) = device.id()
                && !super::hidden_input(&id)
            {
                let is_default = Some(&id) == default_id.as_ref();
                out.push(AudioDevice {
                    id: id.to_string(),
                    name,
                    is_default,
                });
            }
        }
    }
    Ok(out)
}

/// The microphone to open: the one called `name`, or the system's default. With the default comes
/// its id as the host gave it, to tell later whether it has changed. That can differ from the
/// device opened: a default the host names but does not list (ALSA's virtual `default`) is
/// replaced by the first microphone it does.
fn pick_device(
    host: &cpal::Host,
    name: Option<&str>,
) -> Result<(cpal::Device, Option<cpal::DeviceId>)> {
    // With no input at all, macOS still names a default input device, one that cannot be
    // opened ('!obj'); its error would send the operator to the privacy settings. Say what is
    // actually wrong instead.
    let mut inputs: Vec<cpal::Device> = host
        .input_devices()
        .context("failed to enumerate input devices")?
        .filter(|device| !device.id().is_ok_and(|id| super::hidden_input(&id)))
        .collect();
    if inputs.is_empty() {
        return Err(super::CaptureLost::NoMicrophone.into());
    }
    match name {
        Some(wanted) => inputs
            .into_iter()
            .find(|device| {
                device.id().is_ok_and(|id| id.to_string() == wanted) || device.to_string() == wanted
            })
            .map(|device| (device, None))
            .ok_or_else(|| anyhow!("microphone '{}' not found", wanted)),
        None => {
            // Resolve the default input to its concrete device from `input_devices()`. On
            // Windows, cpal 0.18's `default_input_device()` returns a virtual default handle
            // backed by `ActivateAudioInterfaceAsync`, which clashes with cpal's STA COM
            // apartment (`RPC_E_CHANGED_MODE` / -2147417850) — especially when Bluetooth
            // headphones connect mid-meeting. A concrete device activates `IMMDevice` directly.
            let default_id = current_default_input_id(host);
            let index = default_id
                .as_ref()
                .and_then(|id| {
                    inputs
                        .iter()
                        .position(|device| device.id().ok().as_ref() == Some(id))
                })
                // There is at least one: an empty list was refused above.
                .unwrap_or(0);
            Ok((inputs.swap_remove(index), default_id))
        }
    }
}

/// The current non-hidden default input device id, if the host names one.
fn current_default_input_id(host: &cpal::Host) -> Option<cpal::DeviceId> {
    host.default_input_device()
        .and_then(|device| device.id().ok())
        .filter(|id| !super::hidden_input(id))
}

/// A running stream, and how it says that it has failed: the microphone's, and on Linux an
/// output's monitor.
pub(super) struct RunningStream {
    /// Only kept, and dropped to end it: cpal's, or on Linux a recording of the sound server's.
    stream: Box<dyn std::any::Any>,
    /// Fires with the session's token, or when this stream fails: a child of the session's, so
    /// that a failed stream ends its own wait and can be opened again, not the whole source.
    pub(super) cancel: CancellationToken,
    errors: std::sync::mpsc::Receiver<anyhow::Error>,
}

impl RunningStream {
    /// Open and start `device`. `describe` words an error the stream reports later.
    pub(super) fn start(
        device: &cpal::Device,
        config: cpal::SupportedStreamConfig,
        state: CaptureState,
        cancel: &CancellationToken,
        describe: fn(cpal::Error) -> anyhow::Error,
    ) -> Result<Self> {
        let origin = state.origin_name();
        let cancel = cancel.child_token();
        let callback_cancel = cancel.clone();
        let (error_tx, errors) = std::sync::mpsc::sync_channel(1);
        let err_fn = move |e: cpal::Error| {
            // The owner decides whether this is a session or a preflight failure. Never
            // emit UI events from a device callback, and never block the callback on reporting.
            handle_stream_error(e, describe, &error_tx, &callback_cancel);
        };
        #[cfg(target_os = "linux")]
        if let Some(source) = super::pulse::source_of(device) {
            return Ok(Self {
                stream: Box::new(record(&source, config.sample_rate(), state, err_fn)?),
                cancel,
                errors,
            });
        }
        let stream = open_stream(device, config, state, err_fn)?;
        stream
            .play()
            .with_context(|| format!("failed to start {origin} capture"))?;
        let stream = Box::new(stream);
        Ok(Self {
            stream,
            cancel,
            errors,
        })
    }

    /// Release the stream once the wait on it is over, and say how it ended: by the error it
    /// reported itself, if any, otherwise as the wait did.
    pub(super) fn close(self, waited: Result<()>) -> Result<()> {
        drop(self.stream);
        match self.errors.try_recv() {
            Ok(error) => Err(error),
            Err(_) => waited,
        }
    }
}

struct OpenedMicrophone {
    running: RunningStream,
    device: cpal::Device,
    /// The system's default as it was when this stream opened; see [`pick_device`].
    default_id: Option<cpal::DeviceId>,
}

fn open_microphone(
    device_name: Option<&str>,
    target_rate: u32,
    level_tx: Sender<AudioLevel>,
    chunk_tx: super::sink::AudioSink,
    cancel: &CancellationToken,
) -> Result<OpenedMicrophone> {
    let wanted = device_name.map(str::to_owned);
    let (device, default_id) = host::ask(move |host| pick_device(host, wanted.as_deref()))?;
    let config = device
        .default_input_config()
        .context("failed to read default input config")?;

    // Per-stream state captured by the callback.
    let state = CaptureState::new(
        Origin::Microphone,
        config.sample_rate(),
        target_rate,
        level_tx,
        chunk_tx,
    );
    let running = RunningStream::start(&device, config, state, cancel, |error| {
        anyhow::Error::new(MicrophoneRuntimeError(error))
    })?;
    Ok(OpenedMicrophone {
        running,
        device,
        default_id,
    })
}

/// Capture from the microphone until `cancel` fires. Blocks the calling thread.
///
/// Startup and runtime failures return to the owner. Once a stream has opened, a mid-session
/// default-device switch (when using the system default) or a transient device reset (such as
/// connecting Bluetooth headphones) rebinds in place without interrupting the session or the
/// other audio source.
#[expect(
    clippy::needless_pass_by_value,
    reason = "capture entry point owns the session senders so dropping them closes the stream"
)]
pub fn run_microphone(
    device_name: Option<&str>,
    target_rate: u32,
    level_tx: Sender<AudioLevel>,
    chunk_tx: super::sink::AudioSink,
    cancel: &CancellationToken,
) -> Result<()> {
    let follow_default = device_name.is_none();
    Supervisor::new("microphone capture", cancel, true).run(
        || {
            open_microphone(
                device_name,
                target_rate,
                level_tx.clone(),
                chunk_tx.clone(),
                cancel,
            )
        },
        |OpenedMicrophone {
             running,
             device,
             default_id,
         }| {
            let followed = follow_default.then_some(default_id.as_ref());
            let waited = wait_while_present(&device, followed, &running.cancel);
            // The stream goes before the device, so that WASAPI releases the audio client before
            // the device handle.
            running.close(waited)
        },
        recovery_failure,
    )
}

/// What to report when the microphone could not be opened again.
fn recovery_failure(
    interruption: Option<anyhow::Error>,
    reopening: anyhow::Error,
) -> anyhow::Error {
    // If every microphone is gone, report that directly; otherwise keep a runtime error type so
    // the UI shows the stream sentence rather than blaming Windows microphone privacy settings.
    if reopening.chain().any(|e| e.is::<super::CaptureLost>()) {
        return reopening;
    }
    let at_runtime =
        |error: &anyhow::Error| error.chain().any(|e| e.is::<MicrophoneRuntimeError>());
    if let Some(interruption) = interruption.filter(at_runtime) {
        return interruption;
    }
    // A stream that opened each time and never lasted: its own error.
    if at_runtime(&reopening) {
        return reopening;
    }
    anyhow::Error::new(MicrophoneRuntimeError(cpal::Error::with_message(
        cpal::ErrorKind::DeviceNotAvailable,
        format!("{reopening:#}"),
    )))
}

/// Linux: record one of the sound server's sources at `rate`, feeding all it delivers to `state`.
#[cfg(target_os = "linux")]
fn record(
    source: &str,
    rate: u32,
    mut state: CaptureState,
    err_fn: impl FnOnce(cpal::Error) + Send + 'static,
) -> Result<super::pulse::Recording> {
    let origin = state.origin_name();
    tracing::info!(rate, "starting {origin} capture");
    let deliver = move |samples: &[u8], channels| state.push_bytes(samples, channels);
    super::pulse::Recording::start(source, rate, deliver, err_fn)
        .with_context(|| format!("failed to start {origin} capture"))
}

/// Open `device` in its default format, feeding every buffer it delivers to `state`.
fn open_stream(
    device: &cpal::Device,
    config: cpal::SupportedStreamConfig,
    mut state: CaptureState,
    err_fn: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<cpal::Stream> {
    let sample_format = config.sample_format();
    let channels = usize::from(config.channels());
    tracing::info!(
        rate = config.sample_rate(),
        channels,
        ?sample_format,
        "starting {} capture",
        state.origin_name()
    );
    let config = config.into();

    match sample_format {
        // Already the pipeline's format: no conversion, so no copy through the scratch buffer.
        SampleFormat::F32 => device.build_input_stream(
            config,
            move |data: &[f32], _| state.push_samples(data, channels),
            err_fn,
            None,
        ),
        SampleFormat::I8 => build::<i8>(device, config, state, err_fn),
        SampleFormat::I16 => build::<i16>(device, config, state, err_fn),
        // What cpal reports for a 24-bit WASAPI microphone. cpal shifts each sample down out
        // of its 32-bit container before the callback sees it.
        SampleFormat::I24 => build::<I24>(device, config, state, err_fn),
        SampleFormat::I32 => build::<i32>(device, config, state, err_fn),
        SampleFormat::I64 => build::<i64>(device, config, state, err_fn),
        SampleFormat::U8 => build::<u8>(device, config, state, err_fn),
        SampleFormat::U16 => build::<u16>(device, config, state, err_fn),
        SampleFormat::U24 => build::<U24>(device, config, state, err_fn),
        SampleFormat::U32 => build::<u32>(device, config, state, err_fn),
        SampleFormat::U64 => build::<u64>(device, config, state, err_fn),
        SampleFormat::F64 => build::<f64>(device, config, state, err_fn),
        // DSD is a 1-bit bitstream, not PCM, and the enum is non-exhaustive.
        other => return Err(anyhow!("unsupported sample format: {other:?}")),
    }
    .context("failed to build input stream")
}

/// Whether the system now names another default than the one a stream was opened with. Compared
/// with that, not with the device opened: where the two differ (see [`pick_device`]), the
/// microphone was reopened every few seconds, for ever. No default named is no change.
pub(super) fn default_changed<Id: PartialEq>(opened_with: Option<&Id>, now: Option<&Id>) -> bool {
    now.is_some() && now != opened_with
}

/// Park while the caller's stream runs, until `cancel` fires, `device` disappears, or (when
/// following the default, from `followed`) the operating system switches to another one, which
/// is a [`Rebind`].
fn wait_while_present(
    device: &cpal::Device,
    followed: Option<Option<&cpal::DeviceId>>,
    cancel: &CancellationToken,
) -> Result<()> {
    let pinned_id = device
        .id()
        .context("failed to identify active microphone")?;
    park_while_present(cancel, MIC_PRESENCE_FALLBACK, || {
        let pinned_id = pinned_id.clone();
        let (default_id, available) = host::ask(move |host| {
            let available = host
                .input_devices()
                .context("failed to check microphone availability")
                .map(|mut devices| devices.any(|d| d.id().is_ok_and(|id| id == pinned_id)));
            Ok((current_default_input_id(host), available))
        })?;
        if let Some(opened_with) = followed
            && default_changed(opened_with, default_id.as_ref())
        {
            return Err(Rebind("default microphone changed").into());
        }
        if available? {
            Ok(())
        } else {
            Err(microphone_vanished())
        }
    })
}

/// What the presence check raises when the microphone it pinned has gone. The stream was
/// already running, so this is a runtime failure, typed like the one cpal's error callback
/// reports for the same unplug: whichever notices first, the operator reads the stream
/// sentence, never the start-failure one that points at the privacy settings.
pub(crate) fn microphone_vanished() -> anyhow::Error {
    anyhow::Error::new(MicrophoneRuntimeError(cpal::Error::with_message(
        cpal::ErrorKind::DeviceNotAvailable,
        "selected microphone disconnected or disabled",
    )))
}

/// Open an input stream whose samples need converting to f32. cpal fixes the sample type of
/// the callback's slice at compile time, so each device format needs its own instantiation;
/// the conversion itself is `dasp_sample`'s, which cpal re-exports.
fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut state: CaptureState,
    on_error: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels);
    device.build_input_stream(
        config,
        move |data: &[T], _| state.push_converted(data, channels),
        on_error,
        None,
    )
}

/// Mutable state shared into a cpal callback: resampling, chunk accumulation, level metering.
/// Scratch buffers are retained across callbacks; each completed PCM chunk owns the one
/// small allocation transferred to the async WebSocket pipeline.
pub struct CaptureState {
    origin: Origin,
    level_tx: Sender<AudioLevel>,
    chunk_tx: super::sink::AudioSink,
    resampler: Resampler,
    // Samples in one ~100 ms chunk at the target rate.
    chunk_len: usize,
    conv_buf: Vec<f32>,
    mono_buf: Vec<f32>,
    // Accumulates resampled samples until we have a full ~100 ms chunk. The resampler
    // appends straight into it.
    pending: Vec<f32>,
    pending_start: usize,
    last_level: Instant,
    peak_accum: f32,
    sq_sum: f64,
    sq_count: usize,
}

impl CaptureState {
    pub fn new(
        origin: Origin,
        in_rate: u32,
        target_rate: u32,
        level_tx: Sender<AudioLevel>,
        chunk_tx: super::sink::AudioSink,
    ) -> Self {
        let chunk_len = chunk_samples(target_rate);
        Self {
            origin,
            level_tx,
            chunk_tx,
            resampler: Resampler::new(in_rate, target_rate),
            chunk_len,
            conv_buf: Vec::with_capacity(4096),
            mono_buf: Vec::with_capacity(4096),
            pending: Vec::with_capacity(chunk_len * 2),
            pending_start: 0,
            last_level: Instant::now(),
            peak_accum: 0.0,
            sq_sum: 0.0,
            sq_count: 0,
        }
    }

    /// What the log calls this capture.
    fn origin_name(&self) -> &'static str {
        match self.origin {
            Origin::Microphone => "microphone",
            Origin::System => "system audio",
        }
    }

    /// Feed interleaved samples in a device format other than f32, without allocating: they
    /// are converted into a reused scratch buffer, the format's full scale becoming [-1, 1].
    pub fn push_converted<T>(&mut self, samples: &[T], channels: usize)
    where
        T: Sample,
        f32: FromSample<T>,
    {
        let mut conv = std::mem::take(&mut self.conv_buf);
        conv.clear();
        conv.extend(samples.iter().map(|&s| f32::from_sample(s)));
        self.push_samples(&conv, channels);
        self.conv_buf = conv;
    }

    /// Feed interleaved samples as a sound server sends them: f32, the lowest byte first.
    #[cfg(target_os = "linux")]
    fn push_bytes(&mut self, samples: &[u8], channels: usize) {
        let mut conv = std::mem::take(&mut self.conv_buf);
        conv.clear();
        conv.extend(
            samples
                .as_chunks()
                .0
                .iter()
                .copied()
                .map(f32::from_le_bytes),
        );
        self.push_samples(&conv, channels);
        self.conv_buf = conv;
    }

    /// Feed interleaved f32 samples at the device rate.
    pub fn push_samples(&mut self, interleaved: &[f32], channels: usize) {
        self.mono_buf.clear();
        downmix_to_mono(interleaved, channels, &mut self.mono_buf);

        // Accumulate level stats over the mono signal (pre-resample is fine).
        for &s in &self.mono_buf {
            let a = s.abs();
            if a > self.peak_accum {
                self.peak_accum = a;
            }
            self.sq_sum += f64::from(s) * f64::from(s);
            self.sq_count += 1;
        }
        self.maybe_emit_level();

        // Preflight intentionally has no receiver. Also covers a provider that has
        // ended: continue metering until cancellation without retaining audio samples.
        if self.chunk_tx.is_closed() {
            self.pending.clear();
            self.pending_start = 0;
            return;
        }

        self.resampler.process(&self.mono_buf, &mut self.pending);

        while self.pending.len() - self.pending_start >= self.chunk_len {
            let mut pcm = Vec::with_capacity(self.chunk_len * 2);
            let end = self.pending_start + self.chunk_len;
            f32_to_pcm16_le(&self.pending[self.pending_start..end], &mut pcm);
            self.pending_start = end;
            // Never block the real-time callback. Cloud queues favor current speech;
            // the local sink stops visibly if its independent writer queue overflows.
            if let Err(error) = self.chunk_tx.try_send(AudioChunk { pcm_le: pcm })
                && matches!(error, TrySendError::Closed(_))
            {
                self.pending_start = self.pending.len();
                break;
            }
        }

        // Compact occasionally instead of shifting the whole pending buffer every 100 ms.
        if self.pending_start >= self.chunk_len * 8
            || self.pending_start.saturating_mul(2) >= self.pending.len()
        {
            self.pending.copy_within(self.pending_start.., 0);
            self.pending
                .truncate(self.pending.len() - self.pending_start);
            self.pending_start = 0;
        }
    }

    /// Nothing plays, so nothing is delivered: the meter falls, and would otherwise stay where the
    /// last sound left it.
    #[cfg(target_os = "linux")]
    pub(super) fn push_nothing(&mut self) {
        (self.peak_accum, self.sq_sum, self.sq_count) = (0.0, 0.0, 1);
        self.maybe_emit_level();
    }

    fn maybe_emit_level(&mut self) {
        if self.last_level.elapsed() < Duration::from_millis(50) || self.sq_count == 0 {
            return;
        }
        let rms = f64_to_f32((self.sq_sum / self.sq_count as f64).sqrt());
        // Sent through a channel: the webview IPC hop happens on the emitter task, not here
        // on the real-time audio thread.
        let _ = self.level_tx.try_send(AudioLevel {
            source: self.origin,
            rms,
            peak: self.peak_accum,
            silenced: false,
        });
        self.last_level = Instant::now();
        self.peak_accum = 0.0;
        self.sq_sum = 0.0;
        self.sq_count = 0;
    }
}

impl Drop for CaptureState {
    fn drop(&mut self) {
        if self.chunk_tx.local_spool().is_some() && self.pending_start < self.pending.len() {
            let mut pcm = Vec::new();
            f32_to_pcm16_le(&self.pending[self.pending_start..], &mut pcm);
            let _ = self.chunk_tx.try_send(AudioChunk { pcm_le: pcm });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #372: a default the host names but does not list is compared with itself, not with the
    /// microphone opened in its place, so it is not a change on every look.
    #[test]
    fn only_another_default_counts_as_a_change() {
        assert!(!default_changed(Some(&"default"), Some(&"default")));
        assert!(default_changed(Some(&"default"), Some(&"headset")));
        // None when the stream opened, one now: the operator asked for the default.
        assert!(default_changed(None, Some(&"headset")));
        // None now: the device's own presence says whether the stream can go on.
        assert!(!default_changed(Some(&"headset"), None));
        assert!(!default_changed::<&str>(None, None));
    }

    /// The sentence the operator reads after a recovery that failed: no microphone left, or a
    /// stream that failed, never the start-failure one that points at the privacy settings.
    #[test]
    fn a_microphone_that_does_not_come_back_is_a_stream_failure_or_no_microphone() {
        let kind = |error: &anyhow::Error| {
            error
                .downcast_ref::<MicrophoneRuntimeError>()
                .map(|e| e.0.kind())
        };
        let invalidated = || {
            anyhow::Error::new(MicrophoneRuntimeError(cpal::Error::new(
                cpal::ErrorKind::StreamInvalidated,
            )))
        };
        let gone = recovery_failure(
            Some(invalidated()),
            super::super::CaptureLost::NoMicrophone.into(),
        );
        assert!(gone.is::<super::super::CaptureLost>());
        // The interruption is the cause.
        let lost = recovery_failure(Some(invalidated()), anyhow!("microphone 'USB' not found"));
        assert_eq!(kind(&lost), Some(cpal::ErrorKind::StreamInvalidated));
        // A new default that could not be opened, or a check that failed.
        for interruption in [
            None,
            Some(anyhow!("failed to check microphone availability")),
        ] {
            let reopening = recovery_failure(interruption, anyhow!("access denied"));
            assert_eq!(kind(&reopening), Some(cpal::ErrorKind::DeviceNotAvailable));
            assert!(reopening.to_string().contains("access denied"));
        }
        // One that opened every time and never lasted.
        let flapping = recovery_failure(None, invalidated());
        assert_eq!(kind(&flapping), Some(cpal::ErrorKind::StreamInvalidated));
    }

    #[test]
    fn quality_notifications_keep_capture_alive_but_device_failures_stop_it() {
        let cancel = CancellationToken::new();
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        let describe = |error| anyhow::Error::new(MicrophoneRuntimeError(error));
        for kind in [cpal::ErrorKind::Xrun, cpal::ErrorKind::RealtimeDenied] {
            for _ in 0..100 {
                handle_stream_error(cpal::Error::new(kind), describe, &sender, &cancel);
            }
        }
        assert!(!cancel.is_cancelled());
        assert!(receiver.try_recv().is_err());
        handle_stream_error(
            cpal::Error::new(cpal::ErrorKind::DeviceNotAvailable),
            describe,
            &sender,
            &cancel,
        );
        assert!(cancel.is_cancelled());
        // A second failure must never block the audio callback on the full channel.
        handle_stream_error(
            cpal::Error::new(cpal::ErrorKind::StreamInvalidated),
            describe,
            &sender,
            &cancel,
        );
        assert_eq!(
            receiver
                .try_recv()
                .unwrap()
                .downcast_ref::<MicrophoneRuntimeError>()
                .unwrap()
                .0
                .kind(),
            cpal::ErrorKind::DeviceNotAvailable
        );
    }
    use tokio::sync::mpsc::channel;

    #[test]
    fn sustained_preflight_meters_without_accumulating_audio() {
        let (levels, mut level_rx) = channel(8);
        let (audio, audio_rx) = channel(5);
        drop(audio_rx);
        let mut state = CaptureState::new(Origin::Microphone, 48_000, 16_000, levels, audio.into());
        let samples = vec![0.25; 480];
        for _ in 0..10_000 {
            state.last_level = Instant::now() - Duration::from_millis(100);
            state.push_samples(&samples, 1);
            assert_eq!(level_rx.try_recv().unwrap().rms, 0.25);
            assert!(state.pending.is_empty());
        }
    }

    #[test]
    fn receiver_closing_mid_stream_discards_partial_audio() {
        let (levels, _) = channel(8);
        let (audio, audio_rx) = channel(5);
        let mut state = CaptureState::new(Origin::Microphone, 16_000, 16_000, levels, audio.into());
        state.push_samples(&[0.5; 160], 1);
        assert!(!state.pending.is_empty());
        drop(audio_rx);
        for _ in 0..100 {
            state.push_samples(&[0.5; 1600], 1);
            assert!(state.pending.is_empty());
            assert_eq!(state.pending_start, 0);
        }
    }

    /// A state whose meter and audio receivers are gone: these tests only read `mono_buf`.
    fn detached_state() -> CaptureState {
        let (levels, _) = channel(1);
        let (audio, _) = channel(1);
        CaptureState::new(Origin::Microphone, 16_000, 16_000, levels, audio.into())
    }

    /// The mono signal the stream callback produces from samples in a converted format.
    fn mono_of<T>(interleaved: &[T], channels: usize) -> Vec<f32>
    where
        T: Sample,
        f32: FromSample<T>,
    {
        let mut state = detached_state();
        state.push_converted(interleaved, channels);
        std::mem::take(&mut state.mono_buf)
    }

    /// Stereo frames at negative full scale, positive full scale and the midpoint, then the
    /// two extremes in opposite channels, which downmix to (almost) silence.
    fn extremes<T: Sample>(min: T, max: T) -> [T; 8] {
        let mid = T::EQUILIBRIUM;
        [min, min, max, max, mid, mid, min, max]
    }

    #[test]
    fn signed_24_bit_samples_convert_and_downmix() {
        let min = I24::new(-(1 << 23)).unwrap();
        let max = I24::new((1 << 23) - 1).unwrap();
        assert_eq!(
            mono_of(&extremes(min, max), 2),
            [-1.0, 1.0 - 2f32.powi(-23), 0.0, -(2f32.powi(-24))]
        );
    }

    #[test]
    fn signed_16_bit_samples_convert_and_downmix() {
        assert_eq!(
            mono_of(&extremes(i16::MIN, i16::MAX), 2),
            [-1.0, 1.0 - 2f32.powi(-15), 0.0, -(2f32.powi(-16))]
        );
    }

    #[test]
    fn unsigned_8_bit_samples_convert_around_their_offset_midpoint_and_downmix() {
        assert_eq!(u8::EQUILIBRIUM, 128);
        assert_eq!(
            mono_of(&extremes(u8::MIN, u8::MAX), 2),
            [-1.0, 1.0 - 2f32.powi(-7), 0.0, -(2f32.powi(-8))]
        );
    }

    #[test]
    fn f32_samples_pass_through_unconverted_and_downmix() {
        let mut state = detached_state();
        state.push_samples(&extremes(-1.0, 1.0), 2);
        assert_eq!(state.mono_buf, [-1.0, 1.0, 0.0, 0.0]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn samples_from_a_sound_server_are_read_as_they_were_sent() {
        let mut state = detached_state();
        let sent = extremes(-1.0f32, 1.0);
        state.push_bytes(&sent.map(f32::to_le_bytes).concat(), 2);
        assert_eq!(state.mono_buf, [-1.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn every_other_accepted_format_spans_full_scale() {
        fn spans<T>(min: T, max: T)
        where
            T: Sample + std::fmt::Debug,
            f32: FromSample<T>,
        {
            let mono = mono_of(&[min, T::EQUILIBRIUM, max], 1);
            assert_eq!(mono[..2], [-1.0, 0.0], "{min:?}");
            // 8-bit is the coarsest format: one step below full scale is 127/128.
            assert!((1.0 - 2f32.powi(-7)..=1.0).contains(&mono[2]), "{max:?}");
        }
        spans(i8::MIN, i8::MAX);
        spans(i32::MIN, i32::MAX);
        spans(i64::MIN, i64::MAX);
        spans(u16::MIN, u16::MAX);
        spans(U24::new(0).unwrap(), U24::new((1 << 24) - 1).unwrap());
        spans(u32::MIN, u32::MAX);
        spans(u64::MIN, u64::MAX);
        spans(-1.0_f64, 1.0_f64);
    }
    #[test]
    fn downmix_averages_every_channel_of_a_frame() {
        let quad = [i16::MIN, 0, 0, 0, i16::MAX, i16::MAX, i16::MAX, i16::MAX];
        assert_eq!(mono_of(&quad, 4), [-0.25, 1.0 - 2f32.powi(-15)]);
    }

    /// Regression test for cpal 0.18's `RPC_E_CHANGED_MODE` (-2147417850) on Windows: resolving
    /// the default input to its concrete `IMMDevice` lets `default_input_config()` succeed even
    /// when the thread is already initialized in COM STA.
    #[cfg(windows)]
    #[test]
    fn default_microphone_config_never_fails_with_rpc_e_changed_mode_on_sta_thread() {
        std::thread::spawn(|| {
            let _ = wasapi::initialize_sta();
            match host::ask(|host| pick_device(host, None)) {
                Ok((device, _)) => {
                    if let Err(err) = device.default_input_config() {
                        let msg = err.to_string();
                        assert!(
                            !msg.contains("-2147417850") && !msg.contains("0x80010106"),
                            "concrete default input hit RPC_E_CHANGED_MODE: {msg}"
                        );
                    }
                }
                // Headless CI runners may have no microphone attached.
                Err(err) if err.is::<crate::audio::CaptureLost>() => {}
                Err(err) => panic!("unexpected pick_device error: {err:#}"),
            }
            // SAFETY: balances `initialize_sta` if it succeeded; no COM objects outlive this.
            unsafe { wasapi::deinitialize() };
        })
        .join()
        .unwrap();
    }
}
