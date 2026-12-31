//! A local source's pipeline: capture written to the spool, the spool cut into windows, each
//! window decoded and reconciled into captions, what is spoken meanwhile previewed, and how the
//! source ended reported.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use tauri::Emitter;
use tokio::sync::mpsc::Receiver;
use tokio_util::sync::CancellationToken;

use super::backend::LoadedModel;
use super::engine;
use super::language::Languages;
use super::preview;
use super::prompt::Prompt;
use super::reconcile::{Reconciler, unspaced, without_invented_stop};
use super::segment::{AtPauses, FindPauses, Segmenter, SoFar, Window};
use super::spool::{Next, Spool, TimedChunk};
use super::validate_language;
use crate::errors::{AppError, id};
use crate::realtime::{Events, PauseRx, TurnCounter};
use crate::session::RunEvents;
use crate::sync::lock;
use crate::types::{Caption, Origin, Provider, SessionState, StatusUpdate, events};

/// Input quiet for this long releases whatever audio is held, so the last words before Pause,
/// or before a call goes silent, are captioned now rather than when audio resumes.
const IDLE: Duration = Duration::from_secs(1);

/// A backlog beyond this switches to long windows; see `segment::LONG_WINDOW`.
const LONG_WINDOW_BACKLOG_MS: u64 = 30_000;

/// The most threads a window is decoded with; other programs and Windows core parking may leave
/// cores for fewer (`helper_common::threads`). ggml's workers busy-wait between operations, so a
/// thread per hardware thread starves capture and the interface, and beyond about eight these small
/// models stop getting faster. x64 processors are assumed to have SMT: half the logical processors
/// is one thread per core, and the sibling hardware threads absorb capture and the interface.
/// Windows-on-ARM has no SMT, yet Windows 11's Balanced power plan on Snapdragon laptops keeps half
/// the cores parked even under multi-thread load (6 of 12 on X Elite), and whisper.cpp's encoder
/// cannot be aborted mid-pass if given more threads than unparked cores; half the logical
/// processors stays within the unparked cores from the first window, while Test this computer tries
/// higher counts if the machine unparks more. Non-Windows ARM64 leaves one core free instead.
pub(super) fn inference_threads(logical: usize) -> i32 {
    let threads = if cfg!(any(windows, target_arch = "x86_64")) {
        logical / 2
    } else {
        logical.saturating_sub(1)
    };
    i32::try_from(threads).unwrap_or(i32::MAX).clamp(1, 8)
}

/// `inference_threads`, on this computer.
pub(super) fn default_threads() -> i32 {
    inference_threads(std::thread::available_parallelism().map_or(2, usize::from))
}

/// The counts of threads that the test of the computer tries (`speed.rs`), from fewest to most:
/// half and three quarters of the usual count, the usual count, and one for each logical processor
/// but one. Ascending order ensures safe lower counts are measured first before probing higher
/// counts that may hit core-parking or contention cliffs.
pub(super) fn threads_to_try(logical: usize) -> Vec<i32> {
    let usual = inference_threads(logical);
    let most = i32::try_from(logical.saturating_sub(1)).unwrap_or(i32::MAX);
    let mut counts = vec![usual / 2, usual * 3 / 4, usual, most.min(12)];
    counts.retain(|&count| count > 0);
    counts.sort_unstable();
    counts.dedup();
    counts
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Progress {
    pub(super) origin: Origin,
    pub(super) pending_ms: u64,
    /// How far into its audio the captions have got. For a recording, the place in the file.
    pub(super) reached_ms: u64,
    /// Working through what is left, its input at an end. Taken back by the last report.
    pub(super) finalizing: bool,
}

fn progress(events: &impl LocalEvents, origin: Origin, spool: &Spool) {
    events.progress(Progress {
        origin,
        pending_ms: spool.pending_ms(),
        reached_ms: spool.reached_ms(),
        finalizing: spool.finalizing.load(Ordering::Relaxed),
    });
}

/// Where a local source's captions, statuses and backlog progress go: its run in production,
/// a recorder in the tests, so the pipeline's endings are tested without Tauri or a model.
pub(super) trait LocalEvents: Events + Clone + Send + 'static {
    fn progress(&self, progress: Progress);
}

impl LocalEvents for RunEvents {
    fn progress(&self, progress: Progress) {
        let _ = self.app.emit(events::WHISPER_PROGRESS, progress);
    }
}

