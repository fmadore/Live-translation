//! A recording on this computer, captioned by a local engine as if it were being played.
//!
//! [`Reader`] takes the sound out of an audio or video file: one channel at 16 kHz, in the
//! 100 ms pieces a capture delivers, each with its place in the file. The file may come from
//! anyone, so everything that takes it apart is Rust: Symphonia, and ropus for Opus, which
//! Symphonia unpacks without decoding. A panic in either ends the source as one in a device's
//! thread does.
//!
//! [`RecordingFile::play`] hands those pieces to the engine as fast as it transcribes them and only
//! a little ahead of it ([`AudioSink::feed`]), so Stop has little left to finish.

use std::collections::VecDeque;
use std::fs::File;
use std::io::ErrorKind;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::Result;
use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::audio::well_known::{CODEC_ID_AAC, CODEC_ID_OPUS};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::packet::Packet;
use symphonia::core::units::{Time, TimeBase};
use tokio_util::sync::CancellationToken;

use super::chunk_samples;
use super::resample::{Resampler, downmix_to_mono, f32_to_pcm16_le};
use super::sink::AudioSink;
use crate::errors::{AppError, id};
use crate::sync::lock;
use crate::types::Recording;
use crate::whisper::spool::TimedChunk;

/// What the local engines take.
const RATE: u32 = 16_000;
const SAMPLES_PER_MS: u64 = RATE as u64 / 1000;
/// A packet that starts this much later than the sound before it ends follows a hole in the
/// recording. Less is rounding, or a packet that could not be decoded.
const GAP_MS: u64 = 250;
/// The sample rates a recording can have: from the lowest that still carries speech to the highest
/// recorders have. Another is damage, or made to bring the reader down: at 0 Hz, one sample of the
/// recording would fill the memory.
const RATES: RangeInclusive<u32> = 4_000..=384_000;
/// A thousand hours, longer than any recording: a time beyond it is damage, also in a file that
/// does not say how long it is.
const LONGEST_MS: u64 = 1000 * 60 * 60 * 1000;
/// The longest packet Opus has.
const OPUS_PACKET_MS: usize = 120;
/// How long to spend counting a recording whose length its file does not give.
const COUNTING: Duration = Duration::from_millis(1500);

/// The kinds of file the Open dialog offers. What a file holds decides whether it can be read:
/// this only keeps the ones that cannot out of the way.
const EXTENSIONS: [&str; 20] = [
    "mp3", "m4a", "m4b", "aac", "wav", "flac", "ogg", "oga", "opus", "aif", "aiff", "caf", "mka",
    "mp4", "m4v", "mov", "mkv", "webm", "weba", "3gp",
];

/// Why a recording cannot be captioned, or not any further.
#[derive(Debug)]
pub enum RecordingError {
    /// The file cannot be opened.
    Open(std::io::Error),
    /// Nothing here reads what it holds.
    Unsupported(String),
    /// It holds no sound: a silent film, or a file cut off before any.
    Silent,
    /// It was being read and could not be any further.
    Read(String),
}

impl std::fmt::Display for RecordingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Open(error) => write!(f, "could not open the recording: {error}"),
            Self::Unsupported(what) => write!(f, "cannot read this kind of recording: {what}"),
            Self::Silent => f.write_str("the recording has no sound"),
            Self::Read(error) => write!(f, "could not read on: {error}"),
        }
    }
}

impl std::error::Error for RecordingError {}

impl From<&RecordingError> for AppError {
    fn from(error: &RecordingError) -> Self {
        match error {
            RecordingError::Open(error) => Self::with(id::RECORDING_OPEN, error),
            RecordingError::Unsupported(what) => Self::with(id::RECORDING_FORMAT, what),
            RecordingError::Silent => Self::complete(id::RECORDING_SILENT),
            RecordingError::Read(error) => Self::with(id::RECORDING_READ, error),
        }
    }
}

/// A recording the operator chose: where it is, and what the interface knows of it.
#[derive(Debug, Clone)]
pub struct RecordingFile {
    path: PathBuf,
    shown: Recording,
}

