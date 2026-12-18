//! How the app (`src/whisper/`) and the Vulkan helper (`whisper-vulkan`) decode a window with
//! whisper.cpp, and what it reports of each segment. Compiled into both from this one file (the
//! app includes it by path), so a window decoded on the graphics processor is asked for exactly
//! as one decoded on the processor. The messages themselves live in `helper_common::protocol`.

use whisper_rs::{FullParams, SamplingStrategy, WhisperSegment, WhisperState};

pub use helper_common::protocol::*;

/// whisper.cpp's parameters for `decode`.
pub fn params(decode: &Decode) -> FullParams<'_, '_> {
    decode_params(
        decode.language.as_deref(),
        decode.translate,
        decode.threads,
        &decode.prompt,
    )
}

/// How one window is decoded. Translating still starts from the spoken language — it is what
/// Whisper translates from — so detection and the operator's choice mean the same either way.
pub fn decode_params<'a, 'b>(
    spoken: Option<&'a str>,
    translate: bool,
    threads: i32,
    prompt: &'b [i32],
) -> FullParams<'a, 'b> {
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(spoken);
    // `no_context` below drops the text of earlier windows, not this: whisper.cpp clears its
    // history first, then puts the prompt in front of every decoding pass of the window.
    if !prompt.is_empty() {
        params.set_tokens(prompt);
    }
    // `detect_language=true` asks whisper.cpp to return after detection. Leaving it false with
    // language=None performs detection followed by the task.
    params.set_translate(translate);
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

/// Every segment of the window `state` last decoded. A segment whisper.cpp cannot describe is
/// skipped, never fatal to the source.
pub fn segments(state: &WhisperState) -> Vec<RawSegment> {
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