pub struct LocalSession {
    pub events: RunEvents,
    pub model: Arc<LoadedModel>,
    pub language: Option<String>,
    /// Write English, whatever is spoken, rather than what was said in its own language.
    pub translate: bool,
    /// The session's names and terms, given to every window as its prompt.
    pub glossary: Vec<String>,
    /// The input is a recording, read as fast as it is transcribed.
    pub recording: bool,
    /// Show the words of a live window while they are being spoken.
    pub previews: bool,
    /// The most threads for a window, where the test of the computer found them out.
    pub threads: Option<i32>,
    pub origin: Origin,
    pub input: Receiver<TimedChunk>,
    pub spool: Arc<Spool>,
    pub capture_cancel: CancellationToken,
    pub abort: CancellationToken,
    /// Stop gave up on this source's capture thread: stop waiting for `input` to close.
    pub abandoned: CancellationToken,
    pub failure: Arc<Mutex<Option<AppError>>>,
    /// The session's pause, for the source's first status: a source continued by Whisper while
    /// the session is paused reports Paused, not Running.
    pub pause: PauseRx,
    /// The source's turn ids, which continue from the engine it had before.
    pub turns: TurnCounter,
}

pub async fn run(config: LocalSession) {
    let LocalSession {
        events: run,
        model,
        language,
        translate,
        glossary,
        recording,
        previews,
        threads,
        origin,
        input,
        spool,
        capture_cancel,
        abort,
        abandoned,
        failure,
        pause,
        turns,
    } = config;
    let app = run.app.clone();
    let _ = app.emit(events::WHISPER_ENGINE, model.engine());
    let pipeline = Pipeline {
        engine: if translate {
            Provider::WhisperTranslate
        } else {
            Provider::Whisper
        },
        events: run,
        origin,
        input,
        spool,
        capture_cancel,
        abort,
        abandoned,
        failure,
        pause,
    };
    drive(pipeline, move |spool, abort, emit, report| {
        transcribe(
            &model,
            &Task {
                language: language.as_deref(),
                translate,
                glossary: &glossary,
                recording,
                previews,
                threads,
                turns,
            },
            spool,
            abort,
            emit,
            &mut || {
                report();
                // The graphics processor failed on a window: say so once, whichever source
                // decoded it. The other source's report finds the flag already cleared.
                if model.engine_changed.swap(false, Ordering::Relaxed) {
                    let _ = app.emit(events::WHISPER_ENGINE, model.engine());
                }
            },
        )
    })
    .await;
}

/// The capture feeding a local source failed: how it did, as the operator should read it.
#[derive(Debug)]
struct CaptureFailed(AppError);

impl std::fmt::Display for CaptureFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for CaptureFailed {}

/// A local source without its model: everything `drive` needs besides the inference itself.
pub(super) struct Pipeline<E> {
    pub(super) engine: Provider,
    pub(super) events: E,
    pub(super) origin: Origin,
    pub(super) input: Receiver<TimedChunk>,
    pub(super) spool: Arc<Spool>,
    pub(super) capture_cancel: CancellationToken,
    pub(super) abort: CancellationToken,
    pub(super) abandoned: CancellationToken,
    pub(super) failure: Arc<Mutex<Option<AppError>>>,
    pub(super) pause: PauseRx,
}

/// One caption from the inference, its times in the session's milliseconds. One that is not final
/// is replaced by the next with its turn, and a final one without text takes it back.
pub(super) struct Said<'a> {
    pub(super) text: &'a str,
    pub(super) start_ms: u64,
    pub(super) end_ms: u64,
    pub(super) turn: u64,
    pub(super) final_: bool,
}

