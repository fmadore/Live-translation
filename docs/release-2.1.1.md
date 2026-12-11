# Live Translation & Subtitles 2.1.1

Reliability fixes for every cloud engine during quiet spells and long sessions, along with local
engine, echo-filter and Names and terms fixes from the 11 December audit.

## Cloud sessions and quiet system audio

On Windows, system-audio capture (event-driven WASAPI loopback) emits no audio packets while a
call or media player is silent. Several cloud providers react badly when audio stops arriving;
2.1.1 handles quiet stretches and long sessions across all five cloud providers
([#349](https://github.com/fmadore/Live-translation/pull/349),
[#350](https://github.com/fmadore/Live-translation/pull/350)):

- **Gemini Live Translate and Gemini Subtitles:** send a 100 ms silence keepalive every 60 seconds
  while quiet so sessions stay inside Google's 120-second client-inactivity timeout, and reconnect
  rather than ending the source if Google closes a silent socket with code 1008 for inactivity
  ([#336](https://github.com/fmadore/Live-translation/issues/336)).
- **OpenAI Subtitles (`gpt-live-transcribe`):** commit buffered speech 500 ms after live audio
  stops arriving so a quiet call no longer leaves the last utterance uncommitted; send a 100 ms
  24 kHz silence keepalive every 30 seconds; drain a just-committed turn or newly buffered speech
  on Pause and Stop ([#338](https://github.com/fmadore/Live-translation/issues/338)); and send
  `noise_reduction` matching OpenAI Translate (`far_field` for microphones, explicit `null` for
  system audio).
- **OpenAI Translate (`gpt-realtime-translate`):** send three 200 ms 24 kHz silence frames
  (600 ms) 500 ms after live audio stops so any trailing 100 ms speech chunk completes OpenAI's
  200 ms engine frame and resumed speech stays separated from the previous phrase, plus one
  200 ms silence keepalive every 30 seconds.
- **Qwen LiveTranslate:** send a 100 ms 16 kHz silence keepalive every 15 seconds while quiet
  (Qwen's server-side speech detection skips silence for billing), and reconnect with backoff on
  DashScope `Gateway:IDLE_TIMEOUT`, `idle_timeout` and `Throttling` errors instead of stopping
  the source.
- **Mistral Voxtral 3:** hand over to a fresh session when a long meeting overflows the
  65,536-token context window mid-session, while keeping setup-time glossary overflows and
  quota or billing errors fatal.
- **DeepL Voice:** pace handover backlog replay at 60 ms per 100 ms chunk (~1.67× real time),
  staying below DeepL's 2× real-time input limit while catching up with live capture.
- **Shared realtime runner:** disarm the turn-finalise timer after a sentence-closing final so an
  old deadline cannot cut the next turn early
  ([#337](https://github.com/fmadore/Live-translation/issues/337)), and measure stable-connection
  uptime from when streaming begins rather than including connection setup time
  ([#345](https://github.com/fmadore/Live-translation/issues/345)).

## Offline engines, echo filter and setup

- **Streaming checksum verification for helper models:** Vulkan Whisper and Cohere model files are
  now hashed in chunks instead of read whole into memory before checking SHA-256
  ([#339](https://github.com/fmadore/Live-translation/issues/339)).
- **Cohere helper across multiple utterances:** `transcribe-helper` now resets its per-request
  state cleanly between consecutive chunks
  ([#343](https://github.com/fmadore/Live-translation/issues/343)).
- **Echo filter punctuation:** the Both-sources echo guard ignores commas and sentence punctuation
  when matching room-microphone lines against system audio
  ([#342](https://github.com/fmadore/Live-translation/issues/342)).
- **Names and terms:** CSV import handles quoted fields containing semicolons or tabs, very large
  pastes stay bounded, and the *Clear all* confirmation resets if the list changes underneath it
  ([#340](https://github.com/fmadore/Live-translation/issues/340),
  [#341](https://github.com/fmadore/Live-translation/issues/341)).
- **Spoken language preserved for OpenAI Subtitles:** switching engines to OpenAI Subtitles keeps
  the chosen spoken language instead of resetting to automatic detection
  ([#344](https://github.com/fmadore/Live-translation/issues/344)).

## Under the surface

- Release and CI workflows check bundled `whisper-vulkan` and `transcribe-helper` builds more
  strictly, and duplicate `en-IN` entries were removed from the Google language table
  ([#346](https://github.com/fmadore/Live-translation/issues/346),
  [#347](https://github.com/fmadore/Live-translation/issues/347)).
- No command, event, error id, capability, CSP or privacy-policy change: the
  [11 December 2026 privacy policy](https://live-translation.frederickmadore.com/privacy.html)
  stands.
- Includes everything from [2.1.0](https://github.com/fmadore/Live-translation/releases/tag/v2.1.0):
  Names and terms up to 1,000 entries with paste, import and export; Gemini subtitles on
  `gemini-transcribe-live-1`; Rehearse in the spoken language for subtitles; and the Linux
  overlay focus fix, plus the direct *Download for Linux* link on the
  [home page](https://live-translation.frederickmadore.com/)
  ([#335](https://github.com/fmadore/Live-translation/pull/335)).

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_2.1.1.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v2.1.1/Live.Translation_2.1.1.msixbundle),
  with native x64 and ARM64 packages at version **2.1.1.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_2.1.1_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.
- **Linux, x64:** `Live.Translation_2.1.1_amd64.deb`,
  `Live.Translation_2.1.1_x86_64.rpm` or `Live.Translation_2.1.1_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-211-handoff)
records the package checks and the remaining Store steps.
