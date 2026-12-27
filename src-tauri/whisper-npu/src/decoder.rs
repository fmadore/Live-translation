//! Greedy Whisper decoding over Qualcomm's precompiled NPU encoder and decoder.
//!
//! Implements language detection, transcription and English translation, names-and-terms prompts,
//! OpenAI Whisper's timestamp grammar rules, per-window no-speech probability, per-segment mean
//! log-probability, and fast bounded previews — producing the exact `RawSegment` list and
//! whisper.cpp language id that the app's pipeline and reconciler expect.

use helper_common::protocol::{Decode, RawSegment};

use crate::lang;
use crate::mel::{MelExtractor, SAMPLE_RATE};
use crate::vocab::Vocabulary;

/// Total decoder context slots in Qualcomm's precompiled NPU models (`0..200`).
pub const CONTEXT: usize = 200;
/// Reported `text_context` to the app: `glossary_prompt` takes `text_context / 2 - 1` = 53 tokens,
/// leaving ~140 tokens of decoder room for a window's speech and timestamps.
pub const TEXT_CONTEXT: i32 = 108;
/// Hard cap on prompt tokens fed into the decoder, whatever the caller passed.
const MAX_PROMPT_TOKENS: usize = 53;

pub const VOCAB_SIZE: usize = 51_865;

pub const END: u32 = 50_257;
pub const START: u32 = 50_258;
pub const TRANSLATE: u32 = 50_358;
pub const TRANSCRIBE: u32 = 50_359;
pub const START_OF_PREV: u32 = 50_361;
pub const NO_SPEECH: u32 = 50_362;
pub const NO_TIMESTAMPS: u32 = 50_363;
pub const TIMESTAMP_BEGIN: u32 = 50_364;
/// Maximum initial timestamp: 1.00 s (50 steps of 20 ms), matching OpenAI Whisper's default.
const MAX_INITIAL_TIMESTAMP_INDEX: u32 = 50;
/// Maximum tokens per second of audio in a preview, matching `whisper-vulkan/src/engine.rs`.
const PREVIEW_TOKENS_PER_SECOND: usize = 20;

/// Tokens suppressed by OpenAI Whisper's `generation_config.json` (shared across Tiny, Base, Small).
const FORBIDDEN: [u32; 88] = [
    1, 2, 7, 8, 9, 10, 14, 25, 26, 27, 28, 29, 31, 58, 59, 60, 61, 62, 63, 90, 91, 92, 93, 359,
    503, 522, 542, 873, 893, 902, 918, 922, 931, 1350, 1853, 1982, 2460, 2627, 3246, 3253, 3268,
    3536, 3846, 3961, 4183, 4667, 6585, 6647, 7273, 9061, 9383, 10428, 10929, 11938, 12033, 12331,
    12562, 13793, 14157, 14635, 15265, 15618, 16553, 16604, 18362, 18956, 20075, 21675, 22520,
    26130, 26161, 26435, 28279, 29464, 31650, 32302, 32470, 36865, 42863, 47425, 49870, 50254,
    50258, 50358, 50359, 50360, 50361, 50362,
];

/// Blank leading space token suppressed right after the opening timestamp.
const BLANK_SPACE_TOKEN: u32 = 220;

/// Abstraction over Qualcomm's NPU encoder+decoder so the full decoding loop is unit-tested
/// without hardware.
pub trait StepEngine {
    fn encode(&mut self, mel_f16: &[u16]) -> Result<(), String>;
    fn step(&mut self, token: i32, position: usize) -> Result<&[f32], String>;
}