pub(super) type Emit<'a> = &'a mut dyn FnMut(Said<'_>);
/// Called after each window, to report the backlog.
pub(super) type Report<'a> = &'a mut dyn FnMut();

/// Write the input to the spool on one blocking worker, run `infer` over it on another, and
/// report how the source ended once both have: Idle after a full drain, or Error with why —
/// a failed write, a capture failure recorded on the spool, a failed or panicked inference, or
/// the operator discarding what was left. `infer` turns the spool into captions as `transcribe`
/// does, reading it until it ends or the abort token fires; the tests stand in for Whisper
/// with it.
pub(super) async fn drive<E: LocalEvents>(
    pipeline: Pipeline<E>,
    infer: impl FnOnce(&Spool, &CancellationToken, Emit<'_>, Report<'_>) -> Result<()> + Send + 'static,
) {
    let Pipeline {
        engine,
        events: app,
        origin,
        mut input,
        spool,
        capture_cancel,
        abort,
        abandoned,
        failure,
        pause,
    } = pipeline;
    {
        // Reported under the pause's read lock, so a pause sent meanwhile is reported after
        // this, by `SessionManager::set_paused`, and is the status that stands.
        let paused = pause.borrow();
        let state = if *paused {
            SessionState::Paused
        } else {
            SessionState::Running
        };
        app.status(StatusUpdate {
            engine: Some(engine),
            ..StatusUpdate::source(origin, state, None)
        });
    }
    let ingest_spool = spool.clone();
    let ingest_app = app.clone();
    let ingest_cancel = capture_cancel.clone();
    let ingestion = tauri::async_runtime::spawn_blocking(move || -> Result<()> {
        let _cancel = ingest_cancel.clone().drop_guard();
        // Always signal EOF, including on an I/O failure or a panic.
        struct Finish(Arc<Spool>);
        impl Drop for Finish {
            fn drop(&mut self) {
                self.0.finish();
            }
        }
        let _finish = Finish(ingest_spool.clone());
        let result = (|| {
            let mut count = 0usize;
            // The end of the input, or Stop giving up on the capture thread that holds it open.
            let runtime = tokio::runtime::Handle::current();
            let mut next = || {
                runtime.block_on(async {
                    tokio::select! {
                        frame = input.recv() => frame,
                        () = abandoned.cancelled() => {
                            tracing::warn!(
                                ?origin,
                                "capture thread left behind; ending the source without it"
                            );
                            None
                        }
                    }
                })
            };
            while let Some(frame) = next() {
                ingest_spool.push(&frame)?;
                count += 1;
                if count.is_multiple_of(10) {
                    progress(&ingest_app, origin, &ingest_spool);
                }
            }
            ensure!(
                !ingest_spool.overflowed.load(Ordering::Relaxed),
                "Audio capture outran the local disk buffer; the transcript may be incomplete"
            );
            if let Some(error) = lock(&ingest_spool.capture_error).clone() {
                return Err(anyhow::Error::new(CaptureFailed(error)));
            }
            Ok(())
        })();
        if result.is_err() {
            ingest_cancel.cancel();
        }
        ingest_spool.finish();
        progress(&ingest_app, origin, &ingest_spool);
        result
    });
    let worker_spool = spool.clone();
    let worker_app = app.clone();
    let worker_abort = abort.clone();
    let worker_cancel = capture_cancel.clone();
    let inference = tauri::async_runtime::spawn_blocking(move || {
        // Unwinding must also stop capture, otherwise the other joined task waits forever.
        let _cancel = worker_cancel.drop_guard();
        infer(
            &worker_spool,
            &worker_abort,
            &mut |said| {
                worker_app.caption(Caption {
                    turn_id: said.turn,
                    text: said.text,
                    // Translating as well: the translate task returns English and no
                    // transcription of what was said, so there is no original to show.
                    source_text: "",
                    final_: said.final_,
                    origin,
                    lane: 0,
                    start_ms: said.start_ms,
                    end_ms: said.end_ms,
                    detected_language: None,
                });
            },
            &mut || progress(&worker_app, origin, &worker_spool),
        )
    });
    let (ingested, inferred) = tokio::join!(ingestion, inference);
    let result = ingested
        .context("Local audio writer stopped unexpectedly")
        .and_then(|r| r)
        .and_then(|_| {
            inferred
                .context("Whisper worker stopped unexpectedly")
                .and_then(|r| r)
        });
    capture_cancel.cancel();
    let result = result.and_then(|_| {
        ensure!(
            !abort.is_cancelled(),
            "Remaining audio was discarded; the transcript is incomplete"
        );
        Ok(())
    });
    if let Err(error) = result {
        // A capture failure is the capture's to word, as it is for a cloud source: the
        // transcriber only drained what arrived before it.
        let message = error.downcast_ref::<CaptureFailed>().map_or_else(
            || AppError::with(id::WHISPER_SESSION, &error),
            |c| c.0.clone(),
        );
        *lock(&failure) = Some(message.clone());
        app.status(StatusUpdate::source(
            origin,
            SessionState::Error,
            Some(message),
        ));
    } else {
        app.status(StatusUpdate::source(origin, SessionState::Idle, None));
    }
    // However it ended, and whatever a discard left behind, this source has finished. The other
    // one may be running on.
    app.progress(Progress {
        origin,
        pending_ms: 0,
        reached_ms: spool.reached_ms(),
        finalizing: false,
    });
}

/// What a source's windows are decoded as: the spoken language, or `None` to detect it; whether
/// to translate into English; the session's names and terms, for the prompt; and where the
/// lines' turn ids come from.
#[derive(Default)]
pub(super) struct Task<'a> {
    pub(super) language: Option<&'a str>,
    pub(super) translate: bool,
    pub(super) glossary: &'a [String],
    /// The audio is a recording's, not spoken as it comes.
    pub(super) recording: bool,
    /// Caption a live window while it is being spoken, before it is decoded in full.
    pub(super) previews: bool,
    /// The most threads for a window; [`inference_threads`] when nobody has found out better.
    pub(super) threads: Option<i32>,
    /// Where the lines' turn ids come from.
    pub(super) turns: TurnCounter,
}

