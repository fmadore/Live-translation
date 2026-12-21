# Mac App Store submission

How Live Translation & Subtitles reaches the Mac App Store: what to set up once at Apple and on
GitHub, what to answer in App Store Connect, the listing and review notes, and the steps for each
version. The port itself is described in [macos.md](macos.md); the Microsoft Store's steps are in
[microsoft-store.md](microsoft-store.md). Kalamu went through the same steps first
(`docs/mac-app-store.md` in that repository), with the same team.

## Status (21 December 2026)

**1.16.0 (build 9) passed App Review and is live on the
[Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754)** as of
21 December 2026 (submitted 23 November 2026, replacing 1.13.1 which had waited unanswered since
11 November and was withdrawn). **2.4.0 is prepared as the first Mac App Store update**, bringing
every release from 1.17.0 through 2.4.0 to Mac App Store users: Cohere Transcribe 2 (Nano and 2B
via the sandboxed `transcribe-helper`), Qwen LiveTranslate (Alibaba Cloud, 60 languages), quick
dictation to clipboard (`⇧⌘D`), up to 1,000 Names and terms with file import/export, the redesigned
operator interface with one-click saved overlay positions and profile updates, Gemini 4 Live
Translate and Gemini Transcribe Live 1 with local Silero pause detection, resumable model downloads
with free-space checks, session keep-awake, operator window text size (`Settings → App → Text
size`), `Settings…` (`⌘,`) in the application menu, the macOS full-screen overlay fix (`tao`
0.37.3), device-loss recovery banners, Zoom echo suppression and reliability fixes.

The listing's primary language is English (U.K.). The promotional text, What's New, description and
review notes below are updated for **2.4.0**. The store build never checks for new versions; only
the disk image can. The current English screenshots (six images at 1280 × 800 from the sandboxed
build) are in [store-screenshots/mac/en](store-screenshots/README.md#mac-app-store-english) and can
be refreshed in a later Mac session once the 2.4.0 build runs on real hardware. The 5 November 2026
upload is a 1.12-era build: do not submit it. The decision of 4 November 2026 stands: the Mac App
Store version is **free**, like the Windows one, with no in-app purchase, so no paid-apps
agreement, StoreKit code or in-app product is needed.

What is ready in the repository:

- the sandboxed build: its entitlements (`src-tauri/macos/AppStore.plist` for the app,
  `src-tauri/macos/Helper.plist` with `com.apple.security.inherit` for `transcribe-helper`), the
  store's configuration (`src-tauri/tauri.appstore.conf.json` + `src-tauri/tauri.cohere.conf.json`)
  and the container migration that moves the disk image's data folder into the sandbox
  (`src-tauri/macos/container-migration.plist`);
- a sandboxed variant built and started on every push by the *macOS test build* workflow, to
  try on a Mac before the store build exists;
- the *Mac App Store* workflow's `sandbox` job, which builds the app and `transcribe-helper` with
  the store's configuration, starts it in the sandbox and checks its container and the moved data
  folder, on pull requests that touch the store build and before every upload;
- the question before audio first goes to each cloud provider (Guideline 5.1.2(i)), on every
  system ([decision](decisions/2026-11-05-mac-app-store.md));
- Store-safe quick dictation to clipboard (`write_clipboard` via AppKit `NSPasteboard`, App Sandbox
  safe, no Accessibility or Input Monitoring permission);
- the *Mac App Store* workflow, which signs the helper, the app and its installer package and
  uploads them to App Store Connect;
- no support link in the store build (App Review Guideline 3.1.1; see `src-tauri/src/support.rs`);
- the privacy policy's macOS section and the provider question (updated through 14 December 2026
  for DeepL, OpenAI subtitles, Qwen LiveTranslate, Cohere Transcribe 2, 1,000-entry Names and
  terms, Mistral spoken-language hints and resumable `.part` downloads).

