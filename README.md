# Live Translation & Subtitles

[![Latest release](https://img.shields.io/github/v/release/fmadore/Live-translation)](https://github.com/fmadore/Live-translation/releases/latest)
[![CI](https://github.com/fmadore/Live-translation/actions/workflows/ci.yml/badge.svg)](https://github.com/fmadore/Live-translation/actions/workflows/ci.yml)
![Platforms: Windows, macOS, Linux](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-0f766e)
[![MIT licence](https://img.shields.io/github/license/fmadore/Live-translation)](LICENSE)

Live captions over meetings, lectures, video calls and slides on Windows, macOS and Linux. Run speech
transcription locally with **Whisper** or **Cohere Transcribe**, or translate into English offline
and into dozens of other languages with your own **Google Gemini**, **OpenAI**, **DeepL** or
**Qwen** (Alibaba Cloud) API key, all in a transparent overlay.

<a href="https://apps.microsoft.com/detail/9PFB8LR3RR9X?referrer=appbadge&mode=direct"><img src="https://get.microsoft.com/images/en-us%20dark.svg" alt="Get it from Microsoft" height="48"></a>&nbsp;&nbsp;<a href="https://apps.apple.com/us/app/live-translation-subtitles/id6831243754"><img src="https://toolbox.marketingtools.apple.com/api/v2/badges/download-on-the-mac-app-store/black/en-us" alt="Download on the Mac App Store" height="48"></a>&nbsp;&nbsp;<a href="https://buymeacoffee.com/fmadore"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy me a coffee" height="48"></a>

Free, with every feature included. If the app is useful to you, you can
[support its development](#support-development).

[Website](https://live-translation.frederickmadore.com/), also in
[French](https://live-translation.frederickmadore.com/fr/) and
[German](https://live-translation.frederickmadore.com/de/) ·
[Download](#download) ·
[GitHub releases](https://github.com/fmadore/Live-translation/releases) ·
[Privacy](docs/privacy.md) · [Documentation](docs/README.md)

**Windows 11, native x64 and ARM64 · macOS 15+ on Apple silicon · Linux x64 ·
English, French and German interface · MIT licence**

## Download

| Platform | How to install | Notes |
| --- | --- | --- |
| **Windows 11** (x64, ARM64) | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) · `winget install 9PFB8LR3RR9X` · [EXE / MSI on GitHub](https://github.com/fmadore/Live-translation/releases/latest), for x64 only | Store builds are signed and update automatically; on an ARM PC, use the Store. GitHub installers are unsigned with an opt-in daily version check. |
| **macOS 15+** (Apple silicon) | [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754) · `brew install --cask fmadore/tap/live-translation` · [Disk image (`.dmg`) on GitHub](https://github.com/fmadore/Live-translation/releases/latest) | Free Mac App Store build updates automatically ([submission notes](docs/mac-app-store.md)); signed and notarised disk image also available via Homebrew or GitHub ([macOS notes](docs/macos.md)). |
| **Linux** (x64) | [`.deb`, `.rpm` or AppImage on GitHub](https://github.com/fmadore/Live-translation/releases/latest), from 1.18.2 | PulseAudio or PipeWire sound server; X11 recommended up to 2.7.0 ([installing](docs/linux.md#installing)). Includes the Whisper Vulkan and Cohere helpers and opt-in version check. |

- **Latest release:** **[2.7.0](https://github.com/fmadore/Live-translation/releases/tag/v2.7.0)** (28 December 2026): transcribe audio and video recordings offline, export to Word, put captions on a second display, see offline words as they are spoken, run Whisper Tiny/Base/Small on Snapdragon's Hexagon NPU (Windows ARM64 Store package), and test which local models keep up on your computer ([release notes](docs/release-2.7.0.md), [earlier releases](docs/release-notes.md)).
- **In the Stores:** each version follows once it has passed review
  ([which one each Store has](docs/release-notes.md#published-releases)).

## What it does

- **Offline subtitles.** Run locally on your computer with **Whisper** (99 spoken languages or
  automatic detection; Tiny 31 MiB, Base 57 MiB, Small 182 MiB or Large v3 Turbo 547 MiB, using
  your graphics processor when available via Metal on macOS or Vulkan on Windows and Linux, or the
  Hexagon NPU on Snapdragon Windows ARM64 laptops for Tiny, Base and Small) or
  **Cohere Transcribe 2** (14 languages; Nano 503 MiB or 2B 1.31 GiB on the CPU). Download a model
  once, then caption completely offline with no account or API key. Built-in speech detection skips
  silence and music before decoding. Speed and accuracy depend on your hardware, model and
  language; on x64, local models require AVX2.
- **Offline translation into English.** Whisper translates speech from any of its 99 languages into
  English locally, with no API key (Large v3 Turbo only transcribes). Pick Small for translation,
  as Tiny and Base translate poorly.
- **Recordings too.** Turn an audio or video file into a transcript
  with times, with Whisper or Cohere on your computer: MP3, M4A, MP4, WAV, FLAC, Opus, WebM and more
  ([guide](docs/recordings.md)).
- **Cloud translation and subtitles.** Translate into 78 languages with Gemini, 60 with Qwen
  LiveTranslate, 48 with DeepL or 13 with OpenAI using your own API key and internet connection
  (provider usage charges apply). Qwen LiveTranslate, through Alibaba Cloud Model Studio's
  Singapore region, adds many Asian languages, including Chinese, Cantonese, Japanese, Korean,
  Thai, Vietnamese, Indonesian, Hindi, Bengali and Urdu, at about $0.30 to $0.51 an hour
  ([setup guide](docs/qwen-livetranslate.md)). DeepL requires a paid DeepL API plan and is marked
  experimental because it has not yet run in a live session. Gemini, Mistral and OpenAI also
  provide same-language subtitles, with OpenAI reusing its translation key. A custom list of names
  and terms helps Gemini, Mistral, OpenAI subtitles, Qwen and Whisper spell speaker names,
  institutions and jargon accurately, and DeepL follows a glossary from your DeepL account. If a
  cloud engine stops mid-session, you can switch to an offline local model (Whisper or Cohere) in
  one click without ending the session.
- **Flexible audio capture.** Capture a microphone, system audio, a single application (its process
  tree on Windows, or the app and its helpers on macOS and, from the version after 2.7.0, on Linux),
  or microphone and system audio together.
  When capturing both, an echo filter suppresses the remote call picked up by the room microphone
  so the call is captioned once. Check input levels before going live.
- **Captions where people look.** Place a transparent, always-on-top, click-through overlay over
  slides, calls or any other window; it remembers its position for each display setup. From
  2.7.0, a second display can have captions too, in the same language or another. Adjust
  typeface, colour, contrast, size and reading pace, and switch between Fit window, Compact and
  Stable reading, with right-to-left script support. For game voice chat in another language, run
  the game in windowed or borderless mode so the separate overlay window sits cleanly on top.
- **Bilingual audiences.** Display two translation languages side by side, or show the original
  speech beneath translations in Fit window or Compact when the engine supplies it. Adding a second
  translation language opens an extra cloud session per audio source and increases provider usage.
- **Meeting controls.** Pause and resume without splitting the transcript, save named meeting
  profiles, search or pin caption languages, and edit the overlay's filler-word filter while
  keeping the raw transcript intact.
- **Quick dictation to clipboard.** Press **Dictate** (or `Ctrl+Shift+D` / `⇧⌘D`) to speak into
  your microphone using your chosen local or cloud engine — including live translation into another
  language — and copy clean plain text straight to the clipboard on **Stop & copy**, without
  showing anything on the overlay, sharing with Zoom or touching your meeting transcript.
- **A transcript you can keep.** Follow the full transcript in its own tab during a session, copy
  the last 5, 10 or 30 minutes as plain text, and export to Word, Markdown, text, SRT or WebVTT,
  with or without times. Word sets two languages side by side. Optional local history adds session
  titles, search and reopening; optional crash recovery protects unsaved captions. Both are off by
  default.
- **Captions in Zoom.** Send one caption language directly to a Zoom meeting's
  built-in caption bar using the API token copied by the host, so attendees turn captions on
  in Zoom. Only caption text leaves the app, and only once you start sharing
  ([guide](docs/zoom-captions.md)). Zoom is a trademark of Zoom Communications, Inc.; this
  project is not affiliated with Zoom.

## Start captioning

1. [Download and install](#download) the app for your system (Windows, macOS or Linux); the
   [installing guide](docs/installing.md) goes through each. Copies
   installed from GitHub can check for new releases once a day if you opt in (see
   [new versions](#new-versions)).
2. For offline captions, choose **Subtitles → On this computer**, pick a Whisper or Cohere
   Transcribe model, your audio source and spoken language, then click **Download**. Base
   balances speed and accuracy on Whisper; try Tiny on slower hardware, or Cohere Nano for fast CPU
   transcription in its 14 languages. For translation, choose **Live translation**, then pick
   Gemini, OpenAI, DeepL or Qwen LiveTranslate with your API key and target language, or **On this
   computer** for offline translation into English.
3. Test the audio source, start the session, and use **Move overlay** to position the captions.
   Lock the overlay when you are ready to make it click-through again.
4. Click **Pause** during breaks. Cloud connections close after their final turn, and local engines
   stop accepting new audio while finishing any backlog. **Hide overlay** only hides captions from view.
5. Click **Stop captions**, let the local engine finish any pending audio, then choose **Save as…**. Turn on
   automatic saving under **Settings → Transcript history** if you want sessions kept locally.

A fresh installation opens on **Whisper** (Base, automatic language detection); existing setups are
kept on upgrade. A scripted English/French demo lets you test the overlay with zero configuration.
When something does not work, look in [troubleshooting](docs/troubleshooting.md) first.

## Privacy and local processing

With Whisper or Cohere Transcribe, audio never leaves your computer, and neither does a recording. Pending speech sits in a temporary file that is
deleted automatically when closed, never as a saved recording. Models download from Hugging Face
(plus Qualcomm AI Hub for precompiled Hexagon NPU models on Snapdragon ARM64 laptops)
only when you ask for them and are verified by SHA-256 before use. Cloud engines stream audio
directly to the provider you choose, and API keys stay in Windows Credential Manager, the macOS
Keychain or, on Linux, the desktop's keyring (Secret Service). The developer receives no audio, keys, transcripts or telemetry.
See the [privacy policy](docs/privacy.md) for full details on temporary storage, history and
recovery.

## New versions

Microsoft Store and Mac App Store copies update automatically; on macOS, copies installed with
[Homebrew](https://brew.sh) follow releases via `brew upgrade --cask live-translation`. Copies installed from GitHub (the
Windows installer or MSI, the Mac disk image, or the Linux `.deb`, `.rpm` or AppImage) do not self-update, but can notify you when a new
release is out. From the second launch, the start screen asks once: *Check for new versions? This
asks GitHub once a day.* If you click **Turn on**, the app checks GitHub's latest release at most
once a day, a few seconds after launch and never during a session. When an update is available, it
shows *Version X.Y.Z is available* with **Release notes** (opening GitHub in your browser) and
**Not now** (dismissed until the next version). You download and install updates yourself. The
check stays off until you enable it and can be toggled under **Settings → App → Updates**. The
request sends only the app's name and version; see the
[privacy policy](docs/privacy.md#new-version-check-copies-installed-from-github). Store copies
never check.

## Support development

Live Translation & Subtitles is free, and every captioning, translation and export feature stays
free. If the app helps you, you can support its development on
[Buy Me a Coffee](https://buymeacoffee.com/fmadore) (linked from Settings → App and the idle start
screen on Windows, Linux and the macOS disk image) or through the optional in-app tip jar in the
Mac App Store build (from 2.5.0). Contributions are entirely optional and unlock no extra features; cloud
providers bill their own usage separately.

## Build and contribute

On Windows, install Node 22.13+, 24 or 26, rustup (`rust-toolchain.toml` pins the Rust version, which
rustup installs on first use), Visual Studio C++ Build Tools and the Windows SDK. Building Whisper
also requires LLVM/Clang with libclang, CMake and Ninja; follow the
[native compiler setup](docs/local-engines.md#building) before building the desktop app. On macOS
(Apple silicon), install Xcode Command Line Tools, rustup, Node and CMake (required by Whisper's
native build; already present on CI runners); see [macOS](docs/macos.md). On Linux (whose
`.deb`, `.rpm` and AppImage come with each release from 1.18.2), install the WebKitGTK and AppIndicator packages listed in [Linux](docs/linux.md#building).

```powershell
npm ci
npm run tauri dev
```

`npm run dev` previews the interface in a browser without audio capture or native engines, and
`npm run site:dev` the [public site](site/README.md).
Before committing, run:

```powershell
npm run verify
npm run verify:rust
```

`npm run verify` runs `format:check`, `check`, `lint`, `knip`, `check:languages`, `test`, `build`
and `test:style` in sequence, stopping on the first failure. `npm run verify:rust` runs
`cargo fmt --all --check`, `cargo clippy --locked --all-targets --all-features -- -D warnings` and
`cargo test --locked --all-features` on `src-tauri/Cargo.toml`, then `verify:cohere` and
`verify:npu`, the same two for the Cohere and Hexagon NPU helpers, matching CI.
`npm run verify:vulkan` lints and tests the Whisper Vulkan helper; it requires the Vulkan SDK and,
on Windows, a short `CARGO_TARGET_DIR` such as `C:\wv` (see
[the local engines](docs/local-engines.md#building)).

Build installers with `npm run tauri build`, or Store packages with `npm run bundle:msix:arm64` /
`npm run bundle:msix:x64` in the matching compiler environment. On its own, `npm run tauri build`
leaves out the Cohere Transcribe helper, without a warning: build the helper first and pass its
configuration, as [macOS](docs/macos.md#building-from-source) and
[the local engines](docs/local-engines.md#building) show. See
[MSIX packaging](docs/packaging-msix.md), [architecture](docs/architecture.md),
[security](SECURITY.md) and the [roadmap](ROADMAP.md). `npm run test:style` checks the operator
window's styles and overflow in Edge, while `npm run test:e2e` builds a debug copy of the app and
drives it end to end (requiring the Rust toolchain); both test the output of the latest
`npm run build`. CI checks the frontend, Rust on Linux, Windows x64/ARM64 and macOS, both
Playwright suites, dependencies and workflows, and reports coverage (`npm run test:coverage`
locally); each change merged to `main` also builds Mac and Linux test packages, and *Run workflow*
builds them from any branch. Tagged releases produce Windows installers, a combined Store bundle, a
notarised Mac disk image (also published to the Homebrew tap) and Linux `.deb`, `.rpm` and AppImage
packages; Partner Center and App Store submissions are triggered manually.

Originally created for the workshop *Digital Humanities and Artificial Intelligence in African
Studies*, STIAS, Stellenbosch, 21–24 September 2026. Thanks to
[@valentinrabot](https://github.com/valentinrabot) for proposing local transcription in
[issue #98](https://github.com/fmadore/Live-translation/issues/98) and for his meeting feedback.
[Citation metadata](CITATION.cff) · [MIT licence](LICENSE) · the
[licences](src-tauri/resources/licenses) of the engines, models and decoders the app contains
(including Qualcomm's AI Stack License for the proprietary Qualcomm QNN HTP runtime binaries
bundled solely in the Windows ARM64 Microsoft Store package; see
[`onnxruntime-qnn.txt`](src-tauri/resources/licenses/onnxruntime-qnn.txt)).
Qualcomm, Snapdragon and Hexagon are trademarks or registered trademarks of Qualcomm Incorporated;
this project is not affiliated with Qualcomm.
