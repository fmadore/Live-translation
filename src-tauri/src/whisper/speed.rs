//! How fast a model transcribes on this computer, so that the operator can choose one that keeps up
//! ("Test this computer").
//!
//! The rehearsal's English recording is read as a live source's audio is, in the same windows, only
//! as fast as they are decoded: on the processor, and on the graphics processor where the model can
//! use one. Nothing is captured, shown or kept, and nothing leaves the computer. What the results
//! mean for a session is the interface's to say (`src/lib/computerTest.ts`).

use std::time::{Duration, Instant};

use anyhow::Result;
use helper_common::threads::Threads;
use serde::Serialize;
use tauri::AppHandle;
use tokio_util::sync::CancellationToken;

use super::backend::{self, LoadedModel};
use super::engine::Decode;
use super::models::ModelId;
use super::pipeline::{self, Said, Task, transcribe};
use super::reconcile::normalise;
use super::spool::{Spool, TimedChunk};
use crate::audio::fixture;
use crate::types::DemoLanguage;

/// The most time a model gets for the recording, which lasts 21 seconds. One that is not done by
/// then could not follow a speaker, and how much too slow it is matters to nobody.
const LONGEST: Duration = Duration::from_secs(25);

/// The most time for finding out how many threads are quickest, and for one try.
const SEARCH: Duration = Duration::from_secs(6);

/// A count of threads this much slower than the quickest is as good, when it is lower: what it
/// leaves is for other programs, and for the battery.
const AS_GOOD: f64 = 1.1;

/// What the recording says (`scripts/generate-rehearsal-fixtures.ps1`).
const RECORDING: &str = "This is a rehearsal recording for the live caption system. A speaker is \
    presenting to an audience, and every sentence is transcribed and shown on screen as it is \
    spoken. Captions appear a moment after the words, and are corrected once the sentence becomes \
    clear. Use this recording to check the overlay before the room fills up.";

/// How long a model took for how much of the recording: none of it, when it was not even done with
/// the first window in time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Timed {
    pub audio_ms: u64,
    pub took_ms: u64,
}

/// What the test of one model found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Speed {
    pub processor: Timed,
    /// `None` when it was not to be tried, or there is none that the model can use.
    pub graphics: Option<OnGraphics>,
    /// The most threads to decode a window with on this processor; `None` when that could not be
    /// told, for a model too slow to try several or beside a busy program.
    pub threads: Option<i32>,
    /// Other programs kept part of the processor to themselves, so all this can be better.
    pub busy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OnGraphics {
    pub timed: Timed,
    /// The graphics processor or NPU name from its driver; none on a Mac.
    pub device: Option<String>,
    /// True when timed on the Hexagon NPU helper (`backend == "npu"`).
    pub npu: bool,
    pub outcome: Outcome,
}

/// How the graphics processor did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    /// It wrote what the recording says, as far as it came in time.
    Right,
    /// It wrote something else. Some drivers compute wrongly and report no error.
    Wrong,
    /// It failed, and the processor took over, as it would in a session.
    Failed,
}

/// What to test a model with: the operator's setup, as far as it changes how long a window takes.
#[derive(Debug, Clone, Copy)]
pub struct Setup {
    /// Try the graphics processor too.
    pub graphics: bool,
    /// The language of every window is to be detected, which takes a pass of its own.
    pub detecting: bool,
    /// The most threads, when an earlier test has found them out.
    pub threads: Option<i32>,
}

/// Time `model`. `None` once `abort` has fired.
pub fn measure(
    app: &AppHandle,
    model: ModelId,
    setup: Setup,
    abort: &CancellationToken,
) -> Result<Option<Speed>> {
    let samples = fixture::rehearsal(app, DemoLanguage::En)?;
    let measured = (|| {
        let busy = other_programs_are_busy();
        let load = |graphics| backend::load(app, model, graphics, abort);
        let on_processor = load(false)?;
        // Cohere's helper can be ended at any moment, and does not need the look ahead.
        let hopeless = !model.is_cohere()
            && is_hopeless(&on_processor, &samples, setup.threads, LONGEST, abort);
        let threads = setup.threads.or_else(|| {
            (!busy && !hopeless)
                .then(|| quickest_threads(&on_processor, &samples, abort))
                .flatten()
        });
        let setup = Setup { threads, ..setup };
        let processor = if hopeless {
            Timed::default()
        } else {
            time(&on_processor, &samples, setup, LONGEST, abort)?.0
        };
        // Two models at once may be more than the computer has memory for.
        drop(on_processor);
        let graphics = if setup.graphics && !model.is_cohere() {
            on_graphics(&*load(true)?, &samples, setup, abort)?
        } else {
            None
        };
        Ok(Speed {
            processor,
            graphics,
            threads,
            busy,
        })
    })();
    // A model that was told to stop ends with an error, or with less than it was given.
    if abort.is_cancelled() {
        return Ok(None);
    }
    measured.map(Some)
}

