//! How the app (`src/whisper/`) and the Vulkan helper (`whisper-vulkan`) decode a window with
//! whisper.cpp, and what it reports of each segment. Compiled into both from this one file (the
//! app includes it by path), so a window decoded on the graphics processor is asked for exactly
//! as one decoded on the processor. The messages themselves live in `helper_common::protocol`.

use std::ffi::{c_int, c_void};

use whisper_rs::{FullParams, SamplingStrategy, WhisperError, WhisperSegment, WhisperState};
use whisper_rs_sys as sys;

pub use helper_common::protocol::*;

/// How much of Whisper's 30-second frame a preview encodes, in its steps of 20 ms: 10.2 seconds,
/// which is a live window. Encoding is most of the work, and this takes about a third of it.
/// Whisper hears a little less well so, and the window is decoded in full a few seconds later.
/// With less still, or without the timestamps that mark what it has read, it repeated itself.
const PREVIEW_CONTEXT: c_int = 512;
/// The most tokens a preview reads in a second of speech. Nobody speaks as fast: the rest would
/// be the model repeating itself.
const PREVIEW_TOKENS: usize = 20;

/// whisper.cpp's parameters for `decode`, with `threads` threads. Translating still starts from
/// the spoken language (it is what Whisper translates from), so detection and the operator's
/// choice mean the same either way.
pub fn params(decode: &Decode, threads: i32) -> FullParams<'_, '_> {
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(decode.language.as_deref());
    // `no_context` below drops the text of earlier windows, not this: whisper.cpp clears its
    // history first, then puts the prompt in front of every decoding pass of the window.
    if !decode.prompt.is_empty() {
        params.set_tokens(&decode.prompt);
    }
    // `detect_language=true` asks whisper.cpp to return after detection. Leaving it false with
    // language=None performs detection followed by the task.
    params.set_translate(decode.translate);
    params.set_no_context(true);
    params.set_n_threads(threads);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    params.set_print_special(false);
    params.set_suppress_blank(true);
    params.set_suppress_nst(true);
    if decode.preview {
        params.set_audio_ctx(PREVIEW_CONTEXT);
        // Read once, from its beginning to its end: no second pass after the first timestamp, and
        // none of the attempts whisper.cpp makes when it doubts what it read.
        params.set_single_segment(true);
        params.set_temperature_inc(0.0);
    }
    params
}

/// Decode a window of 16 kHz `samples` in `state`: its segments, and the language it was decoded
/// in. `stop` is asked once the window has been encoded and then after each of its tokens, on this
/// thread; when it says yes, decoding ends with an error, and `state` is as good as before.
pub fn run<F: FnMut() -> bool>(
    state: &mut WhisperState,
    decode: &Decode,
    threads: i32,
    samples: &[f32],
    stop: F,
) -> Result<(Vec<RawSegment>, i32), WhisperError> {
    let mut params = params(decode, threads);
    if decode.preview {
        let most = samples.len() * PREVIEW_TOKENS / 16_000 + 16;
        params.set_max_tokens(c_int::try_from(most).unwrap_or(c_int::MAX));
    }
    let mut watch = Watch {
        stop,
        threads,
        encoding: None,
        passes: Vec::new(),
    };
    // whisper-rs 0.16's closure helper has an incorrect user-data cast and leaks its allocation.
    // Use the C callbacks with a borrowed value instead.
    // SAFETY: full() is synchronous and calls back on the thread that called it; `watch` outlives
    // the call, nothing else uses it meanwhile, and no pointer to it escapes this function.
    unsafe {
        let watch: *mut c_void = (&raw mut watch).cast();
        params.set_start_encoder_callback(Some(pass_begins::<F>));
        params.set_start_encoder_callback_user_data(watch);
        params.set_abort_callback(Some(asked::<F>));
        params.set_abort_callback_user_data(watch);
    }
    // whisper.cpp 1.8.3 takes the frame from the parameters only once it has detected the language,
    // which it does in that of the call before: set for a preview, and unset for what follows it.
    if decode.preview && decode.language.is_none() {
        set_frame(state, PREVIEW_CONTEXT);
    }
    let ran = state.full(params, samples);
    let decoded = ran.map(|()| {
        (
            segments(state, &watch.passes),
            state.full_lang_id_from_state(),
        )
    });
    if decode.preview {
        set_frame(state, 0);
    }
    decoded
}

/// What whisper.cpp calls back with while it decodes a window. It reads the window in passes: a
/// first from its beginning, then one from wherever the last left off.
struct Watch<F> {
    stop: F,
    threads: c_int,
    /// Where a pass is being encoded.
    encoding: Option<(*mut sys::whisper_context, *mut sys::whisper_state)>,
    passes: Vec<Pass>,
}