/// How a source's audio comes, and so how it is cut into windows.
#[derive(Clone, Copy)]
pub(super) enum Pace<'a> {
    /// As it is spoken. Captions should follow soon, and what is held is let go once nothing has
    /// arrived for `idle`. A full window ends at a pause, where `find` finds one.
    Live {
        idle: Duration,
        find: FindPauses<'a>,
    },
    /// From a recording, as fast as it is transcribed: in long windows that end where nobody
    /// speaks. Nothing that holds the reading up, the operator's Pause or a slow disk, ends one.
    Recording(AtPauses<'a>),
}

pub(super) fn transcribe(
    model: &LoadedModel,
    task: &Task<'_>,
    spool: &Spool,
    abort: &CancellationToken,
    emit: impl FnMut(Said<'_>),
    report: impl FnMut(),
) -> Result<()> {
    let captioner = Captioner::new(model, task, spool, abort, emit, report);
    let find = |samples: &[f32]| {
        let speech = model.speech(samples);
        speech.map_or_else(Vec::new, |speech| speech.pauses(samples.len()))
    };
    let pace = if task.recording {
        Pace::Recording(AtPauses {
            find: &find,
            detecting: task.language.is_none(),
        })
    } else {
        Pace::Live {
            idle: IDLE,
            find: &find,
        }
    };
    pump(spool, abort, pace, captioner)
}

/// Turns the windows of one source into captions, and what has been spoken of the next one into
/// previews.
struct Captioner<'a, E, R> {
    model: &'a LoadedModel,
    task: &'a Task<'a>,
    spool: &'a Spool,
    abort: &'a CancellationToken,
    prompt: Prompt,
    threads: i32,
    reconciler: Reconciler,
    languages: Languages<'a>,
    previews: Option<Previews>,
    emit: E,
    report: R,
}

/// The previews of a live source.
#[derive(Default)]
struct Previews {
    pace: preview::Pace,
    window: Previewed,
}

/// The window being spoken, as its previews have it so far.
#[derive(Default)]
struct Previewed {
    shown: preview::Shown,
    /// The language detected in it, and the one it was last read in.
    detected: Option<&'static str>,
    read_in: Option<String>,
}