/// Whether `model` would not be done with the first window within `limit`, going by a preview of it
/// (`preview.rs`), which takes a third of the time at most.
///
/// Whisper reads a window in one go that nothing can interrupt, and a large model takes most of a
/// minute for it on a slow computer: far longer than `limit`, and as long for whoever wants to stop
/// the test. This tells sooner.
fn is_hopeless(
    model: &LoadedModel,
    samples: &[f32],
    threads: Option<i32>,
    limit: Duration,
    abort: &CancellationToken,
) -> bool {
    let decode = spoken_english(threads.unwrap_or_else(pipeline::default_threads), true);
    let began = Instant::now();
    model.preview(&decode, &samples[..OPENING], limit / 3, abort);
    began.elapsed() > limit / 3
}

/// Time `model`, which was to be loaded on the graphics processor. `None` when that was not to be.
fn on_graphics(
    model: &LoadedModel,
    samples: &[f32],
    setup: Setup,
    abort: &CancellationToken,
) -> Result<Option<OnGraphics>> {
    let on_it = || model.engine().backend != "cpu";
    if !on_it() {
        return Ok(None);
    }
    let engine = model.engine();
    let device = engine.device;
    let npu = engine.backend == "npu";
    // The driver makes ready what the first window needs, which no session does twice.
    model.decode(&spoken_english(4, false), &samples[..OPENING], abort)?;
    // One that fails is replaced by the processor, whose time is known already.
    let (timed, text) = if on_it() {
        time(model, samples, setup, LONGEST, abort)?
    } else {
        Default::default()
    };
    Ok(Some(OnGraphics {
        timed,
        device,
        npu,
        outcome: if on_it() {
            judge(&text, timed, samples)
        } else {
            Outcome::Failed
        },
    }))
}

/// Whether what was written in the time that `timed` says is right. One that was not even done with
/// the first window in time wrote nothing to go by: too slow, as its time says, but not wrong.
fn judge(text: &str, timed: Timed, samples: &[f32]) -> Outcome {
    if timed.audio_ms == 0 || says_what_was_said(text, timed, samples) {
        Outcome::Right
    } else {
        Outcome::Wrong
    }
}

/// Transcribe the recording as a session would, but no longer than `limit`: how long it took, and
/// what was written.
pub(super) fn time(
    model: &LoadedModel,
    samples: &[f32],
    setup: Setup,
    limit: Duration,
    abort: &CancellationToken,
) -> Result<(Timed, String)> {
    let spool = Spool::new()?;
    for chunk in as_spoken(samples) {
        spool.push(&chunk)?;
    }
    spool.finish();
    let within = abort.child_token();
    let timer = tauri::async_runtime::spawn({
        let within = within.clone();
        async move {
            tokio::time::sleep(limit).await;
            within.cancel();
        }
    });
    let task = Task {
        language: (!setup.detecting).then_some("en"),
        threads: setup.threads,
        ..Task::default()
    };
    let mut text = String::new();
    let mut timed = Timed::default();
    let began = Instant::now();
    let write = |said: Said<'_>| {
        text.push_str(said.text);
        text.push(' ');
    };
    let ran = transcribe(model, &task, &spool, &within, write, || {
        timed = Timed {
            audio_ms: spool.reached_ms(),
            took_ms: u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX),
        };
    });
    timer.abort();
    ran?;
    Ok((timed, text))
}