/// The recording chosen last, the only file a session reads.
#[derive(Default)]
pub struct ChosenRecording(Mutex<Option<RecordingFile>>);

impl ChosenRecording {
    pub fn set(&self, file: RecordingFile) -> Recording {
        let shown = file.shown.clone();
        *lock(&self.0) = Some(file);
        shown
    }

    /// The file the interface means by `recording`, if it is still the one chosen last.
    pub fn get(&self, recording: &Recording) -> Option<RecordingFile> {
        lock(&self.0)
            .clone()
            .filter(|file| file.shown == *recording)
    }
}

impl RecordingFile {
    /// Look into a file: whether its sound can be decoded, and how long it is.
    pub fn open(path: PathBuf) -> Result<Self, RecordingError> {
        let mut reader = Reader::open(&path)?;
        reader.next()?.ok_or(RecordingError::Silent)?;
        let shown = Recording {
            name: path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            duration_ms: reader.duration_ms.or_else(|| reader.count()),
        };
        Ok(Self { path, shown })
    }

    /// Hand the recording to a local engine until its end, or until the session takes no more.
    pub fn play(&self, sink: &AudioSink, cancel: &CancellationToken) -> Result<()> {
        let mut reader = Reader::open(&self.path)?;
        while !cancel.is_cancelled()
            && let Some(piece) = reader.next()?
            && sink.feed(piece)
        {}
        if reader.damaged > 0 {
            tracing::warn!("left out {} damaged packets of a recording", reader.damaged);
        }
        Ok(())
    }
}

/// Ask for a recording and look into it. `None` when the dialog is cancelled. `kind` names what
/// the dialog lists, in the language of the interface.
pub fn choose(
    window: tauri::WebviewWindow,
    kind: String,
) -> Result<Option<RecordingFile>, AppError> {
    // On a thread of its own, as the Save dialog is (`export`). It also keeps a panic over a
    // damaged file from going any further.
    std::thread::spawn(move || {
        let mut kinds = EXTENSIONS.map(str::to_owned).to_vec();
        // The desktop portal compares names letter for letter, and recorders like capitals.
        if cfg!(target_os = "linux") {
            kinds.extend(EXTENSIONS.map(str::to_uppercase));
        }
        let Some(path) = rfd::FileDialog::new()
            .set_parent(&window)
            .add_filter(kind, &kinds)
            .pick_file()
        else {
            return Ok(None);
        };
        RecordingFile::open(path).map(Some).map_err(|error| {
            tracing::warn!("a chosen recording cannot be captioned: {error}");
            AppError::from(&error)
        })
    })
    .join()
    .map_err(|_| AppError::with(id::TASK_FAILED, "looking into the recording panicked"))?
}

/// Decodes the packets of one track.
enum Decoder {
    Symphonia(Box<dyn AudioDecoder>),
    Opus(Box<ropus::Decoder>),
}

impl Decoder {
    fn new(params: &AudioCodecParameters) -> Result<Self, RecordingError> {
        if params.codec == CODEC_ID_OPUS {
            // Beyond stereo a packet is several streams, one after the other.
            if params.channels.as_ref().is_some_and(|c| c.count() > 2) {
                return Err(RecordingError::Unsupported("Opus surround sound".into()));
            }
            return ropus::Decoder::new(RATE, ropus::Channels::Mono)
                .map(|decoder| Self::Opus(Box::new(decoder)))
                .map_err(|error| RecordingError::Unsupported(error.to_string()));
        }
        let codecs = symphonia::default::get_codecs();
        // Nothing is trimmed: the padding at either end is a few hundredths of a second, while
        // an MP3 without a header is trimmed to a guess at its length, which can cut speech.
        let options = AudioDecoderOptions::default().gapless(false);
        let decoder = codecs
            .make_audio_decoder(params, &options)
            .or_else(|error| match plain_aac(params) {
                Some(plain) => codecs.make_audio_decoder(&plain, &options),
                None => Err(error),
            })
            .map_err(|error| RecordingError::Unsupported(error.to_string()))?;
        // The decoder's word for it, not the file's: an MP4 has no room for a rate above 65,535 Hz,
        // and says 0.
        if let Some(rate) = decoder.codec_params().sample_rate {
            possible(rate).map_err(RecordingError::Unsupported)?;
        }
        Ok(Self::Symphonia(decoder))
    }

