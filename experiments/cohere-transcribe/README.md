# Trial: Cohere Transcribe 2 for local captions

A trial, not a feature. It asks whether Cohere Transcribe 2
([announcement](https://cohere.com/blog/transcribe-2), 7 December 2026, Apache 2.0) should join
local Whisper as an offline engine, and, beside it, what a streaming model (NVIDIA's Nemotron 3.5
ASR Streaming, the roadmap's "streaming local recognition") would give. It compares them on the
same clips, decoded the way the app decodes a caption window, and checks what an integration
would run into. Nothing here is built into the app, its lock file or its CI: this folder is a
cargo workspace of its own.

## Results

Error rate in %, lower is better: word error rate, character error rate for Chinese and Japanese.
The "all" row is the mean of the seven languages. All on the processor, 4 threads.

### Clean speech, language given

Every model on the 72 clips of `subset.tsv` (10 per language and the two rehearsal recordings):

| language | Cohere 2B | Cohere Nano | Whisper Turbo | Whisper Small | Whisper Base | Nemotron streaming |
|---|---|---|---|---|---|---|
| en | 3.4 | 4.3 | 6.4 | 6.9 | 8.2 | 7.3 |
| fr | 1.6 | 4.1 | 3.4 | 10.0 | 24.5 | 8.5 |
| de | 1.6 | 1.6 | 2.1 | 8.9 | 16.2 | 7.9 |
| es | 2.6 | 2.6 | 2.6 | 4.9 | 9.3 | 3.4 |
| zh | 0.3 | 3.5 | 1.7 | 17.5 | 30.4 | 16.8 |
| ja | 2.7 | 3.6 | 7.6 | 10.4 | 18.8 | 15.6 |
| ar | 11.1 | 11.7 | 14.0 | 24.0 | 49.7 | 15.2 |
| **all** | **3.3** | **4.5** | **5.4** | **11.8** | **22.4** | **10.6** |
| decode per clip (mean) | 1.46 s | 0.84 s | 22.18 s | 5.44 s | 1.53 s | 1.62 s |
| peak memory | 1620 MiB | 757 MiB | 959 MiB | 492 MiB | 254 MiB | 1196 MiB |

On all 177 clips (25 per language and the two rehearsal recordings), for the models that ran
them: Cohere Nano 4.5, Nemotron 10.5, Whisper Small 13.5, Whisper Base 24.5.

Whisper Base and Small often write Chinese in traditional characters, which the scoring counts as
wrong against FLEURS's simplified references (`rescore_zh.py`). After conversion, Small's Chinese
falls from 21.1 to 9.6 on the 177 clips and Base's from 36.6 to 18.6; the other models write
simplified characters. The caption still shows the script Whisper chose.

### Noisy room

The 72 clips through a synthetic room (reverberation, RT60 0.6 s) and pink noise at 5 dB SNR:

| language | Cohere 2B | Cohere Nano | Whisper Turbo | Whisper Small | Whisper Base | Nemotron streaming |
|---|---|---|---|---|---|---|
| en | 6.4 | 9.0 | 17.6 | 32.2 | 39.9 | 29.6 |
| fr | 7.2 | 10.7 | 27.0 | 48.0 | 75.5 | 32.6 |
| de | 11.0 | 18.3 | 34.6 | 75.4 | 97.9 | 61.3 |
| es | 2.6 | 9.7 | 9.7 | 28.0 | 57.5 | 26.5 |
| zh | 4.2 | 17.1 | 18.9 | 41.3 | 63.3 | 29.7 |
| ja | 3.0 | 5.1 | 30.7 | 23.3 | 36.1 | 33.4 |
| ar | 14.0 | 14.6 | 34.5 | 64.3 | 80.7 | 31.0 |
| **all** | **6.9** | **12.1** | **24.7** | **44.6** | **64.4** | **34.9** |

### Language detected

With the language left to the engine (the app's default for new installations), on the 177 clips
for Cohere Nano, Whisper Base and Small, and Nemotron: no language's error rate moves by more than
0.6, except Whisper Base's Arabic (46.3 to 47.6), and only Whisper Base took a clip for another
language, once. Cohere does not say
which language it detected; Whisper and Nemotron do.

### Silence

Ten seconds of digital silence and of quiet hiss, decoded as a window:

| | silence | hiss |
|---|---|---|
| Cohere 2B, Nemotron | nothing | nothing |
| Cohere Nano | "I'm gonna go ahead and do this." five times | nothing |
| Whisper Base | "you" | "Thank you." |
| Whisper Small | "you" | "Thank you." |
| Whisper Turbo | "Thank you." | "." |

In the app, Silero's voice-activity detection drops a window without speech before it is decoded
([Whisper notes](../../docs/local-whisper.md)), so Nano would see such a window only if the
detection failed.

### Streaming: how soon a word appears

Nemotron was fed the audio in pieces of 160 ms, as the app captures it. For each word, the delay
is the audio heard after the word ends until the word is on screen; the decoding time comes on top
(the slowest 160 ms piece took 0.17-0.33 s on this machine). Words never changed once shown: the
model only appends.

| look-ahead | delay, median | delay, 90th percentile | decoding speed | error, clean (subset) |
|---|---|---|---|---|
| 13 frames (1.04 s, the model's default) | 0.56 s | 0.96 s | 7× real time | 10.6 |
| 0 frames | 0.00 s | 0.08 s | 1.5× real time | 12.1 |

The app's windows give a word no screen time until its window closes: at a pause of 0.8 s or
after 10 s of speech. A word waits 0.8-10 s, then the window's decoding: about 0.5 s for a 10-s
window with Cohere Nano, 4.5 s with Whisper Small and over 20 s with Turbo on this machine.

### What the results say

- **Cohere Nano is the best local engine for captions in its 14 languages.** It is as accurate as
  Whisper Turbo on clean speech and twice as accurate in the noisy room, at a twenty-sixth of the
  decoding time and less memory, and two to three times as accurate as Whisper Small, the app's
  suggestion. Cohere 2B is better still, above all in noise (6.9 against 12.1), for 1.6 GiB of
  memory and nearly twice Nano's decoding time.
- **Nemotron is a preview, not a final caption.** Its words come within a second, but it is
  about as accurate as Whisper Small on clean speech and three times worse than Cohere Nano in
  noise. It fits
  the role of an interim line, replaced by a Cohere window when the window closes, which both run
  under one runtime.
- **Whisper stays** for the languages Cohere lacks, for translation into English and for a
  names-and-terms prompt, none of which Cohere offers.

## What it would take

- **A runtime.** Cohere publishes PyTorch weights for Transformers and vLLM. The only native
  runtime with Rust bindings is [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp)
  (MIT, from the Handy dictation app), crate `transcribe-cpp` 0.6.0 on crates.io, built from source
  with CMake. Its GGUF conversions are on Hugging Face (`handy-computer/cohere-transcribe-2.0-nano-gguf`,
  `handy-computer/cohere-transcribe-2.0-gguf`, `handy-computer/nemotron-3.5-asr-streaming-0.6b-gguf`).
  It is young: tags since October 2026, v0.6.0 on 7 December, and its README still calls the Rust
  binding "in development".
- **Not in the app's process beside whisper-rs.** whisper.cpp (through whisper-rs) and
  transcribe.cpp each link their own static ggml. The two copies share 632 global symbol names;
  a binary with both links without an error or a warning, and the result holds one `ggml_init`
  and functions only transcribe.cpp's ggml has, so at least one of the libraries runs on the
  other's ggml. That is undefined behaviour, so the trial builds one library per binary
  (`--features whisper` or `--features transcribe`). The app would need either a helper program,
  as `whisper-vulkan` already is, or one runtime for both: transcribe.cpp also runs Whisper.
- **What Cohere lacks against Whisper**, from transcribe.cpp's `cohere_v2` capabilities and
  Cohere's model card:
  - no context prompt or vocabulary, so no names-and-terms prompt
    ([Whisper notes](../../docs/local-whisper.md#names-and-terms));
  - no translation, so Whisper's translation into English stays Whisper's;
  - no streaming: it decodes windows, like Whisper, which keeps the app's pipeline but brings no
    interim captions;
  - 14 languages (English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish,
    Chinese, Japanese, Korean, Vietnamese, Arabic) against Whisper's 99;
  - in automatic mode it does not say which language it heard.
- **What Cohere has**: cancellation (the app aborts a window when the operator discards audio),
  word timestamps at 10 ms, a verbatim or clean transcript, and no 30-second frame: decoding time
  follows the audio's length, where Whisper encodes 30 seconds whatever it is given.
- **Nemotron** takes 32 locales, Chinese and Japanese only as `zh-CN` and `ja-JP`, and comes
  under NVIDIA's OpenMDW 1.1 licence, which the app's licence notices would have to carry.

## Method

- **Clips.** The app's two rehearsal recordings (`src-tauri/resources/fixtures/`, synthetic
  voices, text from `scripts/generate-rehearsal-fixtures.ps1`) and real read speech: the first 25
  distinct sentences of the FLEURS dev set (CC BY 4.0) in English, French, German, Spanish,
  Mandarin Chinese, Japanese and Egyptian Arabic, 5-25 s each. `fetch_fleurs.py` streams them.
- **Decoding.** Each clip is decoded whole, as one window. Whisper uses the app's parameters
  (`decode_params` in `src-tauri/whisper-vulkan/src/engine.rs`: greedy, no context, blank and
  non-speech tokens suppressed) without the names-and-terms prompt; Cohere uses transcribe.cpp's
  defaults with timestamps off. Nemotron is fed 160 ms pieces through transcribe.cpp's streaming
  session, then finalised; a word counts as shown once every later snapshot keeps it.
- **Models.** Whisper Base, Small and Large v3 Turbo, the app's files at its pinned revision
  (`src-tauri/src/whisper/models.rs`, hashes checked); Cohere Transcribe 2 Nano at Q8_0 (528 MB),
  Cohere Transcribe 2 (2B) at Q4_K_M (1.4 GB) and Nemotron 3.5 ASR Streaming 0.6B at Q8_0
  (751 MB). Cohere 2B and Whisper Turbo ran on the subset only, being slow on this machine.
- **Conditions.** Clean, with the language given; clean, with the language detected; and noisy:
  a synthetic room (sparse reverberation, RT60 0.6 s) plus pink noise at 5 dB SNR, seeded per
  clip, the same for every engine.
- **Score.** Word error rate after lowercasing and removing punctuation; character error rate
  for Chinese and Japanese. Numbers are not normalised ("10 km" against "dix km"), which costs
  every engine alike.
- **Machine.** A 4-core x86-64 cloud container (Linux), no graphics processor. A desktop
  processor would be faster for every engine, and Whisper's graphics-processor helper much
  faster for Whisper; the ratios between the processor runs should hold.
- **Limits.** Read speech, not lectures or meetings; synthetic noise, not a real room; one
  machine; one run each (greedy decoding is deterministic). Windows and macOS builds of
  transcribe.cpp were not tried.

## Run it

```sh
python3 -I fetch_fleurs.py DATA 25          # DATA/manifest.tsv and the clips
# DATA/all.tsv: manifest.tsv plus the rehearsal lines; DATA/subset.tsv: 10 per language
./run.sh MODELS DATA RESULTS 4               # Whisper and Cohere: about 2.5 hours on 4 cores
./run-streaming.sh MODELS DATA RESULTS 4     # Nemotron: about 40 minutes
python3 -I summarize.py RESULTS              # every run on its own clips
python3 -I summarize.py RESULTS DATA/subset.tsv   # all models on the shared subset
python3 -I rescore_zh.py RESULTS DATA/all.tsv     # Chinese after traditional-to-simplified
```

MODELS holds `cohere-transcribe-2.0-nano-Q8_0.gguf`, `cohere-transcribe-2.0-Q4_K_M.gguf`,
`nemotron-3.5-asr-streaming-0.6b-Q8_0.gguf` (from the `handy-computer` repositories above) and
the app's `ggml-base-q5_1.bin`, `ggml-small-q5_1.bin` and `ggml-large-v3-turbo-q5_0.bin`.