/// Decode one window of 16 kHz audio into segments and the whisper.cpp language id (`0..99`).
pub fn run<E: StepEngine>(
    engine: &mut E,
    mel: &MelExtractor,
    vocab: &Vocabulary,
    decode: &Decode,
    samples: &[f32],
) -> Result<(Vec<RawSegment>, i32), String> {
    let mel_f16 = mel.log_mel_f16(samples);
    engine.encode(&mel_f16)?;

    // Resolve explicit language upfront so an unsupported code fails before stepping.
    let explicit_lang = match decode.language.as_deref() {
        Some(code) => Some(
            lang::id_of(code)
                .ok_or_else(|| format!("Unsupported Whisper spoken language: {code}"))?,
        ),
        None => None,
    };

    // Build prefix up to and including START: optional [START_OF_PREV, ...prompt], then START.
    let mut prefix: Vec<u32> = Vec::with_capacity(MAX_PROMPT_TOKENS + 2);
    if !decode.prompt.is_empty() {
        let valid_prompt: Vec<u32> = decode
            .prompt
            .iter()
            .filter_map(|&t| u32::try_from(t).ok().filter(|&id| id < END))
            .take(MAX_PROMPT_TOKENS)
            .collect();
        if !valid_prompt.is_empty() {
            prefix.push(START_OF_PREV);
            prefix.extend(valid_prompt);
        }
    }
    prefix.push(START);

    let mut pos = 0usize;
    let mut scores_buf = Vec::with_capacity(VOCAB_SIZE);
    for &tok in &prefix {
        let raw = engine.step(i32::try_from(tok).map_err(|e| e.to_string())?, pos)?;
        pos += 1;
        if tok == START {
            scores_buf.clear();
            scores_buf.extend_from_slice(&raw[..VOCAB_SIZE]);
        }
    }

    // After START: read no-speech probability and (when detecting) the highest-scoring language.
    let no_speech = prob_of(&scores_buf, NO_SPEECH as usize);
    let lang_id = match explicit_lang {
        Some(id) => id,
        None => detect_language(&scores_buf),
    };
    let lang_token =
        lang::token_of(lang_id).ok_or_else(|| "Invalid detected language".to_owned())?;
    let task_token = if decode.translate {
        TRANSLATE
    } else {
        TRANSCRIBE
    };

    // Feed language token, then task token; logits after task_token predict the first output token.
    let _ = engine.step(i32::try_from(lang_token).map_err(|e| e.to_string())?, pos)?;
    pos += 1;
    let first_logits = engine.step(i32::try_from(task_token).map_err(|e| e.to_string())?, pos)?;
    pos += 1;

    // Limit timestamps to audio duration + 1.0 s slack (clamped to 30.00 s) so Whisper does not
    // jump deep into zero-padded silence at the tail of a short clip.
    let audio_ts_steps =
        u32::try_from(samples.len().min(30 * SAMPLE_RATE).div_ceil(320)).unwrap_or(1_500);
    let last_vocab = u32::try_from(VOCAB_SIZE - 1).unwrap_or(u32::MAX);
    let max_ts = (TIMESTAMP_BEGIN + audio_ts_steps + 50).min(last_vocab);
    let max_initial_ts = (TIMESTAMP_BEGIN + MAX_INITIAL_TIMESTAMP_INDEX).min(max_ts);

    let max_generated = if decode.preview {
        (samples.len() * PREVIEW_TOKENS_PER_SECOND / SAMPLE_RATE + 16)
            .min((CONTEXT - 1).saturating_sub(pos))
    } else {
        (CONTEXT - 1).saturating_sub(pos)
    };

    let mut generated: Vec<(u32, f32)> = Vec::new();
    let mut last_timestamp: Option<u32> = None;
    let mut current_logits = first_logits[..VOCAB_SIZE].to_vec();

    while generated.len() < max_generated {
        let (next_tok, logprob) = select_next_token(
            &mut current_logits,
            &generated,
            last_timestamp,
            max_initial_ts,
            max_ts,
            decode.preview,
        );
        if next_tok == END {
            break;
        }
        if next_tok >= TIMESTAMP_BEGIN {
            last_timestamp = Some(next_tok);
        }
        generated.push((next_tok, logprob));

        if generated.len() >= max_generated || pos >= CONTEXT - 1 {
            break;
        }
        let raw = engine.step(i32::try_from(next_tok).map_err(|e| e.to_string())?, pos)?;
        pos += 1;
        current_logits.copy_from_slice(&raw[..VOCAB_SIZE]);
    }

    let duration_cs = i64::try_from(samples.len()).unwrap_or(0) * 100
        / i64::try_from(SAMPLE_RATE).unwrap_or(16_000);
    let segments = build_segments(&generated, vocab, no_speech, duration_cs);
    Ok((segments, lang_id))
}

