//! How the app (`src/whisper/`) and the Vulkan helper (`whisper-vulkan`) decode a window with
//! whisper.cpp, and what it reports of each segment. Compiled into both from this one file (the
//! app includes it by path), so a window decoded on the graphics processor is asked for exactly
//! as one decoded on the processor. The messages themselves live in `helper_common::protocol`.

use std::ffi::c_void;

use whisper_rs::{FullParams, SamplingStrategy, WhisperError, WhisperSegment, WhisperState};

pub use helper_common::protocol::*;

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
    // whisper-rs 0.16's closure helper has an incorrect user-data cast and leaks its allocation.
    // Use the C callback with a borrowed closure instead.
    // SAFETY: full() is synchronous and asks on the thread that called it; `stop` outlives the
    // call, nothing else uses it meanwhile, and no pointer to it escapes this function.
    unsafe {
        params.set_abort_callback(Some(asked::<F>));
        params.set_abort_callback_user_data((&raw mut stop).cast());
    }
    state.full(params, samples)?;
    Ok((segments(state), state.full_lang_id_from_state()))
}

unsafe extern "C" fn asked<F: FnMut() -> bool>(stop: *mut c_void) -> bool {
    // SAFETY: installed only above, with a live `F` for the whole of full().
    unsafe { (*stop.cast::<F>())() }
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
