//! How the app (`src/whisper/`) and the Vulkan helper (`whisper-vulkan`) decode a window with
//! whisper.cpp, and what it reports of each segment. Compiled into both from this one file (the
//! app includes it by path), so a window decoded on the graphics processor is asked for exactly
//! as one decoded on the processor. The messages themselves live in `helper_common::protocol`.

use std::ffi::{c_int, c_void};

use whisper_rs::{FullParams, SamplingStrategy, WhisperError, WhisperSegment, WhisperState};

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
    mut stop: F,
) -> Result<(Vec<RawSegment>, i32), WhisperError> {
    let mut params = params(decode, threads);
    if decode.preview {
        let most = samples.len() * PREVIEW_TOKENS / 16_000 + 16;
        params.set_max_tokens(c_int::try_from(most).unwrap_or(c_int::MAX));
    }
    // whisper-rs 0.16's closure helper has an incorrect user-data cast and leaks its allocation.
    // Use the C callback with a borrowed closure instead.
    // SAFETY: full() is synchronous and asks on the thread that called it; `stop` outlives the
    // call, nothing else uses it meanwhile, and no pointer to it escapes this function.
    unsafe {
        params.set_abort_callback(Some(asked::<F>));
        params.set_abort_callback_user_data((&raw mut stop).cast());
    }
    // whisper.cpp 1.8.3 takes the frame from the parameters only once it has detected the language,
    // which it does in that of the call before: set for a preview, and unset for what follows it.
    if decode.preview && decode.language.is_none() {
        set_frame(state, PREVIEW_CONTEXT);
    }
    let ran = state.full(params, samples);
    let decoded = ran.map(|_| (segments(state), state.full_lang_id_from_state()));
    if decode.preview {
        set_frame(state, 0);
    }
    decoded
}

unsafe extern "C" fn asked<F: FnMut() -> bool>(stop: *mut c_void) -> bool {
    // SAFETY: installed only above, with a live `F` for the whole of full().
    unsafe { (*stop.cast::<F>())() }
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

/// Every segment of the window `state` last decoded. A segment whisper.cpp cannot describe is
/// skipped, never fatal to the source.
fn segments(state: &WhisperState) -> Vec<RawSegment> {
    state.as_iter().filter_map(|s| raw_segment(&s)).collect()
}

fn raw_segment(segment: &WhisperSegment<'_>) -> Option<RawSegment> {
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
        no_speech: segment.no_speech_probability(),
        mean_logprob,
    })
}