Every secret below and the `APPLE_APP_ID` variable (`6831243754`) were set on 5 November 2026.
After `v2.4.0` is tagged, what only the maintainer can do: trigger the *Mac App Store* workflow on
`v2.4.0` with *upload* ticked, optionally verify `transcribe-helper`, file import and quick
dictation on a real Mac via TestFlight, paste the 2.4.0 text below into App Store Connect and
submit for review. The one question that was open,
[system audio in the sandbox](#the-open-question-system-audio-in-the-sandbox), is answered.

## The open question: system audio in the sandbox

**Answered on 11 November 2026: taps work in the App Sandbox.** The sandbox spike (the store's
entitlements, ad hoc signed) captured system audio on an M2 Mac mini on macOS 26 once *System
Audio Recording* was allowed, downloaded a model into its container, reached Gemini and wrote
exports in place ([macOS notes](macos.md#first-run-1011-november-2026)). One-application capture
was tried with the direct build only. What follows is the question as it stood.

System audio and one-application capture use Core Audio process taps
(`src-tauri/src/audio/tap.rs`). Apple documents no entitlement for them and says nothing about
the App Sandbox; developers report both that taps work sandboxed with the microphone
entitlement and that they deliver silence there. One-application capture also reads other
processes' start times (`proc_pidinfo`), which the sandbox may refuse. No runner can grant
*System Audio Recording*, so only a Mac can tell. If taps fail in the store build:

- ship it with microphone capture only, saying so in the listing, and keep system audio in the
  disk image; or
- capture system audio through ScreenCaptureKit, which sandboxed apps use, at the cost of the
  broader *Screen Recording* permission.

## Once: at Apple

In [Certificates, Identifiers & Profiles](https://developer.apple.com/account/resources), with
the team `3HMSG8WB7K`:

1. **Identifier**: an explicit App ID for macOS, bundle ID `io.github.fmadore.live-translation`.
   No capability to tick: the sandbox, the microphone and file access are entitlements.
2. **Certificates**: the *Apple Distribution* and *Mac Installer Distribution* certificates made
   for Kalamu belong to the team and sign any of its apps, so their `.p12` files and passwords
   (in the password manager) are reused. Only if they are lost, make new ones as Kalamu's
   `docs/mac-app-store.md` describes (OpenSSL on Windows, `.p12` with SHA-1/3DES).
3. **Profile**: a *Mac App Store Connect* distribution profile for this App ID and the Apple
   Distribution certificate. Download it; it expires with the certificate.

In [App Store Connect](https://appstoreconnect.apple.com):

4. **API key**: the team key made for Kalamu (*App Manager* role) works for every app of the
   team; reuse its `.p8`, key ID and issuer ID.
5. **Apps → New App**: platform macOS, name `Live Translation & Subtitles`, primary language
   English (U.S.), bundle ID `io.github.fmadore.live-translation`, SKU `live-translation`, full
   access. Then **App Information → General → Apple ID**: the number the upload needs.

Free apps need no paid-apps agreement, tax or banking forms.

## Once: on GitHub

**Repository secrets** of this repository (Settings → Secrets and variables → Actions), the same
names and, apart from the profile, the same values as Kalamu's:

| Secret | Value |
| --- | --- |
| `APPLE_DISTRIBUTION_CERTIFICATE` | `distribution.p12`, base64 (`base64 -w0 distribution.p12`) |
| `APPLE_DISTRIBUTION_CERTIFICATE_PASSWORD` | its password |
| `APPLE_DISTRIBUTION_IDENTITY` | `Apple Distribution: Frédérick Madore (3HMSG8WB7K)` |
| `APPLE_INSTALLER_CERTIFICATE` | `installer.p12`, base64 |
| `APPLE_INSTALLER_CERTIFICATE_PASSWORD` | its password |
| `APPLE_INSTALLER_IDENTITY` | `3rd Party Mac Developer Installer: Frédérick Madore (3HMSG8WB7K)` |
| `APPLE_PROVISIONING_PROFILE` | **this app's** `.provisionprofile` from step 3, base64 |
| `APPLE_API_KEY_ID` | the API key's ID |
| `APPLE_API_ISSUER` | the issuer ID |
| `APPLE_API_KEY` | the `.p8` file's text |

**Repository variable** (same page, *Variables*): `APPLE_APP_ID`, the app's Apple ID from step 5.
The upload job stops at its first step, naming what is missing.

The disk image in each GitHub release needs the six Developer ID secrets listed in
[macos.md](macos.md#developer-id-secrets).

## Once: in App Store Connect

**Pricing and Availability**: free, all countries and regions.

**App Privacy → Data Types**: *No, we do not collect data from this app.* Apple counts data as
collected when it leaves the device in a way that lets the developer or its partners access it
beyond serving the request. The developer receives nothing: with Whisper or the built-in demo
nothing leaves the Mac; with a cloud engine, audio goes from the Mac to the provider the user
chose, under the user's own account and API key and that provider's terms; caption text goes to
Zoom only when the user starts sharing with a meeting. If App Review asks for the providers to be
declared anyway, the cautious answer is *Audio Data* (and *Other User Content* for Zoom
captions), not linked to the user, not used for tracking, purpose *App Functionality*.
**Privacy Policy URL**: `https://live-translation.frederickmadore.com/privacy.html` (from 30 November
2026; the policy's page on GitHub before).

**Age Rating**: answer *None* or *No* to every question: no violence, sexual content, profanity,
drugs, gambling, horror or medical content of the app's own; no unrestricted web access (the
app's only pages are its own; links open in the browser); no user-generated content shared with
others, no messaging or chat; no advertising; no location; no dating. The app captions and
translates speech the user chooses to capture and has no conversational assistant; say so where a
question touches generated content. The expected rating is 4+.

**Export compliance**: answered by the build. `src-tauri/Info.plist` declares
`ITSAppUsesNonExemptEncryption` false (HTTPS and the system's own encryption only).

**Content rights**: *No*: the app contains, shows or accesses no third-party content of its own.

## The listing (English, U.K., for 2.4.0)

Every paragraph is one unwrapped line for pasting. Screenshots must show the Mac app
(Guideline 2.3.3), at one of App Store Connect's Mac sizes (1280 × 800, 1440 × 900, 2560 × 1600
or 2880 × 1800), with no alpha channel. The current set, six images at 1280 × 800 from the
sandboxed build, is in [store-screenshots/mac/en](store-screenshots/README.md#mac-app-store-english).

**Name** (30 characters at most): `Live Translation & Subtitles`

**Subtitle** (30): `Live captions over your slides`

**Category**: Productivity; secondary: Education.

**Keywords** (100 characters, commas, no spaces):

```text
captions,subtitles,translate,transcribe,whisper,offline,overlay,meeting,lecture,zoom,accessibility
```

**Promotional text** (170 characters at most; 168 used):

```text
Live captions over slides, calls and videos. Transcribe offline with Whisper or Cohere on Apple silicon, or use your own Gemini, OpenAI, DeepL or Qwen key to translate.
```

**What's New in This Version — 2.4.0** (4,000 characters at most; covers every release since 1.16.0):

```text
A major update bringing eight releases of improvements since 1.16.0:

Offline engines:
- Cohere Transcribe 2 joins Whisper under On this computer: download Cohere Nano (503 MiB) or Cohere 2B (1,340 MiB) once for faster, more accurate offline captions in 14 languages (English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic).
- Interrupted local model downloads now resume where they left off after checking for spare disk space, back-to-back local sessions restart instantly from a 3-minute model cache, and your Mac stays awake while captions run.

Quick dictation and smoother meetings:
- New Dictate button (⇧⌘D) beside Rehearse: speak into your microphone using any local or cloud engine — including live translation — and copy clean plain text straight to the clipboard on Stop & copy, without showing anything on the overlay, in Zoom or in your meeting history.
- Redesigned setup and live rail with collapsible optional panels, one-click meeting profile loading and in-place updates, and up to six named saved overlay positions for switching between displays without entering move mode.
- Names and terms now holds up to 1,000 entries with multi-line paste, .txt/.csv import, export and instant search.
- New Text size setting (90%–150%) for the operator window under Settings > App, Settings… (⌘,) in the Mac application menu, and a Loudspeakers? pre-flight reminder for Both sources.

Cloud engines and reliability:
- Qwen LiveTranslate (Alibaba Cloud Model Studio, Singapore) adds 60 translation languages with your own API key.
- Google Gemini moves to stable Gemini 4 Live Translate (with Names and terms support and sentence-by-sentence finalisation) and Gemini Transcribe Live 1 (paired with local speech detection for cleaner pause cuts, live detected-language badge and automatic right-to-left layout).
- Mistral subtitles accept an optional spoken-language hint across 98 languages; Gemini, Mistral and OpenAI report actual billed usage to the live cost meter; and rate-limited sessions respect server Retry-After delays.
- Reliability fixes: the overlay stays over full-screen apps again, opens along the bottom of the primary display until placed and fits small screens; recovery banners appear when a captured app closes or an audio device disconnects; room-microphone echo stays out of Zoom captions; and Pashto and Yiddish display right to left.
```

**Description** (4,000 characters at most):

```text
Follow any meeting, lecture, video call or slide deck with live captions floating right where people look. Live Translation & Subtitles transcribes speech locally on your Mac with Whisper or Cohere Transcribe 2: download a model once and run captions completely offline, with no account or subscription. Whisper also translates into English offline. When your audience reads another language, plug in your own Google Gemini, OpenAI, DeepL or Qwen (Alibaba Cloud) API key for live cloud translation (provider charges may apply; DeepL requires a paid API plan).

Captions float in a transparent, click-through overlay over slides, calls or full-screen presentations across every Space. Save up to six named overlay positions to switch displays in one click. Capture a room microphone, your Mac's system audio, a single application, or microphone and system audio together. In Zoom, send one caption language straight into Zoom's built-in caption bar using the host's API token, so attendees simply turn captions on with nothing to install.

For offline subtitles, pick a multilingual Whisper model (Tiny 31 MiB, Base 57 MiB, Small 182 MiB or Large v3 Turbo 547 MiB) and one of 99 spoken languages or automatic detection; recognition runs locally on your Mac's GPU via Metal with no account or internet connection. In 14 languages (English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic), Cohere Transcribe Nano (503 MiB) or 2B (1,340 MiB) runs fast on the CPU with higher accuracy (transcription only). Resumable downloads, a 3-minute model cache and built-in speech detection keep offline sessions responsive and quiet over silence. Whisper translates any of its 99 languages into English (choose Small; Large v3 Turbo only transcribes). For other languages, translate live into 78 languages with Gemini, 60 with Qwen LiveTranslate, 42 with DeepL (experimental) or 13 with OpenAI, showing up to two languages at once. Gemini, Mistral and OpenAI also offer cloud subtitles with your own key. Add up to 1,000 custom names and terms — typed, pasted or imported from text or CSV — for accurate spelling. If a cloud engine stops mid-session, one click switches to offline Whisper or Cohere in the same session.

Shape captions to fit the room: adjust typeface, size, colours, backing, hold duration and pace across Fit window, Compact or Stable reading, with right-to-left support. Save meeting profiles, pause during breaks with a notice such as "Back soon", adjust the operator window's text size in Settings, and use optional system-wide shortcuts while slides stay in front. An optional spending guard pauses quiet cloud sessions and alerts you past your chosen limit.

Search the live transcript, drop markers, copy to the clipboard, export as plain text, Markdown, SRT or WebVTT, and enable optional local history. Need a quick note outside a meeting? Press Dictate (⇧⌘D) to speak into your microphone using any local or cloud engine and copy clean plain text straight to the clipboard without touching the overlay or transcript.

With Whisper or Cohere, audio never leaves your Mac. Cloud engines stream straight to your chosen provider, with a first-use permission prompt for each provider. API keys live in the macOS Keychain. The developer receives no audio, keys, transcripts or telemetry, and the app is free with nothing to buy.

Interface in English, French or German regardless of caption language, plus a setup-free English/French scripted demo.

Requires Apple silicon and macOS 15 or later. macOS asks for Microphone and System Audio Recording on first use; no screen content is ever recorded. Single-app capture includes helper processes and notifications. Zoom sharing requires host-enabled manual captions and third-party API tokens.

Zoom is a trademark of Zoom Communications, Inc. Live Translation & Subtitles is not affiliated with or endorsed by Zoom.
```

**Support URL**: `https://github.com/fmadore/Live-translation/issues`. **Marketing URL**:
`https://live-translation.frederickmadore.com/` (from 30 November 2026;
`https://fmadore.github.io/Live-translation/` from 1.16.0, the GitHub repository before). Both
URLs are changed in App Store Connect by hand; the old addresses redirect to the new domain.

## Review notes

Paste into *App Review Information → Notes*. A test key with a low spending cap may go in the
review fields, never in the listing.

```text
Live Translation & Subtitles 2.4.0 puts live captions of speech over other apps. It is free, with no in-app purchase and no account.

What changed since 1.16.0:
- Added Cohere Transcribe 2 (Nano and 2B) beside Whisper under On this computer. It runs via a bundled helper (Contents/MacOS/transcribe-helper) signed with com.apple.security.app-sandbox and com.apple.security.inherit; the app starts it on demand and exchanges audio/text over stdin/stdout only (no network access in the helper). Cohere model weights download from Hugging Face over HTTPS only when the user clicks Download model and are checked against SHA-256 before use; no code is downloaded.
- Added Quick dictation to clipboard (Dictate button beside Rehearse, or Shift-Command-D): captures the microphone using any local or cloud engine, keeps dictated text private in the operator window (never shown on the overlay or sent to Zoom), and writes plain text to the clipboard on Stop & copy via AppKit NSPasteboard. The app never reads the clipboard, never simulates typing and needs no Accessibility or Input Monitoring permission.
- Added Qwen LiveTranslate (Alibaba Cloud Model Studio, Singapore) under optional bring-your-own-key cloud translation, upgraded Gemini translation to gemini-4-live-translate and Gemini subtitles to gemini-transcribe-live-1 with local Silero pause detection, expanded Names and terms to 1,000 entries with standard open/save panel .txt/.csv import and export, redesigned the operator UI with saved overlay positions and Settings > App > Text size, added resumable model downloads and session keep-awake, and fixed macOS full-screen overlay and device-loss recovery.

Real speech recognition without any account or API key:
1. Open the app. In Subtitles, the engine On this computer (Whisper Base) is selected. Download the Tiny (about 31 MiB) or Base (about 57 MiB) model with the Download button — or choose Cohere Nano (about 503 MiB) to test the bundled transcribe-helper. Models are data weights for the speech recognizers already in the app, downloaded from Hugging Face over HTTPS and checked against their SHA-256 before use. No code is downloaded. Whisper runs on the Mac's graphics processor through Metal (the Use the graphics processor switch under the model moves it to the processor), Cohere runs on the CPU via transcribe-helper, and a speech-detection model bundled in the app skips silence before recognition.
2. Choose System audio as the source and start. macOS asks for System Audio Recording (the app records sound only, never the screen): allow it. Play any speech on the Mac, for example a video in Safari, or the bundled sample at /Applications/Live Translation.app/Contents/Resources/fixtures/rehearsal-en.wav. Captions appear in the operator window and in the transparent overlay.
3. Or choose a microphone as the source (or click Dictate beside Rehearse to test quick dictation to the clipboard): macOS asks for microphone access.
4. Stop, then export the transcript as text, Markdown, SRT or WebVTT with the Save panel.

Setup-free check without audio: choose the engine Built-in demo and click Start demo subtitles. It plays a prepared English or French script through the overlay, timer, level meter and export, without capturing or recognizing any audio, and says so on screen.

Optional cloud engines (Google Gemini, OpenAI, DeepL and Qwen LiveTranslate for translation; Gemini, Mistral and OpenAI for subtitles) use the user's own API key, entered in the app and kept in the macOS Keychain; audio then goes directly from the Mac to that provider, which may charge the user. DeepL, marked experimental in the app, needs a paid DeepL API plan; a free DeepL key (ending in :fx) is refused with an explanation and nothing is sent. Qwen uses an Alibaba Cloud Model Studio API key from the Singapore region. Before the first session or rehearsal with each provider, the app asks for permission, naming the provider and what is sent, with the privacy policy's address (https://live-translation.frederickmadore.com/privacy.html); nothing is sent on Cancel. If a cloud engine ends a source during a session (a key, quota or network error), a banner offers to continue that source with offline Whisper or Cohere; it never switches on its own and sends nothing new. The app sells no access and the developer receives nothing.

Optional system-wide keys (Settings > App, off by default): Control-Option-Shift-P pauses captions and Control-Option-Shift-O shows or hides the overlay. They are registered with Carbon's RegisterEventHotKey only while a session runs, need no Accessibility or Input Monitoring permission, and the app is told of these two combinations only, nothing else typed.

The overlay uses public AppKit only: a borderless transparent non-activating panel at a high window level that joins every Space and full-screen apps and ignores mouse events while captions run. This store build never checks for updates and shows no support or donation link.
```

## Each version

1. **Release it as usual** (the release workflow builds the Windows packages, the notarised disk
   image, the Homebrew cask update and the Linux packages). The store build reads the version from
   `src-tauri/tauri.conf.json`.
2. **Upload**: Actions → *Mac App Store* → *Run workflow*, on the tag (e.g. `v2.4.0`), with
   *upload* ticked. It builds the sandboxed app and `transcribe-helper` and checks that the app
   starts in its container, then signs the helper, app and package, validates and uploads. The
   build number is the workflow's run number, which always rises, as App Store Connect requires.
3. **Wait for processing**: the build appears under TestFlight within about an hour, or App Store
   Connect emails the reason it was refused.
4. **TestFlight on a real Mac** (recommended whenever sandboxed helpers or file/clipboard flows
   change), with the sandbox part of the checklist in
   [macos.md](macos.md#part-b-the-sandboxed-app), plus: Cohere `transcribe-helper`, `.txt`/`.csv`
   Names and terms import, quick dictation (`⇧⌘D`), the data folder moved from the disk image's
   version, and no support link.
5. **The version page**: in App Store Connect, create the new macOS version (e.g. **2.4.0**),
   choose the uploaded build, paste the updated promotional text, What's New, description and
   review notes above, and confirm the screenshots and URLs.
6. **Submit for review**, release once approved, and update the status in the README, roadmap and
   this file.

## What App Review may question

- **Downloaded models (2.4.5(iv), 2.5.2).** Whisper and Cohere models are downloaded from Settings:
  weights for the recognizers in the reviewed build, not code. The review notes say so. If refused,
  the fallback is to bundle the Tiny model in the store build. The speech-detection model (Silero
  VAD, 864 KiB) is already bundled, in `Contents/Resources/models/`.
- **Bundled helper (`transcribe-helper`, 2.4.5).** `Contents/MacOS/transcribe-helper` is signed
  with `src-tauri/macos/Helper.plist` (`com.apple.security.app-sandbox` and
  `com.apple.security.inherit`) so it inherits the app's sandbox, runs only while a Cohere session
  is active, exchanges audio/text over stdin/stdout and opens no network connection.
- **Quick dictation clipboard write (`write_clipboard`, 2.4.5).** Uses AppKit `NSPasteboard` to
  write plain UTF-8 text when the user clicks Stop & copy; never reads the clipboard, never
  simulates keystrokes and needs no Accessibility or Input Monitoring permission.
- **Bring-your-own keys and third-party AI (5.1.2(i)).** Before the first session or rehearsal
  with each provider, the app asks, names the provider and what is sent, and gives the privacy
  policy's address, as Kalamu does; the review notes point to it.
- **The overlay (2.4.5, 4).** Public AppKit only; it never takes focus while captions run.
- **System-wide shortcuts (2.4.5, 5.1.1).** The opt-in Pause and Show/hide overlay keys (⌃⌥⇧P,
  ⌃⌥⇧O; off by default, held only while a session runs) use Carbon's `RegisterEventHotKey`
  through `tauri-plugin-global-shortcut` 2.4 and `global-hotkey` 0.8, read in their source
  (`global-hotkey`'s `platform_impl/macos`): an application event handler and a registered hot
  key, which needs no entitlement, no Accessibility and no Input Monitoring permission, and is
  available in the App Sandbox. The crate's `CGEventTap`, which would need Input Monitoring, is
  used only for media keys, which the app never registers.
- **Screenshots (2.3.3)** must show the Mac app.
- **Privacy manifest** (`PrivacyInfo.xcprivacy`): not required for 1.16.0; the upload's validation
  names it if App Store Connect later adds one for a dependency.