/// Apply OpenAI Whisper's timestamp grammar rules and return `(best_token, logprob)`.
fn select_next_token(
    logits: &mut [f32],
    generated: &[(u32, f32)],
    last_timestamp: Option<u32>,
    max_initial_ts: u32,
    max_ts: u32,
    single_segment: bool,
) -> (u32, f32) {
    // 1. Suppress permanently forbidden tokens, NO_TIMESTAMPS, and all language tokens.
    for &tok in &FORBIDDEN {
        logits[tok as usize] = f32::NEG_INFINITY;
    }
    for val in &mut logits[(lang::LANG_BASE as usize)..(TRANSCRIBE as usize)] {
        *val = f32::NEG_INFINITY;
    }
    logits[NO_TIMESTAMPS as usize] = f32::NEG_INFINITY;

    // 2. Suppress timestamps beyond the audio window.
    for val in &mut logits[(max_ts as usize + 1)..] {
        *val = f32::NEG_INFINITY;
    }

    // 3. Enforce OpenAI Whisper's timestamp pairing & monotonicity rules.
    if generated.is_empty() {
        // First generated token must be an opening timestamp in [0.00 s, max_initial_ts].
        for val in &mut logits[..(TIMESTAMP_BEGIN as usize)] {
            *val = f32::NEG_INFINITY;
        }
        for val in &mut logits[(max_initial_ts as usize + 1)..] {
            *val = f32::NEG_INFINITY;
        }
    } else {
        let last = generated[generated.len() - 1].0;
        let last_was_ts = last >= TIMESTAMP_BEGIN;
        let penultimate_was_ts =
            generated.len() < 2 || generated[generated.len() - 2].0 >= TIMESTAMP_BEGIN;

        if generated.len() == 1 {
            // Right after the opening timestamp, suppress bare leading space.
            logits[BLANK_SPACE_TOKEN as usize] = f32::NEG_INFINITY;
        }

        if last_was_ts {
            if penultimate_was_ts {
                // Just emitted opening timestamp (or [end_ts, start_ts]): next must be non-timestamp.
                for val in &mut logits[(TIMESTAMP_BEGIN as usize)..] {
                    *val = f32::NEG_INFINITY;
                }
            } else if single_segment {
                // Preview mode ends after the first closing timestamp (`single_segment(true)`).
                return (END, 0.0);
            } else {
                // Just emitted [text, end_ts]: next must be END or a new start_ts >= last_ts.
                for val in &mut logits[..(END as usize)] {
                    *val = f32::NEG_INFINITY;
                }
            }
        }

        if let Some(prev_ts) = last_timestamp {
            let min_ts = if last_was_ts && !penultimate_was_ts {
                prev_ts
            } else {
                prev_ts.saturating_add(1)
            };
            let end_suppress = (min_ts as usize).min(logits.len());
            for val in &mut logits[(TIMESTAMP_BEGIN as usize)..end_suppress] {
                *val = f32::NEG_INFINITY;
            }
        }

        // OpenAI Whisper timestamp-sum rule: if total probability mass of all timestamp tokens
        // exceeds the single highest non-timestamp token, force a timestamp.
        let (max_logit, log_sum_exp) = log_sum_exp_stats(logits);
        if max_logit.is_finite() {
            let ts_lse = log_sum_exp_slice(&logits[(TIMESTAMP_BEGIN as usize)..]);
            let max_text = logits[..(TIMESTAMP_BEGIN as usize)]
                .iter()
                .copied()
                .fold(f32::NEG_INFINITY, f32::max);
            if ts_lse > max_text {
                for val in &mut logits[..(TIMESTAMP_BEGIN as usize)] {
                    *val = f32::NEG_INFINITY;
                }
            }
            let _ = log_sum_exp;
        }
    }

    // 4. Compute greedy argmax and its log-probability under the final masked distribution.
    let (best_idx, best_val) = logits
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .map_or((END as usize, f32::NEG_INFINITY), |(i, &v)| (i, v));

    let (_, lse) = log_sum_exp_stats(logits);
    let logprob = if best_val.is_finite() && lse.is_finite() {
        best_val - lse
    } else {
        0.0
    };
    #[expect(
        clippy::cast_possible_truncation,
        reason = "best_idx < VOCAB_SIZE (51_865)"
    )]
    (best_idx as u32, logprob)
}

fn detect_language(logits: &[f32]) -> i32 {
    let start = lang::LANG_BASE as usize;
    let end = start + lang::LANGUAGES.len();
    let best = logits[start..end]
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .map_or(0, |(i, _)| i);
    i32::try_from(best).unwrap_or(0)
}