    /// Add `packet`'s sound to `mono`, mixed down to one channel. Its rate.
    fn decode(
        &mut self,
        packet: &Packet,
        scratch: &mut Vec<f32>,
        mono: &mut Vec<f32>,
    ) -> Result<u32, String> {
        match self {
            Self::Symphonia(decoder) => {
                let sound = decoder.decode(packet).map_err(|error| error.to_string())?;
                let rate = possible(sound.spec().rate())?;
                scratch.clear();
                sound.copy_to_vec_interleaved(scratch);
                downmix_to_mono(scratch, sound.spec().channels().count(), mono);
                Ok(rate)
            }
            Self::Opus(decoder) => {
                let before = mono.len();
                mono.resize(before + RATE as usize / 1000 * OPUS_PACKET_MS, 0.0);
                let decoded = decoder.decode_float(
                    &packet.data,
                    &mut mono[before..],
                    ropus::DecodeMode::Normal,
                );
                mono.truncate(before + decoded.unwrap_or(0));
                decoded.map(|_| RATE).map_err(|error| error.to_string())
            }
        }
    }
}

/// `rate`, if a recording can have it.
fn possible(rate: u32) -> Result<u32, String> {
    if RATES.contains(&rate) {
        Ok(rate)
    } else {
        Err(format!("a sample rate of {rate} Hz"))
    }
}

/// High-efficiency AAC is plain AAC at half the rate, with a description of the higher
/// frequencies beside it. Symphonia refuses the two together, but the plain half alone holds all
/// that a speech engine hears: `params` described as that. `None` for any other sound.
fn plain_aac(params: &AudioCodecParameters) -> Option<AudioCodecParameters> {
    if params.codec != CODEC_ID_AAC {
        return None;
    }
    // ISO 14496-3's AudioSpecificConfig: five bits of object type, four of rate, four of
    // channels. Types 5 and 29 are the high-efficiency ones, 2 the plain one, which a config may
    // also begin with before it names the rest. Rate 15 spells the rate out: nothing writes it.
    let config = params.extra_data.as_deref()?.first_chunk::<2>()?;
    let bits = u16::from_be_bytes(*config);
    let (object, rate, channels) = (bits >> 11, (bits >> 7) & 15, (bits >> 3) & 15);
    if !matches!(object, 2 | 5 | 29) || rate == 15 {
        return None;
    }
    let mut plain = params.clone();
    let config = (2 << 11) | (rate << 7) | (channels << 3);
    plain.with_extra_data(Box::from(config.to_be_bytes()));
    Some(plain)
}

/// The track with the sound and what decodes it: the one the file marks as its main one, or else
/// the first that can be decoded.
struct Sound {
    track: u32,
    time_base: Option<TimeBase>,
    /// How long the track says it is.
    duration_ms: Option<u64>,
    decoder: Decoder,
}

impl Sound {
    fn of(format: &dyn FormatReader) -> Result<Self, RecordingError> {
        let main = format.default_track(TrackType::Audio).map(|track| track.id);
        let (first, others): (Vec<_>, Vec<_>) =
            format.tracks().iter().partition(|t| Some(t.id) == main);
        let mut refused = None;
        for track in first.into_iter().chain(others) {
            let params = match &track.codec_params {
                Some(CodecParameters::Audio(params)) => params,
                Some(_) => continue,
                None => {
                    refused.get_or_insert(RecordingError::Unsupported("unknown codec".into()));
                    continue;
                }
            };
            match Decoder::new(params) {
                Ok(decoder) => {
                    let length = track.time_base.zip(track.duration);
                    return Ok(Self {
                        track: track.id,
                        time_base: track.time_base,
                        duration_ms: length.and_then(|(base, d)| to_ms(base.calc_duration(d))),
                        decoder,
                    });
                }
                Err(error) => {
                    refused.get_or_insert(error);
                }
            }
        }
        Err(refused.unwrap_or(RecordingError::Silent))
    }
}

