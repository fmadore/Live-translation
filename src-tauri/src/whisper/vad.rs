//! Speech detection before Whisper, with Silero's voice-activity model (MIT), bundled with the
//! app (`resources/models/`).
//!
//! Each window is checked before it is decoded: one with no speech is not decoded at all, which
//! spares the processor and removes the text Whisper invents over room noise, music or a quiet
//! call; one with speech is decoded from just before its first words to just after its last.
//!
//! whisper.cpp's own `vad` switch is not used: it applies only in `whisper_full`, not in
//! `whisper_full_with_state`, which is what whisper-rs calls, so it would do nothing here.

use std::ops::Range;
use std::path::Path;
use std::sync::Mutex;

use tauri::{AppHandle, Manager};
use whisper_rs::{WhisperVadContext, WhisperVadContextParams, WhisperVadParams};

use super::cpu;
use crate::sync::lock;

/// The bundled model's place among the app's resources, and its exact size.
pub const RESOURCE: &str = "models/ggml-silero-v5.1.2.bin";
const BYTES: u64 = 885_098;

const SAMPLE_RATE: usize = 16_000;
const SAMPLES_PER_CENTISECOND: f32 = 160.0;
/// Kept on each side of a stretch of speech, so a soft first or last syllable is not cut.
const MARGIN: usize = SAMPLE_RATE / 5;
/// Silence placed between joined speech stretches: enough for the decoder to hear a pause.
const GAP: usize = SAMPLE_RATE / 10;

pub struct Vad(Mutex<WhisperVadContext>);

impl Vad {
    /// The model at `path`, or `None` (logged) when it is missing, this processor cannot run
    /// ggml, or loading fails. Callers fall back to running without speech detection.
    pub fn load(path: &Path) -> Option<Self> {
        if !cpu::support().supported {
            tracing::warn!(
                missing = ?cpu::support().missing,
                "speech detection is unavailable on this processor"
            );
            return None;
        }
        let usable = std::fs::metadata(path).is_ok_and(|m| m.len() == BYTES);
        let loaded = usable.then(|| path.to_str()).flatten().and_then(|path| {
            // Route whisper.cpp and ggml logs through `tracing` before VAD opens ggml too.
            whisper_rs::install_logging_hooks();
            let mut params = WhisperVadContextParams::new();
            // Single-threaded: Silero's 0.88 MB LSTM is too small for multi-thread ggml
            // synchronization, which caused multi-second stalls on Windows ARM64 when called
            // every 100 ms; on one thread each 1.25 s check runs in ~3.6 ms in debug builds.
            params.set_n_threads(1);
            params.set_use_gpu(false);
            WhisperVadContext::new(path, params).ok()
        });
        if loaded.is_none() {
            tracing::warn!(
                path = %path.display(),
                "speech detection is unavailable; running without it"
            );
        }
        loaded.map(|context| Self(Mutex::new(context)))
    }

    /// Load the bundled Silero model from the app's resource directory, or `None` when
    /// unavailable (missing file or processor without ggml's required instruction sets).
    pub fn load_bundled(app: &AppHandle) -> Option<Self> {
        let path = app
            .path()
            .resolve(RESOURCE, tauri::path::BaseDirectory::Resource)
            .ok()?;
        Self::load(&path)
    }

    /// Speech probabilities per 512-sample (32 ms at 16 kHz) Silero window, or `None` on
    /// failure. `whisper.cpp` resets the LSTM hidden state on every call, so streaming callers
    /// pass a short rolling tail buffer (~1 s) and inspect the trailing frames.
    pub fn probabilities(&self, samples: &[f32]) -> Option<Vec<f32>> {
        let mut ctx = lock(&self.0);
        match ctx.detect_speech(samples) {
            Ok(()) => Some(ctx.probabilities().to_vec()),
            Err(error) => {
                tracing::warn!("speech detection failed on a window: {error}");
                None
            }
        }
    }

    /// Each stretch of speech in `samples`, widened by [`MARGIN`], merged when touching, and
    /// joined with [`GAP`] of silence; `None` when there is none. On a failure, all of it:
    /// speech detection saves work, it must never lose words.
    pub fn speech(&self, samples: &[f32]) -> Option<Speech> {
        let found = lock(&self.0).segments_from_samples(WhisperVadParams::new(), samples);
        match found {
            Ok(segments) => {
                let ranges: Vec<Range<usize>> = segments
                    .map(|s| to_samples(s.start)..to_samples(s.end))
                    .collect();
                Speech::join(samples, &ranges)
            }
            Err(error) => {
                tracing::warn!("speech detection failed on a window: {error}");
                Some(Speech::whole(samples))
            }
        }
    }
}

/// A window's speech, joined, and where each part of it came from.
#[derive(Debug, PartialEq)]
pub struct Speech {
    pub samples: Vec<f32>,
    /// Each stretch: where it starts in `samples`, where in the window, and its length.
    stretches: Vec<(usize, usize, usize)>,
}