/// How likely it is that nobody speaks in what a pass reads, and how many segments the window had
/// before it.
struct Pass {
    segments_before: c_int,
    no_speech: f32,
}

unsafe extern "C" fn pass_begins<F>(
    context: *mut sys::whisper_context,
    state: *mut sys::whisper_state,
    watch: *mut c_void,
) -> bool {
    // SAFETY: installed only by `run`, with a live `Watch<F>` for the whole of full().
    unsafe { (*watch.cast::<Watch<F>>()).encoding = Some((context, state)) };
    true
}

/// Asked when a pass has been encoded, then after each of its tokens.
unsafe extern "C" fn asked<F: FnMut() -> bool>(watch: *mut c_void) -> bool {
    // SAFETY: as in `pass_begins`.
    let watch = unsafe { &mut *watch.cast::<Watch<F>>() };
    if (watch.stop)() {
        return true;
    }
    if let Some((context, state)) = watch.encoding.take() {
        // SAFETY: full() gave both a moment ago and is waiting for this answer, with the pass
        // encoded and nothing of it decoded.
        watch.passes.push(unsafe {
            Pass {
                segments_before: sys::whisper_full_n_segments_from_state(state),
                no_speech: no_speech(context, state, watch.threads),
            }
        });
    }
    false
}

/// How likely it is that nobody speaks in what `state` has just encoded: what Whisper gives its
/// token for that, right after the one that starts every transcript. 0 when it cannot be told, so
/// that nothing is left out for it.
///
/// whisper.cpp 1.8.3 goes by the same number, to leave a silent pass out rather than read it again
/// with more left to chance each time. But it takes it from the scores the decoder wrote last, and
/// they are these only where it has just detected the language. With a language that was chosen
/// they are those of an earlier token, which never say silence: it read silence up to six times,
/// until it was sure of a "you" or a "Thank you.". Asking here puts the right ones where it looks,
/// at the cost of one more token.
///
/// # Safety
///
/// Both have to be alive, and nothing may be decoding in `state`.
unsafe fn no_speech(
    context: *mut sys::whisper_context,
    state: *mut sys::whisper_state,
    threads: c_int,
) -> f32 {
    // SAFETY: the caller's. The step writes one score for each token of the vocabulary, and nothing
    // writes them again before they have been read.
    let (scores, silence) = unsafe {
        let start = sys::whisper_token_sot(context);
        if sys::whisper_decode_with_state(context, state, &raw const start, 1, 0, threads) != 0 {
            return 0.0;
        }
        let tokens = usize::try_from(sys::whisper_n_vocab(context)).unwrap_or(0);
        (
            std::slice::from_raw_parts(sys::whisper_get_logits_from_state(state), tokens),
            usize::try_from(sys::whisper_token_nosp(context)).unwrap_or(usize::MAX),
        )
    };
    let highest = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let share = |score: &f32| (score - highest).exp();
    let all: f32 = scores.iter().map(share).sum();
    scores.get(silence).map_or(0.0, |score| share(score) / all)
}

/// Have `state` encode `context` steps of its frame from now on, or all of it with 0: a tenth of a
/// second in a named language says so to whisper.cpp, and is too short for it to decode.
fn set_frame(state: &mut WhisperState, context: c_int) {
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(Some("en"));
    params.set_duration_ms(100);
    params.set_audio_ctx(context);
    params.set_n_threads(1);
    params.set_print_progress(false);
    let _ = state.full(params, &[0.0; 1_600]);
}

/// Every segment of the window `state` last decoded, in `passes`. A segment whisper.cpp cannot
/// describe is skipped, never fatal to the source.
fn segments(state: &WhisperState, passes: &[Pass]) -> Vec<RawSegment> {
    // Not whisper.cpp's own number, which is no longer right once it has read a pass again.
    let no_speech = |index| {
        let pass = passes.iter().rfind(|pass| pass.segments_before <= index);
        pass.map_or(0.0, |pass| pass.no_speech)
    };
    (0..)
        .zip(state.as_iter())
        .filter_map(|(index, segment)| raw_segment(&segment, no_speech(index)))
        .collect()
}

fn raw_segment(segment: &WhisperSegment<'_>, no_speech: f32) -> Option<RawSegment> {
    // Lossy: a token boundary inside a multi-byte character must cost one character, not the
    // rest of the meeting's transcript.
    let text = segment.to_str_lossy().ok()?.into_owned();
    let tokens = segment.n_tokens();
    let mean_logprob = if tokens > 0 {
        (0..tokens)
            .filter_map(|i| segment.get_token(i))
            .map(|token| token.token_data().plog)
            .sum::<f32>()
            / tokens as f32
    } else {
        0.0
    };
    Some(RawSegment {
        text,
        start_cs: segment.start_timestamp(),
        end_cs: segment.end_timestamp(),
        no_speech,
        mean_logprob,
    })
}