impl<E: FnMut(Said<'_>), R: FnMut()> Listener for Captioner<'_, E, R> {
    fn window(&mut self, window: Window) -> Result<()> {
        if self.abort.is_cancelled() {
            return Ok(());
        }
        let window_end_ms = window.start_ms + (window.samples.len() / 16) as u64;
        // Silence by the segmenter's measure, or no speech by Silero's: nothing to decode.
        if let Some(mut speech) = window
            .speech
            .then(|| self.model.speech(&window.samples))
            .flatten()
        {
            let duration_ms = speech.duration_ms();
            let samples = std::mem::take(&mut speech.samples);
            let spoken = self.languages.for_window(duration_ms);
            let decode = self.decode(spoken, false);
            let Some(decoded) = self.model.decode(&decode, &padded(samples), self.abort)? else {
                return Ok(());
            };
            let mut captioned = false;
            let cut_off = window.mid_speech && self.model.closes_every_text();
            for (i, segment) in decoded.segments.iter().enumerate() {
                if self.prompt.is_echo(&segment.text) {
                    continue;
                }
                let start_ms = window.start_ms + speech.original_start_ms(segment.start_cs);
                let end_ms = window.start_ms + speech.original_end_ms(segment.end_cs);
                if let Some(line) = self.reconciler.accept_timed(start_ms, end_ms, segment) {
                    let text = if cut_off && i + 1 == decoded.segments.len() {
                        without_invented_stop(&line.text, line.end_ms, window_end_ms)
                    } else {
                        &line.text
                    };
                    (self.emit)(Said {
                        text,
                        start_ms: line.start_ms,
                        end_ms: line.end_ms,
                        turn: line.turn,
                        final_: true,
                    });
                    captioned = true;
                }
            }
            let detected = language_of(decoded.language);
            self.languages
                .observe(duration_ms, spoken, captioned, detected);
        }
        if let Some(turn) = self.reconciler.turn_left() {
            (self.emit)(Said {
                text: "",
                start_ms: window.start_ms,
                end_ms: window_end_ms,
                turn,
                final_: true,
            });
        }
        if let Some(previews) = &mut self.previews {
            previews.pace.window_over();
            previews.window = Previewed::default();
        }
        self.spool.complete(window.consumed, window.consumed_ms);
        (self.report)();
        Ok(())
    }

    fn so_far(&mut self, so_far: SoFar<'_>) {
        let began = Instant::now();
        let Some(previews) = &mut self.previews else {
            return;
        };
        if !previews.pace.due(began) {
            return;
        }
        if !self.model.is_free() {
            previews.pace.put_off(began);
            return;
        }
        let words = self.words_so_far(&so_far);
        let Some(previews) = &mut self.previews else {
            return;
        };
        previews.pace.took(began, Instant::now());
        if let Some(words) = words
            && let Some(text) = previews.window.shown.read(&words.text, words.ended)
        {
            (self.emit)(Said {
                text,
                start_ms: words.start_ms,
                end_ms: words.end_ms,
                turn: self.reconciler.turn_shown(),
                final_: false,
            });
        }
    }
}

/// What a preview read of the window being spoken.
struct Words {
    text: String,
    start_ms: u64,
    end_ms: u64,
    /// Nobody was speaking any more at the end of it.
    ended: bool,
}

impl<'a, E, R> Captioner<'a, E, R> {
    fn new(
        model: &'a LoadedModel,
        task: &'a Task<'a>,
        spool: &'a Spool,
        abort: &'a CancellationToken,
        emit: E,
        report: R,
    ) -> Self {
        Self {
            model,
            task,
            spool,
            abort,
            prompt: glossary_prompt(model, task.glossary),
            threads: task.threads.unwrap_or_else(default_threads),
            reconciler: Reconciler::continuing(task.turns.clone()),
            languages: Languages::new(task.language),
            previews: (task.previews && !task.recording).then(Previews::default),
            emit,
            report,
        }
    }

    fn decode(&self, spoken: Option<&str>, preview: bool) -> engine::Decode {
        engine::Decode {
            language: spoken.map(str::to_owned),
            translate: self.task.translate,
            threads: self.threads,
            prompt: self.prompt.tokens.clone(),
            preview,
        }
    }

    /// The words of the window being spoken that no caption has yet; `None` when there is nothing
    /// to read, or the model gave up reading it.
    fn words_so_far(&mut self, so_far: &SoFar<'_>) -> Option<Words> {
        let mut speech = self.model.speech(so_far.samples)?;
        let duration_ms = speech.duration_ms();
        let window = &mut self.previews.as_mut()?.window;
        // Detected once for all the previews of a window, and not from so little speech that it
        // would often be wrong: everything said would then be shown in another language.
        let known = self.languages.for_window(duration_ms).or(window.detected);
        if known.is_none() && !Languages::tells(duration_ms) {
            return None;
        }
        let samples = padded(std::mem::take(&mut speech.samples));
        let decode = self.decode(known, true);
        let decoded = self
            .model
            .preview(&decode, &samples, preview::PATIENCE, self.abort)?;
        let window = &mut self.previews.as_mut()?.window;
        if known.is_none() {
            window.detected = language_of(decoded.language);
        }
        let read_in = known.or(window.detected);
        if window.read_in.as_deref() != read_in {
            // What two readings agreed on in one language says nothing about another.
            window.read_in = read_in.map(str::to_owned);
            window.shown = preview::Shown::default();
        }
        let mut words = Words {
            text: String::new(),
            start_ms: u64::MAX,
            end_ms: 0,
            ended: speech.ended(so_far.samples.len()),
        };
        for segment in &decoded.segments {
            let start_ms = so_far.start_ms + speech.original_start_ms(segment.start_cs);
            let end_ms = so_far.start_ms + speech.original_end_ms(segment.end_cs);
            let new = self.reconciler.preview(start_ms, end_ms, segment);
            let Some((new, start_ms)) = new.filter(|_| !self.prompt.is_echo(&segment.text)) else {
                continue;
            };
            if !words.text.is_empty() && !new.starts_with(unspaced) {
                words.text.push(' ');
            }
            words.text.push_str(&new);
            words.start_ms = words.start_ms.min(start_ms);
            words.end_ms = words.end_ms.max(end_ms);
        }
        (!words.text.is_empty()).then_some(words)
    }
}

/// Whisper needs enough samples for its analysis window, including a final phrase shorter than a
/// second. Padding affects inference only, not timestamps.
fn padded(mut samples: Vec<f32>) -> Vec<f32> {
    samples.resize(samples.len().max(16_000), 0.0);
    samples
}

/// The code of the language whisper.cpp numbers `id`, when it is one the app offers. Negative
/// ids mean no language was detected (for example Cohere's `-1`); returning early avoids
/// whisper.cpp logging `whisper_lang_str: unknown language id -1` on every window (#441).
fn language_of(id: i32) -> Option<&'static str> {
    if id < 0 {
        return None;
    }
    whisper_rs::get_lang_str(id).filter(|&code| validate_language(Some(code)).is_ok())
}