impl Speech {
    /// All of `samples`, as one stretch: for a window decoded without speech detection.
    pub fn whole(samples: &[f32]) -> Self {
        Self {
            samples: samples.to_vec(),
            stretches: vec![(0, 0, samples.len())],
        }
    }

    /// The stretches of `samples` in `ranges`, each widened by [`MARGIN`], those that then
    /// touch merged, joined with [`GAP`] of silence between them. `None` when there is no speech.
    pub fn join(samples: &[f32], ranges: &[Range<usize>]) -> Option<Self> {
        let mut merged: Vec<Range<usize>> = Vec::new();
        let mut sorted = ranges.to_vec();
        sorted.sort_by_key(|r| r.start);
        for range in sorted {
            let start = range.start.saturating_sub(MARGIN).min(samples.len());
            let end = (range.end + MARGIN).min(samples.len());
            if start >= end {
                continue;
            }
            match merged.last_mut() {
                Some(last) if start <= last.end => last.end = last.end.max(end),
                _ => merged.push(start..end),
            }
        }
        if merged.is_empty() {
            return None;
        }
        let mut speech = Self {
            samples: Vec::new(),
            stretches: Vec::new(),
        };
        for range in merged {
            if !speech.samples.is_empty() {
                speech.samples.resize(speech.samples.len() + GAP, 0.0);
            }
            speech
                .stretches
                .push((speech.samples.len(), range.start, range.len()));
            speech.samples.extend_from_slice(&samples[range]);
        }
        Some(speech)
    }

    /// Where a segment starting at `joined` in the joined speech starts in the window. From the
    /// end of one stretch to the start of the next, it belongs to the next; past the end, it
    /// counts as the end of the last.
    fn original_start(&self, joined: usize) -> usize {
        for &(at, from, len) in &self.stretches {
            if joined < at {
                return from;
            }
            if joined < at + len {
                return from + (joined - at);
            }
        }
        self.window_end().unwrap_or(joined)
    }

    /// Where a segment ending at `joined` ends in the window. From the end of one stretch to the
    /// start of the next, it ended with the first: whisper.cpp often runs a segment a little
    /// past its words, and reading that as the next stretch stretched its caption across all
    /// the silence cut out between the two.
    fn original_end(&self, joined: usize) -> usize {
        let mut previous = None;
        for &(at, from, len) in &self.stretches {
            if joined <= at
                && let Some(end) = previous
            {
                return end;
            }
            if joined <= at + len {
                return from + joined.saturating_sub(at);
            }
            previous = Some(from + len);
        }
        previous.unwrap_or(joined)
    }

    /// Where the last stretch ends in the window.
    fn window_end(&self) -> Option<usize> {
        self.stretches.last().map(|&(_, from, len)| from + len)
    }

    /// [`Self::original_start`] for whisper.cpp's centiseconds, in milliseconds from the window
    /// start.
    pub fn original_start_ms(&self, centiseconds: i64) -> u64 {
        to_ms(self.original_start(joined_sample(centiseconds)))
    }

    /// [`Self::original_end`] for whisper.cpp's centiseconds, in milliseconds from the window
    /// start.
    pub fn original_end_ms(&self, centiseconds: i64) -> u64 {
        to_ms(self.original_end(joined_sample(centiseconds)))
    }

    /// Where nobody speaks in the samples it was found in, `samples` of them: before the first
    /// words, between the stretches and after the last. [`MARGIN`] keeps each clear of speech.
    pub fn pauses(&self, samples: usize) -> Vec<Range<usize>> {
        let starts = self.stretches.iter().map(|&(_, start, _)| start);
        let ends = self.stretches.iter().map(|&(_, start, len)| start + len);
        std::iter::once(0)
            .chain(ends)
            .zip(starts.chain([samples]))
            .map(|(end, start)| end..start)
            .filter(|pause| !pause.is_empty())
            .collect()
    }

    /// Whether nobody was speaking any more at the end of the samples it was found in, `samples` of
    /// them: not for a [`MARGIN`] at least.
    pub fn ended(&self, samples: usize) -> bool {
        self.window_end().is_none_or(|end| end < samples)
    }

    /// Length of the joined audio in milliseconds.
    pub fn duration_ms(&self) -> u64 {
        to_ms(self.samples.len())
    }
}

/// The sample a whisper.cpp timestamp points at; a negative one counts as the start.
fn joined_sample(centiseconds: i64) -> usize {
    usize::try_from(centiseconds)
        .unwrap_or(0)
        .saturating_mul(SAMPLE_RATE / 100)
}