fn prob_of(logits: &[f32], index: usize) -> f32 {
    let value = logits[index];
    let (_, lse) = log_sum_exp_stats(logits);
    if value.is_finite() && lse.is_finite() {
        (value - lse).exp().clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn log_sum_exp_stats(values: &[f32]) -> (f32, f32) {
    let max = values.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if !max.is_finite() {
        return (max, f32::NEG_INFINITY);
    }
    let sum: f64 = values
        .iter()
        .filter(|v| v.is_finite())
        .map(|&v| f64::from(v - max).exp())
        .sum();
    if sum <= 0.0 {
        return (max, f32::NEG_INFINITY);
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "log-sum-exp of finite logits fits in f32 precision"
    )]
    (max, max + (sum.ln() as f32))
}

fn log_sum_exp_slice(values: &[f32]) -> f32 {
    log_sum_exp_stats(values).1
}

fn ts_to_cs(token: u32) -> i64 {
    i64::from(token.saturating_sub(TIMESTAMP_BEGIN)) * 2
}

/// Group timestamp-delimited generated tokens into `RawSegment`s.
fn build_segments(
    generated: &[(u32, f32)],
    vocab: &Vocabulary,
    no_speech: f32,
    duration_cs: i64,
) -> Vec<RawSegment> {
    let mut segments = Vec::new();
    let mut seg_start: Option<u32> = None;
    let mut text_tokens: Vec<u32> = Vec::new();
    let mut lp_sum = 0.0_f32;
    let mut lp_count = 0usize;

    for &(tok, lp) in generated {
        if tok >= TIMESTAMP_BEGIN {
            if text_tokens.is_empty() {
                seg_start = Some(tok);
            } else {
                let start_cs = ts_to_cs(seg_start.unwrap_or(TIMESTAMP_BEGIN));
                let end_cs = ts_to_cs(tok).max(start_cs);
                let text = vocab.decode(&text_tokens);
                let mean_logprob = if lp_count > 0 {
                    lp_sum / (lp_count as f32)
                } else {
                    0.0
                };
                if !text.trim().is_empty() {
                    segments.push(RawSegment {
                        text,
                        start_cs,
                        end_cs,
                        no_speech,
                        mean_logprob,
                    });
                }
                text_tokens.clear();
                lp_sum = 0.0;
                lp_count = 0;
                seg_start = None;
            }
        } else if tok < END {
            text_tokens.push(tok);
            lp_sum += lp;
            lp_count += 1;
        }
    }

    if !text_tokens.is_empty() {
        let start_cs = ts_to_cs(seg_start.unwrap_or(TIMESTAMP_BEGIN));
        let end_cs = duration_cs.max(start_cs);
        let text = vocab.decode(&text_tokens);
        let mean_logprob = if lp_count > 0 {
            lp_sum / (lp_count as f32)
        } else {
            0.0
        };
        if !text.trim().is_empty() {
            segments.push(RawSegment {
                text,
                start_cs,
                end_cs,
                no_speech,
                mean_logprob,
            });
        }
    }

    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fake NPU engine that records fed tokens and returns scripted peak logits at each step.
    struct FakeEngine {
        fed: Vec<(i32, usize)>,
        script: Vec<Vec<(u32, f32)>>,
        logits: Vec<f32>,
    }

    impl FakeEngine {
        fn new(script: Vec<Vec<(u32, f32)>>) -> Self {
            Self {
                fed: Vec::new(),
                script,
                logits: vec![-10.0; VOCAB_SIZE],
            }
        }
    }

    impl StepEngine for FakeEngine {
        fn encode(&mut self, _mel_f16: &[u16]) -> Result<(), String> {
            self.fed.clear();
            Ok(())
        }

        fn step(&mut self, token: i32, position: usize) -> Result<&[f32], String> {
            let idx = self.fed.len();
            self.fed.push((token, position));
            self.logits.fill(-20.0);
            if let Some(peaks) = self.script.get(idx) {
                for &(tok, score) in peaks {
                    self.logits[tok as usize] = score;
                }
            } else {
                self.logits[END as usize] = 10.0;
            }
            Ok(&self.logits)
        }
    }

    #[test]
    fn detects_language_translates_and_splits_timed_segments() {
        let vocab = Vocabulary::load().unwrap();
        let mel = MelExtractor::new();
        let hello = u32::try_from(vocab.encode(" Hello")[0]).unwrap();
        let world = u32::try_from(vocab.encode(" world")[0]).unwrap();
        let next = u32::try_from(vocab.encode(" Next")[0]).unwrap();

        // Steps:
        // 0: START -> peaks on French (50265) + low no_speech
        // 1: LANG(fr) -> ignored
        // 2: TRANSLATE -> opening ts <|0.00|> (50364)
        // 3: <|0.00|> -> " Hello"
        // 4: " Hello" -> " world."
        // 5: " world." -> closing ts <|2.00|> (50364 + 100)
        // 6: <|2.00|> -> opening ts <|2.00|> (50364 + 100)
        // 7: <|2.00|> -> " Next."
        // 8: " Next." -> closing ts <|4.00|> (50364 + 200)
        // 9: <|4.00|> -> END
        let mut engine = FakeEngine::new(vec![
            vec![(50_265, 12.0), (50_259, 4.0)],
            vec![],
            vec![(TIMESTAMP_BEGIN, 10.0)],
            vec![(hello, 10.0)],
            vec![(world, 10.0)],
            vec![(TIMESTAMP_BEGIN + 100, 10.0)],
            vec![(TIMESTAMP_BEGIN + 100, 10.0)],
            vec![(next, 10.0)],
            vec![(TIMESTAMP_BEGIN + 200, 10.0)],
            vec![(END, 10.0)],
        ]);

        let decode = Decode {
            language: None,
            translate: true,
            threads: 4,
            prompt: vec![],
            preview: false,
        };
        let samples = vec![0.0_f32; 5 * SAMPLE_RATE];
        let (segments, lang_id) = run(&mut engine, &mel, &vocab, &decode, &samples).unwrap();

        assert_eq!(lang_id, 6); // French
        assert_eq!(engine.fed[0], (START.cast_signed(), 0));
        assert_eq!(engine.fed[1], (50_265, 1));
        assert_eq!(engine.fed[2], (TRANSLATE.cast_signed(), 2));
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].text, " Hello world");
        assert_eq!((segments[0].start_cs, segments[0].end_cs), (0, 200));
        assert!(segments[0].no_speech < 0.01);
        assert!(segments[0].mean_logprob > -0.1);
        assert_eq!(segments[1].text, " Next");
        assert_eq!((segments[1].start_cs, segments[1].end_cs), (200, 400));
    }

    #[test]
    fn feeds_prompt_before_start_and_stops_preview_after_first_segment() {
        let vocab = Vocabulary::load().unwrap();
        let mel = MelExtractor::new();
        let prompt_tokens = vocab.encode("IWAC");
        let hi = u32::try_from(vocab.encode(" Hi")[0]).unwrap();

        // Prefix: START_OF_PREV, ...prompt_tokens, START, en, TRANSCRIBE
        let mut script = vec![vec![]; 1 + prompt_tokens.len() + 2];
        // After TRANSCRIBE -> <|0.00|>
        script.push(vec![(TIMESTAMP_BEGIN, 10.0)]);
        script.push(vec![(hi, 10.0)]);
        // Closing ts <|1.00|>: preview must stop right after without emitting a second segment!
        script.push(vec![(TIMESTAMP_BEGIN + 50, 10.0)]);
        script.push(vec![(TIMESTAMP_BEGIN + 50, 10.0)]);

        let mut engine = FakeEngine::new(script);
        let decode = Decode {
            language: Some("en".into()),
            translate: false,
            threads: 4,
            prompt: prompt_tokens.clone(),
            preview: true,
        };
        let (segments, lang_id) = run(
            &mut engine,
            &mel,
            &vocab,
            &decode,
            &vec![0.0_f32; 2 * SAMPLE_RATE],
        )
        .unwrap();
        assert_eq!(lang_id, 0);
        assert_eq!(engine.fed[0].0, START_OF_PREV.cast_signed());
        assert_eq!(engine.fed[1].0, prompt_tokens[0]);
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].text, " Hi");
        assert_eq!((segments[0].start_cs, segments[0].end_cs), (0, 100));
    }

    #[test]
    fn enforces_monotonic_timestamps_and_reports_no_speech_probability() {
        let vocab = Vocabulary::load().unwrap();
        let mel = MelExtractor::new();
        let tok = u32::try_from(vocab.encode(" Test")[0]).unwrap();

        // High NO_SPEECH logit after START (~0.99 probability).
        let mut engine = FakeEngine::new(vec![
            vec![(NO_SPEECH, 20.0)],
            vec![],
            vec![(TIMESTAMP_BEGIN + 20, 10.0)],
            vec![(tok, 10.0)],
            // Try to emit an earlier timestamp (10 < 20): rules must forbid it and pick 25 instead.
            vec![(TIMESTAMP_BEGIN + 10, 15.0), (TIMESTAMP_BEGIN + 25, 10.0)],
            vec![(END, 10.0)],
        ]);
        let decode = Decode {
            language: Some("en".into()),
            translate: false,
            threads: 4,
            prompt: vec![],
            preview: false,
        };
        let (segments, _) = run(
            &mut engine,
            &mel,
            &vocab,
            &decode,
            &vec![0.0_f32; 3 * SAMPLE_RATE],
        )
        .unwrap();
        assert_eq!(segments.len(), 1);
        assert_eq!((segments[0].start_cs, segments[0].end_cs), (40, 50));
        assert!(
            segments[0].no_speech > 0.9,
            "no_speech={}",
            segments[0].no_speech
        );
    }
}