/// The session's names and terms as tokens for every window's prompt: as many as fit, from the
/// top of the list. whisper.cpp gives a prompt at most half the text context, less the token
/// that opens it — 223 tokens with every Whisper model, a few dozen names.
pub(super) fn glossary_prompt(model: &LoadedModel, glossary: &[String]) -> Prompt {
    // A model without a text context takes no prompt: Cohere's.
    if model.text_context() <= 0 {
        return Prompt::default();
    }
    let budget = usize::try_from(model.text_context() / 2 - 1).unwrap_or(0);
    let prompt = Prompt::fit(glossary, budget, |text| model.tokenize(text));
    if prompt.len() < glossary.len() {
        tracing::info!(
            kept = prompt.len(),
            listed = glossary.len(),
            "Whisper's prompt holds only the first names and terms"
        );
    }
    prompt
}

/// What the pump feeds.
pub(super) trait Listener {
    /// The next window.
    fn window(&mut self, window: Window) -> Result<()>;

    /// What has been spoken so far of the one after it, once nothing else is left to read.
    fn so_far(&mut self, _so_far: SoFar<'_>) {}
}

impl<F: FnMut(Window) -> Result<()>> Listener for F {
    fn window(&mut self, window: Window) -> Result<()> {
        self(window)
    }
}

/// Feed spooled audio through the segmenter to `listener` until input ends or is discarded.
pub(super) fn pump(
    spool: &Spool,
    abort: &CancellationToken,
    pace: Pace<'_>,
    mut listener: impl Listener,
) -> Result<()> {
    let (mut segmenter, idle, recording) = match pace {
        Pace::Live { idle, find } => (Segmenter::live(find), idle, false),
        Pace::Recording(pauses) => (Segmenter::at_pauses(pauses), IDLE, true),
    };
    while !abort.is_cancelled() {
        segmenter.set_long_windows(spool.pending_ms() > LONG_WINDOW_BACKLOG_MS);
        match spool.next_timeout(idle)? {
            Next::Chunk(frame) => {
                for window in segmenter.push(&frame) {
                    listener.window(window)?;
                }
                if !recording
                    && spool.caught_up()
                    && let Some(so_far) = segmenter.so_far()
                {
                    listener.so_far(so_far);
                }
            }
            Next::Idle if recording => {}
            Next::Idle => {
                if let Some(window) = segmenter.finish() {
                    listener.window(window)?;
                }
            }
            Next::End => break,
        }
    }
    if !abort.is_cancelled() {
        for window in segmenter.end() {
            listener.window(window)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::backend::Decoded;
    use super::super::reconcile::RawSegment;
    use super::*;

    /// A caption as the windows get it: its turn, whether it is final, and its text.
    type Shown = (u64, bool, String);

    /// What the model was asked to decode: whether a preview, in which language, and how many
    /// seconds of audio.
    type Asked = (bool, Option<String>, usize);

    /// What it says, from when to when in centiseconds, and in which language.
    fn says(text: &str, start_cs: i64, end_cs: i64, language: &str) -> Decoded {
        Decoded {
            segments: vec![RawSegment {
                text: text.to_owned(),
                start_cs,
                end_cs,
                no_speech: 0.1,
                mean_logprob: -0.2,
            }],
            language: whisper_rs::get_lang_id(language).unwrap(),
        }
    }

    fn nothing() -> Decoded {
        Decoded {
            segments: Vec::new(),
            language: 0,
        }
    }

    enum Heard {
        /// This many seconds of a window, so far.
        SoFar(usize),
        /// All of it, this many seconds long, after which the next preview is due.
        Window(usize),
    }

    /// The captions of a source that hears `heard`, by a model that answers with `answers` in turn,
    /// and what the model was asked.
    fn captioned(
        task: &Task<'_>,
        heard: &[Heard],
        answers: Vec<Option<Decoded>>,
    ) -> (Vec<Shown>, Vec<Asked>) {
        let (asked, asks) = std::sync::mpsc::channel();
        let mut answers = answers.into_iter();
        let model = LoadedModel::scripted(Box::new(move |decode, samples| {
            asked
                .send((
                    decode.preview,
                    decode.language.clone(),
                    samples.len() / 16_000,
                ))
                .unwrap();
            answers.next().expect("asked more often than expected")
        }));
        let spool = Spool::new().unwrap();
        let abort = CancellationToken::new();
        let mut shown = Vec::new();
        let mut captioner = Captioner::new(
            &model,
            task,
            &spool,
            &abort,
            |said: Said<'_>| shown.push((said.turn, said.final_, said.text.to_owned())),
            || {},
        );
        let mut start_ms = 0;
        for heard in heard {
            match *heard {
                Heard::SoFar(seconds) => {
                    if let Some(previews) = &mut captioner.previews {
                        previews.pace = preview::Pace::default();
                    }
                    captioner.so_far(SoFar {
                        samples: &vec![0.1; seconds * 16_000],
                        start_ms,
                    });
                }
                Heard::Window(seconds) => {
                    let samples = vec![0.1; seconds * 16_000];
                    let consumed_ms = start_ms + seconds as u64 * 1_000;
                    captioner
                        .window(Window {
                            consumed: 0,
                            samples,
                            start_ms,
                            consumed_ms,
                            speech: true,
                            mid_speech: false,
                        })
                        .unwrap();
                    start_ms = consumed_ms;
                }
            }
        }
        drop(captioner);
        drop(model);
        (shown, asks.iter().collect())
    }

    fn in_english() -> Task<'static> {
        Task {
            language: Some("en"),
            previews: true,
            ..Task::default()
        }
    }

    fn shown(turn: u64, final_: bool, text: &str) -> Shown {
        (turn, final_, text.to_owned())
    }

    #[test]
    fn what_is_being_said_is_shown_until_its_captions_take_its_place() {
        let (captions, asked) = captioned(
            &in_english(),
            &[
                Heard::SoFar(2),
                Heard::SoFar(4),
                Heard::Window(6),
                Heard::SoFar(2),
                Heard::Window(3),
            ],
            vec![
                Some(says("Good morning ever", 0, 200, "en")),
                Some(says("Good morning everyone, please sit", 0, 400, "en")),
                Some(Decoded {
                    segments: [
                        says("Good morning, everyone.", 0, 300, "en").segments,
                        says("Please sit down.", 300, 600, "en").segments,
                    ]
                    .concat(),
                    language: 0,
                }),
                Some(says("We begin with", 0, 200, "en")),
                Some(says("We begin with the minutes.", 0, 300, "en")),
            ],
        );
        assert_eq!(
            captions,
            [
                shown(0, false, "Good morning"),
                shown(0, false, "Good morning everyone, please"),
                shown(0, true, "Good morning, everyone."),
                shown(1, true, "Please sit down."),
                shown(2, false, "We begin"),
                shown(2, true, "We begin with the minutes."),
            ]
        );
        let english = Some("en".to_owned());
        assert_eq!(
            asked,
            [(true, 2), (true, 4), (false, 6), (true, 2), (false, 3)].map(|(preview, seconds)| (
                preview,
                english.clone(),
                seconds
            ))
        );
    }

    /// A cough, or a phrase that Whisper invents over a second of noise and not over the ten
    /// around it.
    #[test]
    fn what_is_shown_goes_when_nothing_was_said_in_the_end() {
        let (captions, _) = captioned(
            &in_english(),
            &[
                Heard::SoFar(2),
                Heard::Window(4),
                Heard::SoFar(2),
                Heard::Window(4),
            ],
            vec![
                Some(says("Thank you very much", 0, 200, "en")),
                Some(nothing()),
                Some(nothing()),
                Some(says("Shall we begin?", 0, 400, "en")),
            ],
        );
        assert_eq!(
            captions,
            [
                shown(0, false, "Thank you very"),
                shown(0, true, ""),
                shown(1, true, "Shall we begin?"),
            ]
        );
    }

    #[test]
    fn a_preview_that_comes_to_nothing_leaves_the_window_to_its_captions() {
        let (captions, _) = captioned(
            &in_english(),
            &[Heard::SoFar(2), Heard::SoFar(3), Heard::Window(4)],
            vec![
                Some(says("Shall we begin", 0, 200, "en")),
                None,
                Some(says("Shall we begin?", 0, 400, "en")),
            ],
        );
        assert_eq!(
            captions,
            [
                shown(0, false, "Shall we"),
                shown(0, true, "Shall we begin?")
            ]
        );
    }

    /// Two seconds are too little to tell a language by, so the first words wait until it is known
    /// or are read in that of the window before; and it is not told again for every preview.
    #[test]
    fn the_language_of_a_window_is_told_once_there_is_enough_of_it() {
        let detecting = Task {
            previews: true,
            ..Task::default()
        };
        let (captions, asked) = captioned(
            &detecting,
            &[
                Heard::SoFar(2),
                Heard::SoFar(3),
                Heard::SoFar(5),
                Heard::Window(6),
                Heard::SoFar(2),
                Heard::SoFar(3),
                Heard::Window(4),
            ],
            vec![
                Some(says("Bonjour à toutes et", 0, 300, "fr")),
                Some(says("Bonjour à toutes et à tous, nous", 0, 500, "en")),
                Some(says("Bonjour à toutes et à tous.", 0, 600, "fr")),
                Some(says("Merci dit aux", 0, 200, "fr")),
                Some(says("Let me introduce our", 0, 300, "en")),
                Some(says("Let me introduce our speaker.", 0, 400, "en")),
            ],
        );
        assert_eq!(
            captions,
            [
                shown(0, false, "Bonjour à toutes"),
                shown(0, false, "Bonjour à toutes et à tous,"),
                shown(0, true, "Bonjour à toutes et à tous."),
                shown(1, false, "Merci dit"),
                shown(1, false, "Let me introduce"),
                shown(1, true, "Let me introduce our speaker."),
            ]
        );
        let french = Some("fr".to_owned());
        assert_eq!(
            asked,
            [
                (true, None, 3),
                (true, french.clone(), 5),
                (false, None, 6),
                (true, french, 2),
                (true, None, 3),
                (false, None, 4),
            ]
        );
    }

    #[test]
    fn only_a_live_source_is_previewed_and_only_when_asked_for() {
        for task in [
            Task {
                previews: false,
                ..in_english()
            },
            Task {
                recording: true,
                ..in_english()
            },
        ] {
            let (captions, _) = captioned(
                &task,
                &[Heard::SoFar(2), Heard::Window(4)],
                vec![Some(says("Shall we begin?", 0, 400, "en"))],
            );
            assert_eq!(captions, [shown(0, true, "Shall we begin?")]);
        }
    }

    /// A listener that is given the next second of speech once it has heard the one before.
    struct Reader<'a> {
        spool: &'a Spool,
        left: Vec<TimedChunk>,
        heard: Vec<(char, usize)>,
    }

    impl<'a> Reader<'a> {
        fn new(spool: &'a Spool, seconds: u64) -> Self {
            let second = |i| TimedChunk {
                start_ms: i * 1_000,
                pcm: 100i16.to_le_bytes().repeat(16_000),
            };
            Self {
                spool,
                left: (0..seconds).rev().map(second).collect(),
                heard: Vec::new(),
            }
        }

        fn next(&mut self) {
            match self.left.pop() {
                Some(chunk) => self.spool.push(&chunk).unwrap(),
                None => self.spool.finish(),
            }
        }
    }

    impl Listener for &mut Reader<'_> {
        fn window(&mut self, window: Window) -> Result<()> {
            self.heard.push(('w', window.samples.len() / 16_000));
            self.next();
            Ok(())
        }

        fn so_far(&mut self, so_far: SoFar<'_>) {
            self.heard.push(('s', so_far.samples.len() / 16_000));
            self.next();
        }
    }

