# Live Translation & Subtitles 2.3.0

More resilient offline and cloud sessions: resumable local model downloads, mid-session Bluetooth
headset and default-device recovery on Windows (fixing the `RPC_E_CHANGED_MODE` microphone error),
session keep-awake, instant local restarts via an idle model cache, a spoken-language hint for
Mistral Voxtral Realtime 3, real provider usage metering for Gemini and Mistral, and automatic
detected-language badges with right-to-left rendering on Gemini subtitles.

## Offline engines and device reliability

- **Mid-session Bluetooth and default-device recovery:** fixes the Windows `RPC_E_CHANGED_MODE`
  (`os error -2147417850`) failure when opening the default microphone on a UI thread, and recovers
  in place when Bluetooth headphones connect or switch profiles (A2DP ↔ HFP) or when the system
  default microphone or output device changes mid-session — without interrupting the other audio
  source ([#366](https://github.com/fmadore/Live-translation/pull/366)). Explicitly chosen
  non-default devices stay pinned and single-application capture stays scoped to its process.
- **Resumable model downloads and free-space check:** interrupted or cancelled Whisper and Cohere
  downloads keep their `.part` file and resume via HTTP `Range` requests on the next attempt,
  after checking that at least 256 MiB of spare disk space remains
  ([#364](https://github.com/fmadore/Live-translation/issues/364),
  [#365](https://github.com/fmadore/Live-translation/pull/365)).
- **Multi-stretch Silero speech detection:** long speech spanning several pauses splits cleanly
  into timestamped stretches without feeding long silences to Whisper or Cohere
  ([#365](https://github.com/fmadore/Live-translation/pull/365)).
- **Keep-awake during live sessions:** prevents the computer from sleeping while a live session
  runs (`PowerCreateRequest` on Windows, IOKit on macOS, `systemd-inhibit` on Linux) and releases
  the hold as soon as the session stops or the app quits
  ([#365](https://github.com/fmadore/Live-translation/pull/365)).
- **180 s idle local model cache and clean helper shutdown:** back-to-back local sessions reuse the
  loaded model immediately instead of reloading from disk, and helper processes (`whisper-vulkan`
  and `transcribe-helper`) shut down cleanly on app exit (with `PR_SET_PDEATHSIG` on Linux and
  explicit Metal context release on macOS)
  ([#365](https://github.com/fmadore/Live-translation/pull/365)).

## Cloud engines

- **Mistral spoken-language hint:** Mistral subtitles (Voxtral Realtime 3) now accept an optional
  spoken language (98 ISO 639-1 codes, or automatic detection) to anchor transcription on accented
  or short utterances ([#365](https://github.com/fmadore/Live-translation/pull/365)).
- **Real provider usage metering:** Gemini (Translate and Transcribe `usageMetadata`) and Mistral
  (`transcription.done` billed audio seconds) report actual provider usage to the live cost meter
  instead of relying on wall-clock estimates alone
  ([#365](https://github.com/fmadore/Live-translation/pull/365)).
- **Gemini subtitles detected language and RTL rendering:** shows the detected spoken language on
  the live rail's *Auto* chip and applies right-to-left direction automatically to Arabic, Hebrew,
  Persian and Urdu captions in both the operator window and overlay
  ([#365](https://github.com/fmadore/Live-translation/pull/365)).
- **Respect server `Retry-After` on rate limits:** WebSocket handshakes and DeepL REST requests
  honour `Retry-After` delays (seconds or HTTP-date, capped at 300 s plus jitter) before
  reconnecting ([#365](https://github.com/fmadore/Live-translation/pull/365)).

## Under the surface

- Updated the [privacy policy](https://live-translation.frederickmadore.com/privacy.html)
  (effective 14 December 2026) to reflect Mistral subtitles receiving an optional spoken-language
  hint and interrupted local model downloads keeping `.part` files locally so downloads can resume.
  No new network recipient, capability or product declaration.
- Added the [Kalamu parity checklist](https://live-translation.frederickmadore.com/kalamu-parity.html),
  a screenshot lightbox on the documentation site
  ([#355](https://github.com/fmadore/Live-translation/pull/355),
  [#356](https://github.com/fmadore/Live-translation/pull/356)), and routine dependency updates
  ([#357](https://github.com/fmadore/Live-translation/pull/357)–[#362](https://github.com/fmadore/Live-translation/pull/362)).

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_2.3.0.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v2.3.0/Live.Translation_2.3.0.msixbundle),
  with native x64 and ARM64 packages at version **2.3.0.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_2.3.0_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.
- **Linux, x64:** `Live.Translation_2.3.0_amd64.deb`,
  `Live.Translation_2.3.0_x86_64.rpm` or `Live.Translation_2.3.0_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-230-handoff)
records the package checks and the remaining Store steps.
