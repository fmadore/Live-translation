# How the local engines run

For developers: how whisper.cpp and transcribe.cpp are built into the app, what happens to the sound
between the microphone and a caption, and how the graphics processor is used.
[Offline captions](local-whisper.md) is the guide for people who use them.

Local transcription arrived in 1.6.0 ([PR #99](https://github.com/fmadore/Live-translation/pull/99)),
proposed by [@valentinrabot](https://github.com/valentinrabot) in
[issue #98](https://github.com/fmadore/Live-translation/issues/98); offline English translation
followed in 1.7.0 ([PR #121](https://github.com/fmadore/Live-translation/pull/121)), and the switch
from a failed cloud engine in [#248](https://github.com/fmadore/Live-translation/issues/248).

## Models and downloads

Whisper's four are multilingual models rather than English-only `.en` variants. The selector offers the
99 language tokens they share. The separate Cantonese token introduced in large-v3 is not offered.

Large v3 Turbo trims large-v3's decoder from 32 layers to 4, delivering accuracy close to
large-v3 at a fraction of the decoding cost (the same model Kalamu uses). Its encoder is still
large-v3's, so the processor alone needs to be fast to keep up with live speech. It was trained without
Whisper's translate task, so Live translation does not offer it: if Turbo is still selected on a switch
to translation, the app proposes Small and blocks Start until another model is chosen.

Models are pinned to Hugging Face `ggerganov/whisper.cpp` revision
`5359861c739e955e79d9a303bcbc70fb988958b1`, with exact sizes and SHA-256 digests in
`src-tauri/src/whisper/models.rs`. Downloads run over HTTPS and can be cancelled at any time.
There is no overall timeout — so a slow connection can still finish Small or Turbo — but a stalled
connection that sends no bytes for 60 seconds fails cleanly. Downloads respect manual proxy
settings in Windows Settings → Network & internet → Proxy (including its bypass list) and
`HTTPS_PROXY`/`HTTP_PROXY`; automatic proxy scripts (PAC/WPAD) are not read. Each download checks that the target drive has enough free space for the remaining bytes plus a
256 MiB reserve before connecting, writes to `<model>.part` in the models folder, and moves into
place only after size and SHA-256 match. Interrupted or cancelled downloads keep their `.part`
file and resume from the kept offset with an HTTP `Range` request (falling back cleanly to a
full download once if the server ignores ranges or the partial bytes fail verification). Stale
`.part` files from retired models and old `.tmp*` files are cleaned up automatically, while
removing a model also deletes any partial download for it. Installed files are verified again
before loading, and a model currently in use cannot be deleted or replaced.

## Cohere Transcribe

Cohere's models run in transcribe.cpp (MIT), which carries its own copy of ggml, the
library whisper.cpp is built on: the two cannot share one program, so Cohere runs in a helper,
`transcribe-helper` (`src-tauri/transcribe-helper/`), installed beside the app. The app starts it
when a session loads a Cohere model and speaks to it over its standard input and output with
the same messages as the [Vulkan helper](#graphics-processor). Audio goes through the same
[speech detection](#speech-detection), windows and reconciliation as Whisper's; the helper returns
one caption a sentence from the model's word timings. Speech detection matters more here: given
pure silence, Cohere Nano invents a sentence, and speech detection keeps silence from reaching it.
If the helper fails on a window of audio, the app starts it again and decodes that window once more;
a second failure on the same window stops the source with an error.

The models are the quantised GGUF conversions by the makers of transcribe.cpp, pinned by revision
on Hugging Face (`handy-computer/cohere-transcribe-2.0-nano-gguf` at `e964315c`,
`handy-computer/cohere-transcribe-2.0-gguf` at `c5ee570b`), with sizes and SHA-256 digests in
`src-tauri/src/whisper/models.rs`; downloads work as [above](#models-and-downloads). The helper checks the size
and digest again before loading, and refuses any model that is not Cohere's.

The choice rests on a trial
([`experiments/cohere-transcribe`](https://github.com/fmadore/Live-translation/tree/main/experiments/cohere-transcribe),
177 clips of read speech in seven languages, on a 4-core processor): Cohere Nano made about as few
errors as Large v3 Turbo and a third of Small's, while decoding each window about 25 times faster than
Turbo on the processor. In a simulated noisy room, Nano made about a quarter of Small's errors and
Cohere 2B half of Nano's. Over a 10-second window, Nano takes about half a second on such a processor,
where Small takes about four.

With automatic detection, Cohere does not say which language it heard, so each window is detected
afresh, where Whisper reuses the language of the last long window for a short one.

## Translation into English

Whisper's translation is a separate provider, `whisper-translate`, for the same reason as the two Gemini
engines: it serves the other mode. It runs exactly the pipeline described here and differs only in the
task whisper.cpp is given (`translate`). Any caption language but English is refused with the message
every engine gives for a language it cannot write.

A window cut where nobody pauses has its last second heard again by the next one, and that overlap is
trimmed by comparing the English. A translation of that second
can be worded differently in each window, so an occasional repeated phrase at a boundary is more likely
than in transcription.

## Names and terms

The [Names and terms](names-and-terms.md) list feeds Whisper's decoder prompt. The entries, joined with commas, act as preceding
context for every window to steer the spelling of names, institutions and jargon. During English
translation, it helps Whisper recognise names carried into English.

- **Size limit:** whisper.cpp allows up to 223 prompt tokens (half its 448-token text context
  minus the opening token), enough for a few dozen names. Because whisper.cpp would otherwise keep
  the *end* of a longer prompt, the app tokenises the list once at Start and keeps as many entries
  from the top as fit (`whisper/prompt.rs`).
- **Per-window handling:** tokens are passed via `set_tokens` rather than `set_initial_prompt`,
  avoiding repeated tokenisation and C-string leaks. `no_context` still drops earlier window text,
  and whisper.cpp drops the prompt during high-temperature fallbacks.
- **Prompt echoes:** over indistinct noise, Whisper can repeat its prompt back as a caption. Any
  segment consisting solely of two or more listed terms in list order is dropped, while a term
  spoken naturally is kept. [Speech detection](#speech-detection) prevents most noise from reaching
  the model in the first place.

`local_whisper_smoke` verifies the prompt with the real tokeniser (including truncating a
100-entry list) and confirms that 25 seconds of silence or faint noise produce no captions, and
that pause-heavy speech reads as what was said rather than the prompt terms. Because speech
detection keeps everything from a window's first words to its last, pauses included, it never
hands Whisper a near-empty window dominated by the prompt.

## Speech detection

Before a window is decoded, Silero's voice-activity model (v5.1.2, MIT, 864 KiB) looks for
speech in it (`whisper/vad.rs`, from
[#187](https://github.com/fmadore/Live-translation/issues/187)). A window with none is not
decoded at all: no processor time is spent on a quiet room, a paused call or music, and Whisper
gets no chance to invent text over it. A window with speech has every detected speech stretch extracted with a 0.2 s margin, joined
together with 0.1 s silence gaps (`Speech::join` in `whisper/vad.rs`) so long pauses inside a
window are never decoded, and its captions map back to their real session times.

- **Bundled, not downloaded.** The model ships with the app under `resources/models/`, so it
  works for an operator who downloaded a Whisper model before this version and is offline at
  the event. Its size is checked when a session starts; if it is missing or will not load, the
  session logs it and decodes every window, as before.
- **Not whisper.cpp's own switch.** whisper.cpp applies its `vad` parameter only in
  `whisper_full`, while whisper-rs calls `whisper_full_with_state`, where it does nothing. The
  app runs whisper-rs's standalone `WhisperVadContext` instead, one per session, on the
  processor, whatever decodes the windows.
- **Never at the cost of words.** If detection fails on a window, the whole window is decoded.
  The conservative silence gate in the segmenter still runs first and still drives window
  endings.
- **It also says where to cut.** A full live window ends at the longest pause after its sixth
  second, so that a sentence is not cut in two and captioned as two. A speaker who does not stop
  for about half a second in that time is still cut mid-sentence. Cohere ends whatever it is given
  with a full stop, so the one it writes at such a cut is left out (`without_invented_stop`).
- **Cost.** About 80 ms of processor time for 20 s of speech in a release build, under 1% of
  real time.

## Loops and credits

Over noise, music or silence, Whisper is known to loop and to write the subtitle credits it
learnt from its training data. Each caption is cleaned before it is shown (`reconcile.rs`,
ported from Kalamu):

- a word said six or more times running, or a group of up to eight words four or more times,
  is kept once ("merci merci merci merci merci merci" becomes "merci"); words repeated a few
  times, as people do ("non, non, non"), are kept;
- credits such as *Sous-titres réalisés par la communauté d'Amara.org* or *Subtitles by…* are
  dropped;
- the same line a third time in a row is dropped: people repeat themselves, but rarely three
  windows running.

## Decoder thresholds

whisper.cpp's whole-pass thresholds stay at its defaults (`entropy_thold` 2.4,
`logprob_thold` -1.0); `reconcile.rs` applies the no-speech and log-probability pair to each
segment instead. OpenWhispr raised the entropy threshold to 2.8 and lowered the log-probability
one to -1.25 for dictation, which cut invented closing lines from 2.25% to 0.06% of 4,814
dictations, but kept the defaults for meetings: the higher entropy threshold sends more windows
into whisper.cpp's temperature fallback, which decodes a window up to six times, and a
continuous stream cannot afford that. Live captions are that continuous stream, and speech
detection, the per-segment pair and the loop and credit filters already remove the lines those
thresholds target.

## Graphics processor

**Use the graphics processor**, under the model, is on by default. Where it finds nothing
usable, or fails, Whisper runs on the processor exactly as before. Under the switch, the setup
says where the latest session decoded (*Latest session: graphics processor (NVIDIA GeForce RTX
4060)*), and, when the graphics processor could not be used, what it reported; during a
session, that report is also on the stage. Each source sends it on `whisper-engine` as it
starts, and again if the graphics processor fails mid-session. A debug build's output names the
device too (`Whisper model loaded device=…`).

- **macOS: Metal, in the app.** Every Apple silicon Mac has a graphics processor, and whisper.cpp
  runs on it with Metal, its shaders built into the app, as in Kalamu. `build.rs` links clang's
  runtime library, which Metal's version checks need.
- **Windows and Linux: Vulkan, in a helper program.** whisper.cpp's Vulkan backend calls the Vulkan loader
  (`vulkan-1.dll`, installed by graphics drivers) directly: an app linking it would not start on
  a PC without one, and would initialise Vulkan even to run on the processor. So Vulkan lives in
  `whisper-vulkan.exe` (`src-tauri/whisper-vulkan/`), installed beside the app; on Linux, where
  the loader is `libvulkan.so.1`, `whisper-vulkan` in `/usr/bin`. A session
  starts it, sends it the model to load and each window to decode over standard input and
  output, and parks the loaded model in an idle cache for 180 seconds after Stop so a quick
  restart avoids reloading weights or respawning the helper (releasing the file lease while
  parked and evicting immediately before re-download, removal or quit). A model that a failed
  graphics processor moved to the processor is not parked, so the next start tries the graphics
  processor again; one on a PC where the helper found none to use is, since trying again would
  only repeat the search. On Windows a job object
  terminates the helper if the app dies; on Linux `PR_SET_PDEATHSIG` does the same (the signal
  follows the thread that started the helper, so one thread that lives as long as the app starts
  them all), and on Unix
  the app also tracks active helper PIDs and stops them on exit. On macOS, quitting cleanly
  drops any cached or active Metal context before exit. The decoding parameters and the messages are one file,
  `whisper-vulkan/src/engine.rs`, compiled into both, so a window is decoded the same way
  wherever it runs.
- **Which device.** The helper takes the rules Kalamu measured for its OCR models: a graphics
  card (NVIDIA, AMD Radeon RX or Pro, Intel Arc A or B) before integrated graphics, Microsoft's
  Direct3D 12 layer last; never a software renderer, a device under 2 GiB, or Snapdragon's
  Adreno, where Vulkan computed wrong answers that end normally, so no fallback would catch
  them. Snapdragon X laptops instead use the [Hexagon NPU helper](#hexagon-npu) for Whisper Tiny,
  Base and Small, and stay on the processor for Large v3 Turbo and Cohere.
- **When it fails.** A helper that cannot start (no Vulkan loader), finds no usable device or
  cannot load the model leaves the session on the processor from the start. One that fails or
  stops answering later (out of graphics memory, a driver fault; a minute without an answer,
  counted from the start of the window's write, so a helper that stops reading its input is
  caught too) is stopped, and the session continues on the processor from that window, which
  it decodes again there. Its crash never takes the app with it. Discarding the backlog stops
  it at once, even mid-write.
- **Why it failed.** The app sees only an exit code when the helper dies, and a bare "could not
  load the model" when it answers that a request failed, so it keeps the last 40 lines the
  helper wrote to standard error since that request and picks the one that says why
  (`helper.rs::cause`, after OpenWhispr's reading of the same libraries' output): an exception
  whisper.cpp caught while loading (`vk::…: ErrorOutOfDeviceMemory`), ggml-vulkan's own check
  before it exits (`ggml_vulkan: error ErrorDeviceLost at …`), then any line with an error word,
  skipping the warnings the backends recover from (a buffer in ordinary instead of pinned
  memory, the Vulkan loader skipping a driver), then an assertion, then whisper.cpp's bare
  "failed to load model". A helper that could not start at all is named by its Windows status:
  `STATUS_DLL_NOT_FOUND` is a PC without the Vulkan loader. At most 300 characters reach the
  interface, untranslated, under its own sentence.
- **It ends with the app.** The helper ends when its input closes, so also whenever the app exits,
  however it exits, but not while it is stuck in a hung driver call. On Windows it is therefore
  put in a job object that ends it when the app's handle to the job closes, which Windows does
  at exit, so a hung helper cannot be left holding the graphics processor. The same call can
  outlast the app's own kill, after a window timed out or its audio was discarded, so the app
  waits five seconds for a killed helper and then goes on without it, and the log says so.
- **Integrity.** The helper reads the model through Rust's filesystem API and checks its size
  and SHA-256 again before whisper.cpp sees it, as the app does.
- **Speed is not measured yet.** GitHub's runners have no graphics processor. Before an event,
  try the room's own speech on the event's computer, with the switch on and off.

## Hexagon NPU

On Windows ARM64 laptops with a Qualcomm Hexagon NPU (Snapdragon X series), Whisper Tiny, Base
and Small can run in `whisper-npu.exe` (`src-tauri/whisper-npu/`), a separate helper program that
speaks the same framed `helper_common::protocol` stream as `whisper-vulkan` and uses the same
**Use the graphics processor** switch. Large v3 Turbo has no Qualcomm NPU export and stays on the
processor, as do Cohere's models.

- **Dynamic ONNX Runtime + QNN loading.** `whisper-npu` loads `onnxruntime.dll` (1.30.0) and
  `onnxruntime_providers_qnn.dll` (2.7.0) dynamically at runtime from `npu-runtime/` beside the
  executable (or `WHISPER_NPU_RUNTIME_DIR` for tests) through `libloading`, targeting ONNX
  Runtime's C API v22+. Building and unit-testing the crate requires no native SDK, so every CI
  lane compiles, lints and tests it. Telemetry is disabled before any session starts
  (`ORT_DISABLE_TELEMETRY=1` and `DisableTelemetryEvents`), and CPU execution fallback is disabled
  (`session.disable_cpu_ep_fallback = "1"`) so a missing or failing NPU always returns an error
  and lets the app fall back cleanly to in-process `whisper.cpp` on the processor.
- **Unicode paths.** `whisper-npu.exe` embeds a Windows UTF-8 `activeCodePage` manifest and enters
  the model directory via Unicode-aware `set_current_dir` (restored immediately after
  `CreateSession`) so ONNX Runtime's QNN EpContext loader opens pure-ASCII relative filenames
  (`encoder.onnx`, `decoder.onnx`) and works under accented or CJK Windows usernames.
- **Precompiled models and verification.** On Snapdragon machines where `whisper-npu --probe`
  reports a Hexagon NPU, downloading Tiny, Base or Small fetches both the GGML file (used for
  **Test this computer**'s processor pass and mid-session CPU fallback) and Qualcomm AI Hub's
  pinned precompiled v0.70.0 archive (`qaihub-public-assets.s3.us-west-2.amazonaws.com`, Apache
  2.0, verified by SHA-256). The app unpacks only `encoder.onnx`, `encoder.bin`, `decoder.onnx`
  and `decoder.bin` into `whisper-models/npu-<size>/` via its pure-Rust streaming ZIP reader
  (`whisper/zip.rs`), verifies their sizes and 4-file domain-separated manifest SHA-256, and
  deletes the zip archive. `whisper-npu` stream-verifies the same 4-file manifest before loading
  any model. Upgraded installations that already have the GGML file stay usable offline and show
  a **Download NPU files** button beside **Remove model**.
- **Decoding parity.** `whisper-npu` computes the 80-band Slaney log-mel spectrogram with
  `rustfft`, embeds the compressed `multilingual.tiktoken` BPE vocabulary (MIT, ~370 KiB) for
  prompt tokenisation and UTF-8 decoding, and runs greedy decoding inside Qualcomm's 200-token
  context (`text_context = 108`, up to 53 prompt tokens) with language detection, English
  translation, OpenAI Whisper timestamp grammar rules, per-window no-speech probability,
  per-segment mean log-probability, and bounded single-segment previews.
- **Measured on Snapdragon X Elite.** In `local_whisper_npu_smoke` on a 12-core Snapdragon X Elite
  (`X1E80100`, Hexagon NPU driver `30.0.225.10000`), Tiny decoded the 20.8 s English rehearsal in
  0.74 s (28× real time) with live previews starting at 1.0 s; 10-second windows take ~0.26–0.28 s
  on Tiny, ~0.36–0.41 s on Base (`sustained_high_performance`), and ~0.73–0.83 s on Small, with
  zero errors on English and French on Small.
- **Licensing.** ONNX Runtime (`1.30.0`) and the ONNX Runtime QNN execution provider wrapper
  (`2.7.0`) are MIT-licensed, and the optional Qualcomm AI Hub precompiled Whisper archives are
  Apache 2.0. The Qualcomm QNN HTP runtime libraries (`QnnHtp.dll`, `QnnSystem.dll`,
  `QnnHtpV73Stub.dll`, `libQnnHtpV73Skel.so`, `libqnnhtpv73.cat`) are proprietary software of
  Qualcomm Technologies, Inc., distributed solely as object code incorporated in the Windows ARM64
  Microsoft Store package under Qualcomm's AI Stack License (full text and upstream notices
  bundled beside them in `npu-runtime/Qualcomm_LICENSE.pdf` and
  `npu-runtime/onnxruntime-qnn-ThirdPartyNotices.txt`, summarised in
  [`onnxruntime-qnn.txt`](https://github.com/fmadore/Live-translation/blob/main/src-tauri/resources/licenses/onnxruntime-qnn.txt)).
  Turning off **Use the graphics processor** runs Whisper on the CPU without loading QNN.

## Audio handling and limits

Capture produces about 100 ms of 16 kHz mono PCM16 per frame. A bounded queue gives the disk
writer 30 seconds of scheduling slack. The inference worker reads an anonymous local temporary
file rather than the cloud clients’ low-latency queues, so delayed recognition does not
trigger their stale-audio discard. On Linux the file is in the app's cache directory, since `/tmp`
is memory on several distributions. Buffering is limited to 2 GiB per source (roughly 18 hours
of audio without the reader catching up and resetting the file); disk-full, I/O failure and
writer overflow stop the source and report that its transcript may be incomplete. Memory does
not grow with the audio backlog.

Recognition uses windows of up to roughly 10 seconds, one second of overlap and conservative
silence endpointing. A window is decoded into final captions once it is over; what is shown until
then are [previews](#words-before-a-window-is-over). A final short window is padded for inference and its timestamps are clamped to the
actual audio duration. Pauses keep the meeting's elapsed time, and each window's time is taken
from the capture timestamp of the audio it starts in rather than counted in samples, so a
capture clock running slightly fast or slow cannot drift caption times over a long meeting.

When the backlog exceeds 30 seconds, windows grow to about 28 seconds until it has cleared.
Whisper encodes 30 seconds of audio however short the window is, so long windows clear a
backlog with roughly a third of the encoder passes; timestamps are unaffected.

Text repeated across the second of overlap is removed only where the timestamps actually
overlap; later repetitions are kept. It is compared word by word, ignoring case and
punctuation ("there" does not match "here"); Chinese, Japanese, Thai and other scripts written
without spaces are compared by character. whisper.cpp already drops a window it judges silent;
the app additionally drops a segment only when the window's no-speech probability is above 0.6
**and** the segment's mean token log-probability is below −1 (whisper.cpp's own thresholds,
applied per segment), which removes the "Thank you." Whisper invents over room noise without
dropping confident speech. whisper.cpp 1.8.3 works out that probability only where it detects the
language, and with a chosen one neither acted up to 2.7.0
([#415](https://github.com/fmadore/Live-translation/issues/415)). From 2.8.0,
`engine.rs` asks for it at the start of every pass, for the price of one more token, which also puts
it where whisper.cpp looks: a silent pass is left out at once, instead of being decoded up to six
times. Measured on 29 December 2026 with a chosen language and no speech detection in front: Tiny and
Base wrote something in all of 73 windows of silence and noise, and now in none. Several people
murmuring at once still count as speech about half of the time. Of 387 windows of real speech with
Tiny, Base and Small, clean to very noisy, none lost a word to it. Large v3 Turbo never says that
nobody speaks: it gives silence and noise a probability of 0, with a detected language too, so the
filter does not act there and only the speech detection in front keeps them out.
Text that is not valid UTF-8 loses only the broken character.
Accuracy at window boundaries, with background noise and with code-switching still needs
testing in real meetings. Whisper can misrecognise speech or hallucinate text.

With **Detect automatically**, every window of 3 seconds or more detects its own language, so a
French/English room is followed as speakers alternate. A shorter window — a quick reply, a
name, the last words before a pause — reuses the language detected on the last longer window
that produced captions, because a second or two of audio is where detection is least reliable
and most likely to turn a phrase into the other language. A chosen spoken language is always
respected.

Pause stops new audio from reaching transcription or its temporary file; the backlog already
there is still processed. When no new audio has arrived for a second — after Pause, or when system
audio goes quiet because nothing is playing — the audio already held is transcribed straight
away instead of waiting for more. Normal Stop drains input and the final partial window
without the cloud pipeline’s five-second limit. An explicit discard token interrupts
inference. Temporary audio is delete-on-close and cannot be recovered after the process exits;
see [privacy](privacy.md).

## Words before a window is over

A caption that waits for the end of its window comes ten seconds or more after its first words. With
**Show words as they are spoken**, on unless turned off, what there is of a live window is therefore
decoded every second or two and shown, as the unfinished words of a cloud engine are
([#391](https://github.com/fmadore/Live-translation/issues/391), `whisper/preview.rs`). A preview has
the turn that the window's first caption will have, so that caption takes its place; when the window
turns out to hold nothing, a final caption without text takes it back, and the caption before it is
shown again for what is left of its time. The transcript and Zoom go by the final captions, which are
decoded as they were without previews.

- **What it costs.** Whisper encodes a frame of 30 seconds however little it is given. A preview is read
  in about ten of them, as one segment, with a limit on its length and no second try at a doubtful text:
  with Tiny and Base, a third of the time of a full window. In a trial on 20 beginnings of the
  rehearsal recordings, 76 % of the first words were those of the full decoding with Tiny, and 92 % with
  Base. whisper.cpp 1.8.3 would go on using the short frame to detect the language of the next window, so
  `engine.rs` sets it back after each preview.
- **When one is made.** Only when there is nothing else to read, at most once a second, and after a rest
  twice as long as the last one took, so for a third of the time at most. One that takes more than two
  seconds is given up, and no other is tried for 15 seconds, then 30, and so on up to five minutes: a
  computer that is too slow for them needs its time for the windows. In the app's own process a preview
  ends as soon as a window of the other source is waiting; a helper finishes the one it has begun.
- **What it brings.** In the app on four x64 cores at 2.1 GHz, the first words of the rehearsal came 1.2
  seconds after they were spoken with Cohere Nano and 1.5 with Tiny, or 3.6 and 4.1 with the language
  detected. Without previews they came after 12 and 14.
- **What is shown of it.** All that the latest reading says, but for the last word when the speaker is
  still talking, since the end of the sound has often cut it. Words that two readings in a row agree on are
  changed only once two agree on others. What has been captioned already is left out, and so are loops,
  credits and what counts as silence.
- **In which language.** The one chosen, or else that of the window before until three seconds have been
  spoken. It is then detected, once for the window.

## Threads and other programs

A window is decoded with at most half the logical processors on Windows and x64 (one thread per core
on SMT processors, and within the unparked cores on Windows-on-ARM Snapdragon laptops, where Windows
11's Balanced power plan keeps half the cores parked even under multi-thread load) or all but one core
on Linux and macOS ARM64, and never more than eight threads. With Both sources, the two take turns
rather than decode at the same time.

It takes no more than other programs and Windows core parking leave available. ggml's threads meet
after every operation, hundreds of times for each word, and spin while they wait for one another; when
a program takes the core of one — or Windows keeps cores parked — all the others spin until that one
runs again. On a computer with four cores, beside two programs that were each using one, Whisper Tiny
needed more than 15 seconds for a ten-second window with four threads and two seconds with two; on a
12-core Snapdragon X Elite under Windows 11 Balanced mode (where 6 of 12 cores stay parked), Tiny
needed 0.37 seconds with 6 threads and more than 15 seconds with 7 or 8 even when idle
([`experiments/whisper-speed`](https://github.com/fmadore/Live-translation/tree/main/experiments/whisper-speed)).
So the app counts non-idle system time and its own process time separately (parked cores appear as
idle in `GetSystemTimes`, never in non-idle busy time) and, on Windows, reads how many cores are
actually unparked (`GetSystemCpuSetInformation`), remembering that ceiling across idle pauses. A
window crowded by other programs or parked cores is begun again with fewer threads
(`helper-common/src/threads.rs`). While decoding on Windows, the process also opts out of background
EcoQoS throttling (`ProcessPowerThrottling`) so a session behind Zoom or Teams is not contained to the
smallest efficiency cluster. Once other programs finish, the next window gets the cores back. The
Cohere helper does the same. On Metal and Vulkan the graphics processor does the work, and the number
is fixed.

## Testing the computer

**Test this computer** (`whisper/speed.rs`, `src/lib/computerTest.ts`) times the downloaded models one
after the other, from the smallest. A model reads the English rehearsal recording, 21 seconds long,
through the same windows, speech detection and reconciliation as a session, on the processor and then on
the graphics processor if **Use the graphics processor** is on and there is one. It gets 25 seconds on
each. The result is a time and the length of audio done in it, so a model that is stopped half-way has
still been timed. Whisper reads a window in one go that nothing can interrupt, which takes a large model
most of a minute on a slow computer. A Whisper model therefore reads a preview first: one that needs more
than a third of the 25 seconds for that would not be done with a window in time, and is not given one.

- **Threads.** The first model that is quick enough decodes eight seconds of the recording from fewest
  to most threads: half and three quarters of the usual count, the usual count, and one for each
  logical processor but one, twelve at most — capped on Windows at the cores the OS actually unparks
  under a brief 150 ms probe (`unparkable_cores`), so the test does not stall on parked cores. It
  measures each count up to twice within six seconds, and keeps lower-count timings if a higher count
  times out. The lowest number within 10 % of the quickest is kept in the interface's storage and sent
  with every session, as the most threads a window may use. Beside busy programs it is not tried, and
  the results say that the computer was busy.
- **What keeps up.** Live, the time for a second of audio has to be at most half a second, over all sources
  together: the rest is for a faster speaker, for the words shown before a window is over and for the
  programs of the meeting. A recording may take as long as it lasts.
- **The graphics processor's words** are compared with the recording's text. Some drivers compute wrongly
  and report no error, so a quick result alone would be no reason to use one. One that fails is replaced by
  the processor, as in a session, and the results name the models that it failed with. One that was not
  done with the first window in time is slower than the processor, and not called wrong.
- **A model that is not downloaded** is named when it is more accurate and, from the measured times of the
  six models relative to each other, would keep up with a third of the time to spare.

Nothing is captured or sent. Start, a recording and Quit end a test, as its own button does
(`session/model_test.rs`). It may go on for some seconds until the model can be interrupted: a session
waits for that one second at most, and Quit two.

## Building

`whisper-rs` 0.16.0 vendors whisper.cpp 1.8.3 through `whisper-rs-sys` 0.15.0, both pinned
exactly in `Cargo.toml`. The CPU backend is statically linked, with Metal added on macOS. No
Python, CUDA or Whisper model is bundled in the installer; the speech-detection model and, on
Windows and Linux, the Vulkan helper are. Model loading uses Rust’s filesystem API so non-ASCII
Windows usernames work.

Install LLVM/Clang with libclang, CMake and Ninja alongside the normal Rust/Tauri Windows
prerequisites. Run in a Visual Studio Developer PowerShell for the target architecture:

```powershell
$env:CC = 'clang-cl'
$env:CXX = 'clang-cl'
$env:CXXFLAGS = '/EHsc'
$env:CMAKE_GENERATOR = 'Ninja'
$env:LIBCLANG_PATH = 'C:\Program Files\LLVM\bin'
npm ci
npm run tauri dev
```

`npm run tauri dev` and an ordinary build run Whisper on the processor: the Vulkan helper is a
separate package in the same Cargo workspace (`src-tauri/whisper-vulkan`), built only for a
release, where `tauri.vulkan.conf.json` declares it as a sidecar. To build it, install LunarG's
[Vulkan SDK](https://vulkan.lunarg.com/sdk/home) (it sets `VULKAN_SDK`), then:

```powershell
node scripts/build-whisper-vulkan.mjs x86_64-pc-windows-msvc   # or aarch64-pc-windows-msvc
npm run tauri build -- --config src-tauri/tauri.vulkan.conf.json
```

The script builds in `\wv` at the root of the drive (the runner's temporary folder on CI;
`WHISPER_VULKAN_TARGET_DIR` chooses another): under `src-tauri\target`, the folders ggml makes for
its Vulkan shader generator exceed Windows' 260-character path limit and the build fails.

The [Cohere helper](#cohere-transcribe) is another package in the workspace
(`src-tauri/transcribe-helper`), also built only for a release, with CMake and the same compiler
as the app and no SDK. `tauri.vulkan.conf.json` declares it beside the Vulkan helper on Windows
and Linux, and `tauri.cohere.conf.json` alone on macOS:

```powershell
node scripts/build-transcribe-helper.mjs x86_64-pc-windows-msvc   # or another target
```

The [Hexagon NPU helper](#hexagon-npu) (`src-tauri/whisper-npu`) is bundled in the Windows ARM64
MSIX package only (`tauri.arm64.conf.json`), together with the eight pinned ONNX Runtime 1.30.0
and Qualcomm QNN 2.7.0 runtime files staged into `src-tauri/npu-runtime/`:

```powershell
node scripts/build-whisper-npu.mjs aarch64-pc-windows-msvc
```

To try it from a development build on a Snapdragon laptop, copy
`src-tauri/binaries/whisper-npu-aarch64-pc-windows-msvc.exe` beside the app's executable as
`whisper-npu.exe` and copy `src-tauri/npu-runtime/` beside it.

Its ggml is built for the instruction sets below too, through `TRANSCRIBE_CMAKE_ARGS` in
`.cargo/config.toml`, so the same processor check covers it. A development build looks for
`transcribe-helper` beside its executable; build it with `cargo build -p transcribe-helper` and
copy it there to try Cohere.

To try it from a development build, copy `src-tauri/binaries/whisper-vulkan-<target>.exe` beside
the app's executable as `whisper-vulkan.exe`. On Linux the same script takes
`x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`, needs the distribution's Vulkan
headers and `glslc` rather than LunarG's SDK, and builds in `src-tauri/target`
([Linux notes](linux.md#building)).

The native Windows ARM64 backend requires Clang; plain MSVC cannot compile this version of
GGML’s ARM CPU code. CI and release packaging use native Windows x64 and ARM64 runners with
the same compiler setup. Real-time throughput is not guaranteed.

Beside the model itself, whisper.cpp works in a state of about 230 MB with Base, 330 MB with Small
and 410 MB with Large v3 Turbo. Both sources share one, in the app as in the graphics processor
helper, because they take turns and no window is decoded with the text before it; the app gives
it back when the session ends, while the model stays loaded for three minutes.

### Processor requirements

`.cargo/config.toml` builds GGML's CPU code for a fixed instruction-set level rather than the
build machine's, because GGML's quantised maths has no fast path below it and Small would not
keep up with speech:

| Architecture | Built for | Checked at runtime |
| --- | --- | --- |
| x64 | AVX2, FMA, F16C, SSE4.2 — clang-cl's `/arch:AVX2`, which also allows BMI1, BMI2, LZCNT, MOVBE and POPCNT | All of those (Intel Haswell, AMD Excavator/Zen and later, including Alder Lake-N) |
| ARM64 | `armv8.2-a+dotprod+fp16` | Dot-product (Snapdragon 850 and later); Windows reports FP16 only on recent builds, and every SoC with dot-product has it |

`src-tauri/src/whisper/cpu.rs` checks this before any whisper.cpp code runs — model load,
context creation, the smoke test — because GGML code built for AVX2 stops the whole app with
an illegal instruction on an older processor. Such a PC is refused with a translated
explanation, and the setup sheet learns it before Start through `whisper_cpu_support`. The
other engines are unaffected. CI proves the x64 side by running the test binary under Intel SDE
emulating Goldmont Plus (the pre-AVX core in budget Celeron and Pentium Silver laptops): the
binary starts without executing AVX code and the gate reports the processor unsupported.

The whisper-rs-sys build script does not watch these variables. After changing them, run
`cargo clean -p whisper-rs-sys` and bump the Rust cache `prefix-key` in the workflows, or the
old native libraries are reused.

Whisper.cpp, transcribe.cpp and the OpenAI model weights use the MIT licence; whisper-rs uses
the Unlicense; Cohere's model weights use the Apache 2.0 licence. Their notices are included
under `resources/licenses` and bundled with the app.

## Validation

CI builds, lints and tests the application on Linux, Windows x64, Windows ARM64 and macOS
(`macos-26`, Apple silicon). The opt-in
`local_whisper_smoke` test downloads the pinned Tiny model and runs the production buffering,
segmentation and inference path over bundled English (auto-detect) and French
(explicit-language) recordings, then translates the French one into English with its language
detected. It checks recognisable transcript content, monotonic timestamps and complete EOF
draining:

```sh
cd src-tauri
cargo test --locked --all-features local_whisper_smoke -- --ignored --nocapture
```

`local_whisper_vulkan_smoke` runs the same recordings through the Vulkan helper named by
`WHISPER_VULKAN_HELPER`. CI's Linux lane runs it on Mesa's software renderer (lavapipe), which
the helper accepts only when a test asks:

```sh
cd src-tauri
cargo build -p whisper-vulkan
GGML_VK_VISIBLE_DEVICES=0 WHISPER_VULKAN_HELPER=$PWD/target/debug/whisper-vulkan \
  cargo test --locked --all-features local_whisper_vulkan_smoke -- --ignored --nocapture
```

`local_cohere_smoke` runs the same recordings through the Cohere helper named by
`TRANSCRIBE_HELPER`, with the Cohere Nano model named by `TRANSCRIBE_HELPER_MODEL`, and checks
that 25 seconds of silence give nothing. CI downloads the pinned model and runs it on every
system:

```sh
cd src-tauri
cargo build -p transcribe-helper
TRANSCRIBE_HELPER=$PWD/target/debug/transcribe-helper TRANSCRIBE_HELPER_MODEL=/path/to/cohere-transcribe-2.0-nano-Q8_0.gguf \
  cargo test --locked --all-features local_cohere_smoke -- --ignored --nocapture
```

`cargo test -p transcribe-helper` covers its messages, the integrity check and the sentences it
makes from word timings. `cargo test -p whisper-npu` covers IEEE 754 float16 conversion, language
IDs, log-mel filterbanks, embedded BPE tokenisation, greedy timestamp/language/prompt/preview
decoding, and 4-file NPU manifest verification; on a Snapdragon laptop, `local_whisper_npu_smoke`
runs the full production pipeline through `whisper-npu` under a non-ASCII directory path.

The helper's own tests (`cargo test -p whisper-vulkan`) cover the messages, broken streams,
device choice and the integrity check; the app's cover speech spans, the bundled model finding
the rehearsal's speech and nothing in silence, loops and credits, Turbo's refusal to translate,
and the graphics switch's default.

Unit tests cover language vocabulary, corrupt model rejection, active-model protection,
writer overflow, pause filtering, final-tail handling, timestamp gaps and producer failure
ordering; the processor check; downloads against a loopback HTTP server (verified install,
hash mismatch, oversized body, stalled connection, cancellation, partial-file clean-up); the
spool's idle signal and size limit; the segmenter's gap threshold, jittered and drifting
timestamps, long windows and idle flush; segment reconciliation (overlap by word and by
character, clamped and monotonic times, broken UTF-8, the no-speech filter); short-window
language reuse; thread counts; and the translate task reaching whisper.cpp. Validation tests
cover translation's English-only target and its lack of a second language. UI tests cover
persisted multilingual settings, model/progress controls, the unsupported-processor engine
card, the close prompt's pending audio, and translation's engine card, English-only note and
captions without original speech. For PR #99 (4 October 2026) the smoke test passed on ARM64,
including non-ASCII model paths, and all seven PR CI jobs passed on
[run 37196818518](https://github.com/fmadore/Live-translation/actions/runs/37196818518).

Before release, test packaged x64 and ARM64 applications on real devices: download/cancel/remove,
relaunch offline, microphone and Teams/application loopback, Both sources, pause/resume, long
backlogs, Stop/discard, quitting with a backlog, exports, non-Latin speech and clean
uninstall; a model download behind a proxy configured in Windows Settings; and an x64 PC
without AVX2, where Whisper must be listed as unavailable and the demo selected. CI audio
fixtures do not establish microphone permissions, actual conference-call capture quality or
battery performance. Package acceptance is tracked in the
[roadmap](https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md#open-verification).