/// 16 kHz samples as a source delivers them: a tenth of a second at a time, in 16-bit PCM.
pub(super) fn as_spoken(samples: &[f32]) -> impl Iterator<Item = TimedChunk> {
    (0..)
        .step_by(100)
        .zip(samples.chunks(1600))
        .map(|(start_ms, chunk)| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "the samples are 16-bit PCM over 32768, so this restores them exactly"
            )]
            let pcm = |sample: &f32| ((*sample * 32768.0) as i16).to_le_bytes();
            TimedChunk {
                start_ms,
                pcm: chunk.iter().flat_map(pcm).collect(),
            }
        })
}

/// The part of the recording that threads are tried on: its first eight seconds.
const OPENING: usize = 8 * 16_000;

fn spoken_english(threads: i32, preview: bool) -> Decode {
    Decode {
        language: Some("en".into()),
        threads,
        preview,
        ..Decode::default()
    }
}

/// Whether other programs leave fewer cores than a window takes threads.
fn other_programs_are_busy() -> bool {
    let mut threads = Threads::default();
    std::thread::sleep(Duration::from_millis(400));
    threads.room() < pipeline::default_threads()
}

/// How many threads this processor is best given, or `None` when that took too long to tell. More
/// are not always quicker: they wait for one another, share the memory, some processors have slow
/// cores beside the fast ones, and Windows 11 on Snapdragon/hybrid laptops may keep part of the
/// processor parked. Capping the probe at the cores the OS actually unparks (`unparkable_cores`)
/// avoids stalling whisper.cpp's uninterruptible encoder on a parked-core cliff.
pub(super) fn quickest_threads(
    model: &LoadedModel,
    samples: &[f32],
    abort: &CancellationToken,
) -> Option<i32> {
    let logical = std::thread::available_parallelism().map_or(2, usize::from);
    let mut counts = pipeline::threads_to_try(logical);
    if let Some(&most) = counts.last() {
        let cap = helper_common::threads::unparkable_cores(most);
        counts.retain(|&count| count <= cap);
        if counts.last().is_none_or(|&last| last < cap) {
            counts.push(cap);
        }
    }
    quickest_among(model, samples, &counts, abort)
}

/// Measure `counts` in ascending order, then re-measure those that succeeded while half the budget
/// remains. If a higher count times out (without `abort`), keep what the lower counts already
/// measured instead of discarding the search.
fn quickest_among(
    model: &LoadedModel,
    samples: &[f32],
    counts: &[i32],
    abort: &CancellationToken,
) -> Option<i32> {
    let began = Instant::now();
    let mut times = Vec::new();
    let mut tried = Vec::new();
    for &count in counts {
        let Some(left) = SEARCH.checked_sub(began.elapsed()) else {
            break;
        };
        let started = Instant::now();
        let decode = spoken_english(count, true);
        if model
            .preview(&decode, &samples[..OPENING], left, abort)
            .is_none()
        {
            if abort.is_cancelled() {
                return None;
            }
            break;
        }
        times.push((count, started.elapsed()));
        tried.push(count);
    }
    for &count in &tried {
        if began.elapsed() > SEARCH / 2 {
            break;
        }
        let Some(left) = SEARCH.checked_sub(began.elapsed()) else {
            break;
        };
        let started = Instant::now();
        let decode = spoken_english(count, true);
        if model
            .preview(&decode, &samples[..OPENING], left, abort)
            .is_none()
        {
            if abort.is_cancelled() {
                return None;
            }
            break;
        }
        times.push((count, started.elapsed()));
    }
    fewest_as_good(&times)
}

/// The lowest count of threads that was about as quick as the quickest one.
fn fewest_as_good(times: &[(i32, Duration)]) -> Option<i32> {
    let quickest = times.iter().map(|(_, took)| *took).min()?;
    let good = times
        .iter()
        .filter(|(_, took)| took.as_secs_f64() <= quickest.as_secs_f64() * AS_GOOD);
    good.map(|(count, _)| *count).min()
}