/// `None` for a time before the start, the silence some encoders put ahead of the sound, and for
/// one no recording reaches.
fn to_ms(time: Option<Time>) -> Option<u64> {
    u64::try_from(time?.as_millis())
        .ok()
        .filter(|&ms| ms <= LONGEST_MS)
}

/// Takes the sound out of a file, from its start to its end.
pub struct Reader {
    format: Box<dyn FormatReader>,
    sound: Sound,
    /// How long the file says it is.
    duration_ms: Option<u64>,
    resampler: Option<(u32, Resampler)>,
    scratch: Vec<f32>,
    mono: Vec<f32>,
    /// Decoded and resampled, but less than a piece.
    pending: Vec<f32>,
    /// Where `pending` begins in the file, in samples.
    position: u64,
    ready: VecDeque<TimedChunk>,
    /// Packets that could not be decoded.
    damaged: usize,
    /// Why the first of them could not.
    damage: Option<String>,
}

impl Reader {
    pub fn open(path: &Path) -> Result<Self, RecordingError> {
        let file = File::open(path).map_err(RecordingError::Open)?;
        let mut hint = Hint::new();
        if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(extension);
        }
        let format = symphonia::default::get_probe()
            .probe(
                &hint,
                MediaSourceStream::new(Box::new(file), Default::default()),
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(|error| match error {
                // The folder of the name, a drive that has gone. A file too short to be a
                // recording ends early instead.
                Error::IoError(error) if error.kind() != ErrorKind::UnexpectedEof => {
                    RecordingError::Open(error)
                }
                other => RecordingError::Unsupported(other.to_string()),
            })?;
        let sound = Sound::of(&*format)?;
        let whole = format.media_info();
        let whole = whole.time_base.zip(whole.duration);
        let duration_ms = sound
            .duration_ms
            .filter(|&ms| ms > 0)
            .or_else(|| whole.and_then(|(base, d)| to_ms(base.calc_duration(d))))
            .filter(|&ms| ms > 0);
        Ok(Self {
            format,
            sound,
            duration_ms,
            resampler: None,
            scratch: Vec::new(),
            mono: Vec::new(),
            pending: Vec::new(),
            position: 0,
            ready: VecDeque::new(),
            damaged: 0,
            damage: None,
        })
    }

    /// The next 100 ms of sound, or less before a hole and at the end. `None` after that.
    pub fn next(&mut self) -> Result<Option<TimedChunk>, RecordingError> {
        while self.ready.is_empty() && self.read_packet()? {}
        if self.ready.is_empty() {
            self.cut(self.pending.len());
        }
        let piece = self.ready.pop_front();
        // Sound was there, and none of it could be decoded.
        if piece.is_none()
            && self.position == 0
            && let Some(damage) = self.damage.take()
        {
            return Err(RecordingError::Unsupported(damage));
        }
        Ok(piece)
    }

