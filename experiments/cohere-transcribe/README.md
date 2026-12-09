# Trial: Cohere Transcribe 2 for local captions

A trial, not a feature. It asks whether Cohere Transcribe 2
([announcement](https://cohere.com/blog/transcribe-2), 7 December 2026, Apache 2.0) should join
local Whisper as an offline engine. It compares the two on the same clips, decoded the way the
app decodes a caption window, and checks what an integration would run into. Nothing here is
built into the app, its lock file or its CI: this folder is a cargo workspace of its own.

## Results

Pending: the runs are in progress.

## What it would take

- **A runtime.** Cohere publishes PyTorch weights for Transformers and vLLM. The only native
  runtime with Rust bindings is [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp)
  (MIT, from the Handy dictation app), crate `transcribe-cpp` 0.6.0 on crates.io, built from source
  with CMake. Its GGUF conversions are on Hugging Face (`handy-computer/cohere-transcribe-2.0-nano-gguf`,
  `handy-computer/cohere-transcribe-2.0-gguf`). It is young: tags since October 2026, v0.6.0 on
  7 December, and its README still calls the Rust binding "in development".
- **Not in the app's process beside whisper-rs.** whisper.cpp (through whisper-rs) and
  transcribe.cpp each link their own static ggml. The two copies share 632 global symbol names;
  a binary with both links without an error or a warning, and the result holds one `ggml_init`
  and functions only transcribe.cpp's ggml has, so at least one of the libraries runs on the
  other's ggml. That is undefined behaviour, so the trial builds one engine per binary
  (`--features whisper` or `--features cohere`). The app would need either a helper program, as
  `whisper-vulkan` already is, or one runtime for both: transcribe.cpp also runs Whisper (and
  Parakeet and NVIDIA's streaming models, the roadmap's "streaming local recognition").
- **What it lacks against Whisper**, from transcribe.cpp's `cohere_v2` capabilities and Cohere's
  model card:
  - no context prompt or vocabulary, so no names-and-terms prompt
    ([Whisper notes](../../docs/local-whisper.md#names-and-terms));
  - no translation, so Whisper's translation into English stays Whisper's;
  - no streaming: it decodes windows, like Whisper, which keeps the app's pipeline but brings no
    interim captions;
  - 14 languages (English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish,
    Chinese, Japanese, Korean, Vietnamese, Arabic) against Whisper's 99;
  - in automatic mode it does not say which language it heard.
- **What it has**: cancellation (the app aborts a window when the operator discards audio), word
  timestamps at 10 ms, a verbatim or clean transcript, and no 30-second frame: decoding time
  follows the audio's length, where Whisper encodes 30 seconds whatever it is given.

## Method

- **Clips.** The app's two rehearsal recordings (`src-tauri/resources/fixtures/`, synthetic
  voices, text from `scripts/generate-rehearsal-fixtures.ps1`) and real read speech: the first 25
  distinct sentences of the FLEURS dev set (CC BY 4.0) in English, French, German, Spanish,
  Mandarin Chinese, Japanese and Egyptian Arabic, 5-25 s each. `fetch_fleurs.py` streams them.
- **Decoding.** Each clip is decoded whole, as one window. Whisper uses the app's parameters
  (`decode_params` in `src-tauri/whisper-vulkan/src/engine.rs`: greedy, no context, blank and
  non-speech tokens suppressed) without the names-and-terms prompt; Cohere uses transcribe.cpp's
  defaults with timestamps off. Both on the processor, 4 threads, one engine per run.
- **Models.** Whisper Base, Small and Large v3 Turbo, the app's files at its pinned revision
  (`src-tauri/src/whisper/models.rs`, hashes checked); Cohere Transcribe 2 Nano at Q8_0 (528 MB)
  and Cohere Transcribe 2 (2B) at Q4_K_M (1.4 GB). The two large models ran on the first 10 clips
  of each language only (`subset.tsv`), being slow on this machine.
- **Conditions.** Clean, with the language given; clean, with the language detected (the app's
  default for new installations); and noisy: a synthetic room (sparse reverberation, RT60
  0.6 s) plus pink noise at 5 dB SNR, the same for every engine.
- **Score.** Word error rate after lowercasing and removing punctuation; character error rate
  for Chinese and Japanese. Numbers are not normalised ("10 km" against "dix km"), which costs
  every engine alike.
- **Machine.** A 4-core x86-64 cloud container (Linux), no graphics processor.

## Run it

```sh
python3 -I fetch_fleurs.py DATA 25          # DATA/manifest.tsv and the clips
# DATA/all.tsv: manifest.tsv plus the rehearsal lines; DATA/subset.tsv: 10 per language
./run.sh MODELS DATA RESULTS 4               # about two hours on 4 cores
python3 -I summarize.py RESULTS              # every run on its own clips
python3 -I summarize.py RESULTS DATA/subset.tsv   # all models on the shared subset
```

MODELS holds `cohere-transcribe-2.0-nano-Q8_0.gguf`, `cohere-transcribe-2.0-Q4_K_M.gguf`
(from the `handy-computer` repositories above) and the app's `ggml-base-q5_1.bin`,
`ggml-small-q5_1.bin` and `ggml-large-v3-turbo-q5_0.bin`.