/// Whether `text`, written of as much of the recording as `timed` says, has at least half of the
/// words that were said in it, in their order, and not as many others. Tiny gets nine in ten right.
pub(super) fn says_what_was_said(text: &str, timed: Timed, samples: &[f32]) -> bool {
    let words = |text: &str| -> Vec<String> {
        let words = text.split_whitespace().map(normalise);
        words.filter(|word| !word.is_empty()).collect()
    };
    let (said, written) = (words(RECORDING), words(text));
    // The longest list of words that both have in the same order.
    let mut common = vec![0_usize; said.len() + 1];
    for word in &written {
        let mut before = 0;
        for (i, spoken) in said.iter().enumerate() {
            let here = common[i + 1];
            common[i + 1] = if word == spoken {
                before + 1
            } else {
                here.max(common[i])
            };
            before = here;
        }
    }
    let whole_ms = (samples.len() / 16).max(1);
    let heard_ms = usize::try_from(timed.audio_ms).unwrap_or(whole_ms);
    let expected = said.len() * heard_ms.min(whole_ms) / whole_ms;
    expected > 0 && common[said.len()] * 2 >= expected.max(written.len())
}

#[cfg(test)]
mod tests {
    use super::super::backend::Decoded;
    use super::super::reconcile::RawSegment;
    use super::*;

    const SETUP: Setup = Setup {
        graphics: false,
        detecting: false,
        threads: None,
    };

    /// Twenty seconds of a steady tone: speech, to a model without speech detection.
    fn recording() -> Vec<f32> {
        #[expect(clippy::cast_precision_loss, reason = "a small count")]
        let tone = |i: i32| (i as f32 * 0.2).sin() * 0.3;
        (0..20 * 16_000).map(tone).collect()
    }

    fn a_line(end_cs: i64) -> Decoded {
        Decoded {
            segments: vec![RawSegment {
                text: "every sentence is transcribed".into(),
                start_cs: 0,
                end_cs,
                no_speech: 0.0,
                mean_logprob: -0.1,
            }],
            language: 0,
        }
    }

    #[test]
    fn a_model_is_timed_over_the_whole_recording() {
        let model = LoadedModel::scripted(Box::new(|decode, _| {
            assert_eq!(decode.language.as_deref(), Some("en"));
            assert_eq!(decode.threads, 3);
            std::thread::sleep(Duration::from_millis(20));
            Some(a_line(900))
        }));
        let setup = Setup {
            threads: Some(3),
            ..SETUP
        };
        let abort = CancellationToken::new();
        let (timed, text) = time(&model, &recording(), setup, LONGEST, &abort).unwrap();
        assert_eq!(timed.audio_ms, 20_000);
        assert!((40..20_000).contains(&timed.took_ms), "{timed:?}");
        assert!(text.contains("every sentence is transcribed"), "{text}");
    }

    #[test]
    fn a_model_that_is_too_slow_is_timed_over_what_it_was_done_with() {
        let mut windows = 0;
        let model = LoadedModel::scripted(Box::new(move |decode, _| {
            // Nothing to say which language it is.
            assert_eq!(decode.language, None);
            windows += 1;
            std::thread::sleep(Duration::from_millis(if windows == 1 { 10 } else { 600 }));
            (windows == 1).then(|| a_line(900))
        }));
        let setup = Setup {
            detecting: true,
            ..SETUP
        };
        let limit = Duration::from_millis(300);
        let abort = CancellationToken::new();
        let (timed, _) = time(&model, &recording(), setup, limit, &abort).unwrap();
        assert!((5_000..=10_000).contains(&timed.audio_ms), "{timed:?}");
        assert!(timed.took_ms < 300, "{timed:?}");
        assert!(
            !abort.is_cancelled(),
            "the limit is not the operator's Stop"
        );

        let nothing = LoadedModel::scripted(Box::new(|_, _| {
            std::thread::sleep(Duration::from_millis(100));
            None
        }));
        let limit = Duration::from_millis(50);
        let (timed, _) = time(&nothing, &recording(), SETUP, limit, &abort).unwrap();
        assert_eq!(timed, Timed::default());
    }

    /// The operator would wait most of a minute for it to be done with a window.
    #[test]
    fn a_model_that_is_far_too_slow_is_told_by_a_preview() {
        let abort = CancellationToken::new();
        let takes = |ms| {
            let model = LoadedModel::scripted(Box::new(move |decode, samples| {
                assert!(decode.preview && decode.threads == 5);
                assert_eq!(samples.len(), OPENING);
                std::thread::sleep(Duration::from_millis(ms));
                Some(a_line(800))
            }));
            let limit = Duration::from_millis(900);
            is_hopeless(&model, &recording(), Some(5), limit, &abort)
        };
        assert!(takes(400));
        assert!(!takes(1));
    }