    /// Decode one packet into `pending`, and what fills a piece from there. False at the end.
    fn read_packet(&mut self) -> Result<bool, RecordingError> {
        let packet = match self.format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => return Ok(false),
            // Cut off, as a recorder that lost its power leaves a file: what is there counts.
            Err(Error::IoError(error)) if error.kind() == ErrorKind::UnexpectedEof => {
                return Ok(false);
            }
            // One stream has ended and another follows (Ogg): taken up like the first.
            Err(Error::ResetRequired) => {
                self.sound = Sound::of(&*self.format)?;
                return Ok(true);
            }
            Err(error) => return Err(RecordingError::Read(error.to_string())),
        };
        if packet.track_id != self.sound.track {
            return Ok(true);
        }
        self.mono.clear();
        let rate = match self
            .sound
            .decoder
            .decode(&packet, &mut self.scratch, &mut self.mono)
        {
            Ok(rate) => rate,
            // It costs its own few hundredths of a second, not the rest of the recording.
            Err(damage) => {
                self.damaged += 1;
                self.damage.get_or_insert(damage);
                return Ok(true);
            }
        };
        if let Some(start) = self
            .sound
            .time_base
            .and_then(|b| to_ms(b.calc_time(packet.pts)))
        {
            self.move_to(start);
        }
        if self
            .resampler
            .as_ref()
            .is_none_or(|(from, _)| *from != rate)
        {
            self.resampler = Some((rate, Resampler::new(rate, RATE)));
        }
        if let Some((_, resampler)) = &mut self.resampler {
            resampler.process(&self.mono, &mut self.pending);
        }
        self.cut(self.pending.len() / chunk_samples(RATE) * chunk_samples(RATE));
        Ok(true)
    }

    /// Leave a hole where the recording has one, so that what follows keeps its place: sound that
    /// begins after the picture, a call that dropped. A time beyond the end of the file is damage.
    fn move_to(&mut self, start_ms: u64) {
        let start = start_ms * SAMPLES_PER_MS;
        let next = self.position + self.pending.len() as u64;
        if start > next + GAP_MS * SAMPLES_PER_MS
            && self.duration_ms.is_none_or(|end| start_ms <= end)
        {
            self.cut(self.pending.len());
            self.position = start;
        }
    }

    /// Make pieces of the first `samples` of `pending`: of 100 ms each, but for the last of them.
    fn cut(&mut self, samples: usize) {
        for sound in self.pending[..samples].chunks(chunk_samples(RATE)) {
            let mut pcm = Vec::with_capacity(sound.len() * 2);
            f32_to_pcm16_le(sound, &mut pcm);
            self.ready.push_back(TimedChunk {
                start_ms: self.position / SAMPLES_PER_MS,
                pcm,
            });
            self.position += sound.len() as u64;
        }
        // Once for them all: a packet can hold minutes, and what is left moves each time.
        self.pending.drain(..samples);
    }

    /// The recording's length, from its last packet: what is left to say when its file does not,
    /// as one written by a browser. `None` when that takes too long. The reader is at its end
    /// then.
    fn count(&mut self) -> Option<u64> {
        let begun = Instant::now();
        let base = self.sound.time_base?;
        let mut end = None;
        while begun.elapsed() < COUNTING {
            match self.format.next_packet() {
                Ok(Some(packet)) if packet.track_id == self.sound.track => {
                    end = to_ms(base.calc_time(packet.pts.saturating_add(packet.dur))).max(end);
                }
                Ok(Some(_)) => {}
                _ => return end,
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A second of sound, half of it at 400 Hz and half at 1000, as `file` holds it. Made with
    /// ffmpeg, and `high-efficiency.m4a` with fdkaac.
    fn sample(file: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("test-recordings")
            .join(file)
    }

    /// `file` with some of its bytes changed, by damage or on purpose.
    fn altered(file: &str, change: impl FnOnce(&mut Vec<u8>)) -> tempfile::NamedTempFile {
        let path = sample(file);
        let mut bytes = std::fs::read(&path).unwrap();
        change(&mut bytes);
        let extension = path.extension().unwrap().to_string_lossy();
        let altered = tempfile::Builder::new()
            .suffix(&format!(".{extension}"))
            .tempfile()
            .unwrap();
        std::fs::write(altered.path(), bytes).unwrap();
        altered
    }

    fn read(file: &str) -> Vec<TimedChunk> {
        read_from(&sample(file))
    }

    fn read_from(path: &Path) -> Vec<TimedChunk> {
        let mut reader = Reader::open(path).unwrap();
        let mut pieces = Vec::new();
        while let Some(piece) = reader.next().unwrap() {
            pieces.push(piece);
        }
        pieces
    }

    fn ms(piece: &TimedChunk) -> u64 {
        piece.pcm.len() as u64 / 2 / SAMPLES_PER_MS
    }

    /// How often the wave of `pieces` crosses zero between two times, as a frequency.
    fn pitch(pieces: &[TimedChunk], from_ms: u64, to_ms: u64) -> f64 {
        let samples: Vec<i16> = pieces
            .iter()
            .flat_map(|piece| {
                piece.pcm.as_chunks().0.iter().enumerate().map(|(i, pair)| {
                    let at = piece.start_ms * SAMPLES_PER_MS + i as u64;
                    (at, i16::from_le_bytes(*pair))
                })
            })
            .filter(|(at, _)| (from_ms * SAMPLES_PER_MS..to_ms * SAMPLES_PER_MS).contains(at))
            .map(|(_, sample)| sample)
            .collect();
        let crossings = samples
            .windows(2)
            .filter(|w| (w[0] < 0) != (w[1] < 0))
            .count();
        crossings as f64 / 2.0 / ((to_ms - from_ms) as f64 / 1000.0)
    }

    #[test]
    fn every_kind_of_file_the_dialog_offers_is_read_whole_and_in_its_place() {
        for file in [
            "apple-lossless.m4a",
            "browser.webm",
            "dictaphone.wav",
            "high-efficiency.m4a",
            "meeting.mp4",
            "no-length.mp3",
            "screen.mkv",
            "telephone.wav",
            "tone.aac",
            "tone.aiff",
            "tone.caf",
            "tone.flac",
            "tone.mp3",
            "voice-memo.m4a",
            "voice-note.opus",
            "vorbis.ogg",
        ] {
            let pieces = read(file);
            for pair in pieces.windows(2) {
                assert_eq!(pair[0].start_ms + ms(&pair[0]), pair[1].start_ms, "{file}");
                assert_eq!(ms(&pair[0]), 100, "{file}");
            }
            let length: u64 = pieces.iter().map(ms).sum();
            // An encoder pads the sound to its own frames, at either end.
            assert!((970..1200).contains(&length), "{file}: {length} ms");
            let (first, second) = (pitch(&pieces, 150, 400), pitch(&pieces, 650, 900));
            assert!((first - 400.0).abs() < 12.0, "{file}: {first} Hz");
            assert!((second - 1000.0).abs() < 12.0, "{file}: {second} Hz");

            let shown = RecordingFile::open(sample(file)).unwrap().shown;
            assert_eq!(shown.name, file);
            let length = shown.duration_ms.unwrap();
            assert!((950..1250).contains(&length), "{file}: {length} ms");
        }
    }

    #[test]
    fn what_follows_a_hole_keeps_its_place() {
        let pieces = read("hole.mka");
        let starts: Vec<u64> = pieces.iter().map(|piece| piece.start_ms).collect();
        assert_eq!(
            starts,
            [0, 100, 200, 300, 400, 2500, 2600, 2700, 2800, 2900]
        );
        assert!((pitch(&pieces, 100, 400) - 400.0).abs() < 12.0);
        assert!((pitch(&pieces, 2600, 2900) - 1000.0).abs() < 12.0);
    }

    #[test]
    fn a_file_that_cannot_be_captioned_says_why() {
        let refused = |path: PathBuf| AppError::from(&RecordingFile::open(path).unwrap_err());
        assert_eq!(refused(sample("missing.mp3")).id, id::RECORDING_OPEN);
        assert_eq!(refused(sample("no-sound.mp4")).id, id::RECORDING_SILENT);
        assert_eq!(refused(sample("dolby.mp4")).id, id::RECORDING_FORMAT);
        assert_eq!(refused(sample("surround.opus")).id, id::RECORDING_FORMAT);
        // A folder, a text under a recording's name, an empty file.
        let temp = tempfile::tempdir().unwrap();
        assert_ne!(refused(temp.path().to_path_buf()).id, id::RECORDING_SILENT);
        for (name, contents) in [
            ("notes.mp3", "Only words.".repeat(400)),
            ("empty.wav", String::new()),
        ] {
            let path = temp.path().join(name);
            std::fs::write(&path, contents).unwrap();
            let id = refused(path).id;
            assert!(
                [id::RECORDING_FORMAT, id::RECORDING_SILENT].contains(&id),
                "{name}: {id}"
            );
        }
    }

    /// At 0 Hz the resampler never came to the end of a sample, and took all the memory there was.
    #[test]
    fn a_sample_rate_no_recorder_has_is_refused() {
        let open = |rate: u32| {
            let file = altered("telephone.wav", |bytes| {
                bytes[24..28].copy_from_slice(&rate.to_le_bytes());
            });
            RecordingFile::open(file.path().to_path_buf()).map_err(|error| AppError::from(&error))
        };
        for rate in [0, 1, 3_999, 384_001, u32::MAX] {
            assert_eq!(
                open(rate).unwrap_err().id,
                id::RECORDING_FORMAT,
                "{rate} Hz"
            );
        }
        for rate in [4_000, 384_000] {
            assert!(open(rate).is_ok(), "{rate} Hz");
        }
    }

    #[test]
    fn a_rate_an_mp4_has_no_room_for_is_taken_from_its_sound() {
        let file = altered("voice-memo.m4a", |bytes| {
            let entry = bytes.windows(4).position(|name| name == b"mp4a").unwrap();
            assert_eq!(
                bytes[entry + 28..entry + 32],
                (16_000_u32 << 16).to_be_bytes()
            );
            bytes[entry + 28..entry + 32].fill(0);
        });
        assert_eq!(read_from(file.path()).len(), read("voice-memo.m4a").len());
    }

    /// Nothing in a file that does not say how long it is contradicts a damaged time.
    #[test]
    fn a_time_no_recording_reaches_moves_nothing() {
        for time in [LONGEST_MS + 1, u64::MAX / 8] {
            let file = altered("hole.mka", |bytes| {
                let at = |bytes: &[u8], element: &[u8]| {
                    bytes
                        .windows(element.len())
                        .position(|w| w == element)
                        .unwrap()
                };
                // The length becomes an empty stretch, and the time of the one cluster is written
                // out in eight bytes, which makes the cluster and the segment seven bytes longer.
                let length = at(bytes, &[0x44, 0x89, 0x88]);
                bytes[length..length + 2].copy_from_slice(&[0xEC, 0x89]);
                let cluster = at(bytes, &[0x1F, 0x43, 0xB6, 0x75]);
                bytes[cluster + 5] += 7;
                let begins = cluster + at(&bytes[cluster..], &[0xE7, 0x81, 0x00]);
                bytes.splice(
                    begins + 1..begins + 3,
                    [0x88].into_iter().chain(time.to_be_bytes()),
                );
                let segment = at(bytes, &[0x18, 0x53, 0x80, 0x67]);
                bytes[segment + 11] += 7;
            });
            let starts: Vec<u64> = read_from(file.path()).iter().map(|p| p.start_ms).collect();
            assert_eq!(
                starts,
                [0, 100, 200, 300, 400, 500, 600, 700, 800, 900],
                "{time}"
            );
        }
    }

    #[test]
    fn a_packet_of_any_length_becomes_pieces_of_a_tenth_of_a_second() {
        let mut reader = Reader::open(&sample("tone.mp3")).unwrap();
        reader.pending = vec![0.25; 90 * RATE as usize + 7];
        reader.cut(90 * RATE as usize);
        assert_eq!(reader.pending.len(), 7);
        assert_eq!(reader.position, 90 * u64::from(RATE));
        assert_eq!(reader.ready.len(), 900);
        for (piece, place) in reader.ready.iter().zip(0..) {
            assert_eq!((piece.start_ms, ms(piece)), (place * 100, 100));
        }
    }

    #[test]
    fn a_session_reads_only_the_recording_chosen_last() {
        let chosen = ChosenRecording::default();
        let file = |name| RecordingFile::open(sample(name)).unwrap();
        let first = chosen.set(file("tone.mp3"));
        assert_eq!(chosen.get(&first).unwrap().path, sample("tone.mp3"));
        let second = chosen.set(file("tone.flac"));
        assert!(chosen.get(&first).is_none());
        assert_eq!(chosen.get(&second).unwrap().path, sample("tone.flac"));
    }

    /// Which files of a folder are read, and how: `RECORDINGS=… cargo test -- --ignored`.
    #[test]
    #[ignore = "looks into the files of a folder of your own"]
    fn look_into_a_folder() {
        for file in std::fs::read_dir(std::env::var_os("RECORDINGS").unwrap()).unwrap() {
            let path = file.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            match RecordingFile::open(path) {
                Ok(recording) => println!("{name}: {:?} ms", recording.shown.duration_ms),
                Err(error) => println!("{name}: {error}"),
            }
        }
    }

    /// Files from anyone: cut short and with bytes changed, each is read to an end, and never
    /// brings the reader down.
    #[test]
    fn a_damaged_file_is_read_as_far_as_it_goes() {
        let temp = tempfile::tempdir().unwrap();
        for file in std::fs::read_dir(sample("")).unwrap() {
            let file = file.unwrap().path();
            let whole = std::fs::read(&file).unwrap();
            let path = temp.path().join(file.file_name().unwrap());
            for step in 1..24_usize {
                let mut damaged = whole.clone();
                if step % 4 == 0 {
                    damaged.truncate(whole.len() * step / 24);
                } else {
                    for i in (step * 37..whole.len()).step_by(step * 61 + 7) {
                        damaged[i] = damaged[i].wrapping_mul(31).wrapping_add(17);
                    }
                }
                std::fs::write(&path, damaged).unwrap();
                let Ok(mut reader) = Reader::open(&path) else {
                    continue;
                };
                let mut pieces = 0;
                while let Ok(Some(_)) = reader.next() {
                    pieces += 1;
                    assert!(
                        pieces < 100_000,
                        "{} step {step} does not end",
                        path.display()
                    );
                }
            }
        }
    }

    /// A session's end of a recording: what it takes, and how far behind it is.
    fn session() -> (
        AudioSink,
        tokio::sync::mpsc::Receiver<TimedChunk>,
        std::sync::Arc<crate::whisper::spool::Spool>,
        tokio::sync::watch::Sender<bool>,
        CancellationToken,
    ) {
        let (sender, input) = tokio::sync::mpsc::channel(4096);
        let spool = std::sync::Arc::new(crate::whisper::spool::Spool::new().unwrap());
        let (paused, pause) = tokio::sync::watch::channel(false);
        let cancel = CancellationToken::new();
        let sink = AudioSink::Local {
            sender,
            spool: spool.clone(),
            clock: crate::timing::SessionClock::at(0),
            pause,
            cancel: cancel.clone(),
        };
        (sink, input, spool, paused, cancel)
    }

    #[test]
    fn a_recording_plays_to_its_end_far_faster_than_it_was_spoken() {
        let (sink, mut input, _, _paused, cancel) = session();
        let recording = RecordingFile::open(sample("voice-memo.m4a")).unwrap();
        let begun = Instant::now();
        recording.play(&sink, &cancel).unwrap();
        assert!(begun.elapsed() < Duration::from_millis(900));
        let mut taken = Vec::new();
        while let Ok(piece) = input.try_recv() {
            taken.push(piece.start_ms);
        }
        assert_eq!(taken[..4], [0, 100, 200, 300]);
        assert!(taken.len() >= 10, "{taken:?}");
    }

    #[test]
    fn a_recording_waits_for_the_transcriber_and_for_a_pause_and_stops_at_once() {
        let (sink, mut input, spool, paused, cancel) = session();
        let piece = |start_ms| TimedChunk {
            start_ms,
            pcm: vec![0; 3200],
        };
        // Far enough ahead: 30 s of sound are waiting.
        for i in 0..300 {
            spool.push(&piece(i * 100)).unwrap();
        }
        let feeding = {
            let (sink, piece) = (sink.clone(), piece(30_000));
            std::thread::spawn(move || sink.feed(piece))
        };
        std::thread::sleep(Duration::from_millis(100));
        assert!(input.try_recv().is_err());
        spool.complete(1600, 100);
        assert!(feeding.join().unwrap());
        assert_eq!(input.try_recv().unwrap().start_ms, 30_000);

        paused.send(true).unwrap();
        let feeding = {
            let (sink, piece) = (sink.clone(), piece(30_100));
            std::thread::spawn(move || sink.feed(piece))
        };
        std::thread::sleep(Duration::from_millis(100));
        assert!(input.try_recv().is_err());
        paused.send(false).unwrap();
        assert!(feeding.join().unwrap());
        assert!(input.try_recv().is_ok());

        paused.send(true).unwrap();
        cancel.cancel();
        assert!(!sink.feed(piece(30_200)));
        assert!(input.try_recv().is_err());
    }
}