fn to_ms(samples: usize) -> u64 {
    u64::try_from(samples * 1000 / SAMPLE_RATE).unwrap_or(u64::MAX)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to zero and rounded; a window is a few hundred thousand samples at most"
)]
fn to_samples(centiseconds: f32) -> usize {
    (centiseconds.max(0.0) * SAMPLES_PER_CENTISECOND).round() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: usize = SAMPLE_RATE;

    #[test]
    fn speech_is_joined_with_short_pauses_and_times_map_back() {
        // Ten seconds; speech from 1 to 2 s and from 6 to 7 s.
        let samples: Vec<f32> = (0..10 * SECOND).map(|i| i as f32).collect();
        let speech = Speech::join(&samples, &[6 * SECOND..7 * SECOND, SECOND..2 * SECOND]).unwrap();
        let first = SECOND - MARGIN..2 * SECOND + MARGIN;
        let second = 6 * SECOND - MARGIN..7 * SECOND + MARGIN;
        assert_eq!(speech.samples.len(), first.len() + GAP + second.len());
        assert_eq!(speech.samples[0], first.start as f32);
        // The first sample of the second stretch, after the pause, is 6 s less the margin.
        let at = first.len() + GAP;
        assert_eq!(speech.samples[at], second.start as f32);
        for original in [Speech::original_start, Speech::original_end] {
            assert_eq!(original(&speech, 0), first.start);
            assert_eq!(original(&speech, at + 10), second.start + 10);
            // Past the end: the end of the last.
            assert_eq!(original(&speech, usize::MAX / 2), second.end);
        }
        // From the first stretch's end to the second's start, both included: a segment that
        // starts there starts with the second, and one that ends there ended with the first.
        for joined in [first.len(), first.len() + 1, at - 1] {
            assert_eq!(speech.original_start(joined), second.start, "{joined}");
            assert_eq!(speech.original_end(joined), first.end, "{joined}");
        }
        assert_eq!(speech.original_start(at), second.start);
        assert_eq!(speech.original_end(at), first.end);
        // whisper.cpp's centiseconds: one second into the joined speech.
        assert_eq!(speech.original_start_ms(100), 1_800);
        assert_eq!(speech.original_end_ms(100), 1_800);
    }

    #[test]
    fn the_pauses_are_everything_but_the_stretches_of_speech() {
        let samples = vec![0.0; 10 * SECOND];
        let speech = Speech::join(&samples, &[SECOND..2 * SECOND, 6 * SECOND..7 * SECOND]).unwrap();
        assert_eq!(
            speech.pauses(samples.len()),
            [
                0..SECOND - MARGIN,
                2 * SECOND + MARGIN..6 * SECOND - MARGIN,
                7 * SECOND + MARGIN..10 * SECOND
            ]
        );
        // Speech cut off at both ends leaves none.
        let whole = Speech::join(&samples, std::slice::from_ref(&(0..samples.len()))).unwrap();
        assert!(whole.pauses(samples.len()).is_empty());
    }

    #[test]
    #[expect(
        clippy::single_range_in_vec_init,
        reason = "testing edge clamping with a single out-of-bounds range"
    )]
    fn stretches_that_touch_are_merged_and_silence_has_no_speech() {
        let samples = vec![0.0; 10 * SECOND];
        let close = Speech::join(
            &samples,
            &[SECOND..2 * SECOND, 2 * SECOND + 100..3 * SECOND],
        )
        .unwrap();
        assert_eq!(close.stretches.len(), 1);
        assert_eq!(Speech::join(&samples, &[]), None);
        // Within the window whatever whisper.cpp reports.
        let edge = Speech::join(&samples, &[9 * SECOND..12 * SECOND]).unwrap();
        assert_eq!(edge.samples.len(), SECOND + MARGIN);
    }

    #[test]
    fn a_window_decoded_whole_maps_to_itself() {
        let speech = Speech::whole(&[0.0; 32_000]);
        assert_eq!(speech.original_start(16_000), 16_000);
        assert_eq!(speech.original_end(16_000), 16_000);
        assert_eq!(speech.original_start_ms(150), 1_500);
        assert_eq!(speech.original_end_ms(200), 2_000);
        assert_eq!(speech.duration_ms(), 2_000);
    }

    #[test]
    fn the_bundled_model_is_the_pinned_file() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .join(RESOURCE);
        assert_eq!(std::fs::metadata(&path).unwrap().len(), BYTES);
    }

    /// The real model on the rehearsal recording: speech is found, and silence is not.
    #[test]
    fn speech_is_found_in_the_rehearsal_and_not_in_silence() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources");
        let vad = Vad::load(&root.join(RESOURCE)).expect("the bundled model loads");
        let samples =
            crate::audio::fixture::load_fixture(&root.join("fixtures/rehearsal-en.wav")).unwrap();
        let found = vad.speech(&samples).expect("the rehearsal is speech");
        assert!(found.samples.len() > samples.len() / 2, "{found:?}");
        assert_eq!(vad.speech(&vec![0.0; 160_000]), None);
    }
}