    #[test]
    fn as_few_threads_as_are_about_as_quick_as_the_quickest() {
        let ms = |times: &[(i32, u64)]| {
            let times: Vec<_> = times
                .iter()
                .map(|&(count, ms)| (count, Duration::from_millis(ms)))
                .collect();
            fewest_as_good(&times)
        };
        // Each thread helps.
        assert_eq!(ms(&[(8, 300), (6, 390), (4, 560)]), Some(8));
        // The last two hardly do, and a slow first try is made good by the second.
        assert_eq!(ms(&[(8, 700), (6, 430), (4, 600), (8, 400)]), Some(6));
        // Slow cores hold the others up.
        assert_eq!(ms(&[(8, 520), (6, 390), (4, 480)]), Some(6));
        assert_eq!(ms(&[]), None);
    }

    #[test]
    fn the_threads_are_tried_on_a_model_that_is_quick_enough() {
        let abort = CancellationToken::new();
        let quick = LoadedModel::scripted(Box::new(|decode, samples| {
            assert!(decode.preview);
            assert_eq!(samples.len(), OPENING);
            // Wide gap so VM scheduler jitter under parallel `cargo test` cannot invert the order.
            let delay = match decode.threads {
                8.. => 5,
                6.. => 120,
                4.. => 220,
                _ => 320,
            };
            std::thread::sleep(Duration::from_millis(delay));
            Some(a_line(800))
        }));
        assert_eq!(
            quickest_among(&quick, &recording(), &[2, 4, 6, 8], &abort),
            Some(8)
        );
        let logical = std::thread::available_parallelism().map_or(2, usize::from);
        let most = pipeline::threads_to_try(logical).into_iter().max().unwrap();
        let chosen = quickest_threads(&quick, &recording(), &abort).unwrap();
        assert!((1..=most).contains(&chosen), "{chosen} not in 1..={most}");
        // One that gave up on even the smallest count says nothing about threads.
        let slow = LoadedModel::scripted(Box::new(|_, _| None));
        assert_eq!(quickest_threads(&slow, &recording(), &abort), None);
    }

    #[test]
    fn a_high_thread_count_that_times_out_keeps_the_lower_ones() {
        let abort = CancellationToken::new();
        // Simulates a 12-core Snapdragon where 3, 4, 6 scale cleanly and 8+ stall and time out.
        let cliff = LoadedModel::scripted(Box::new(|decode, _| {
            if decode.threads > 6 {
                return None;
            }
            let delay = match decode.threads {
                6 => 5,
                4 => 140,
                _ => 240,
            };
            std::thread::sleep(Duration::from_millis(delay));
            Some(a_line(800))
        }));
        assert_eq!(
            quickest_among(&cliff, &recording(), &[3, 4, 6, 8, 11], &abort),
            Some(6)
        );
    }

    #[test]
    fn a_transcript_is_right_when_most_of_its_words_were_said() {
        let right = |text: &str, seconds: u64| {
            let timed = Timed {
                audio_ms: seconds * 1000,
                took_ms: 100,
            };
            says_what_was_said(text, timed, &recording())
        };
        assert!(right(RECORDING, 20));
        // Cut short, and with Tiny's mistakes.
        let beginning = "This is a rehearsal recording for the life captions system, a speaker is \
                         presented to an audience.";
        assert!(right(beginning, 7));
        assert!(!right(beginning, 20), "most of it is missing");
        // What a driver that computes wrongly makes of it.
        assert!(!right("the the the the the the of of of", 20));
        assert!(!right("!!!!!!!!", 20));
        assert!(!right("", 20));
        assert!(!right("", 0));
    }

    /// The operator is told to do without a graphics processor that writes the wrong words, so one
    /// that wrote none in time must not count as one.
    #[test]
    fn a_graphics_processor_that_is_too_slow_is_not_a_wrong_one() {
        let wrote = |text: &str, timed| judge(text, timed, &recording());
        let whole = Timed {
            audio_ms: 20_000,
            took_ms: 100,
        };
        assert_eq!(wrote(RECORDING, whole), Outcome::Right);
        assert_eq!(wrote("the the the the of of of", whole), Outcome::Wrong);
        assert_eq!(wrote("", whole), Outcome::Wrong);
        assert_eq!(wrote("", Timed::default()), Outcome::Right);
    }
}