    #[test]
    fn a_window_is_heard_as_it_is_spoken_but_not_while_there_is_more_to_read() {
        let live = Pace::Live {
            idle: Duration::from_secs(5),
            find: &|_| Vec::new(),
        };
        let abort = CancellationToken::new();
        let spool = Spool::new().unwrap();
        let mut reader = Reader::new(&spool, 12);
        reader.next();
        pump(&spool, &abort, live, &mut reader).unwrap();
        let so_far = |seconds| ('s', seconds);
        let expected: Vec<_> = (1..10)
            .map(so_far)
            .chain([('w', 10)])
            // The last second of a window cut in mid-speech is heard again with the next one.
            .chain((2..4).map(so_far))
            .chain([('w', 3)])
            .collect();
        assert_eq!(reader.heard, expected);

        // The same speech, all of it there from the start.
        let spool = Spool::new().unwrap();
        let mut reader = Reader::new(&spool, 12);
        while !reader.left.is_empty() {
            reader.next();
        }
        spool.finish();
        pump(&spool, &abort, live, &mut reader).unwrap();
        assert_eq!(reader.heard, [('w', 10), ('w', 3)]);
    }

    /// Reading a recording is held up by the operator's Pause or a slow disk, not by a speaker.
    #[test]
    fn a_recording_is_heard_in_windows_alone() {
        let spool = Spool::new().unwrap();
        let mut reader = Reader::new(&spool, 1);
        reader.next();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                while !spool.caught_up() {
                    std::thread::yield_now();
                }
                std::thread::sleep(Duration::from_millis(50));
                spool.finish();
            });
            let recording = Pace::Recording(AtPauses {
                find: &|_| Vec::new(),
                detecting: false,
            });
            pump(&spool, &CancellationToken::new(), recording, &mut reader).unwrap();
        });
        assert_eq!(reader.heard, [('w', 1)]);
    }

    #[test]
    fn negative_language_ids_return_none_without_querying_whisper() {
        assert_eq!(language_of(-1), None);
        assert_eq!(language_of(i32::MIN), None);
        let english = whisper_rs::get_lang_id("en").unwrap();
        assert_eq!(language_of(english), Some("en"));
    }
}
