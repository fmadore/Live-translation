# Live Translation & Subtitles 2.2.0

A calmer, more intuitive operator interface with one-click saved overlay positions, sharper Gemini
captions on both engines (custom **Names and terms** and clean sentence finalisation on Gemini 4
Live Translate, plus local Silero pause detection on Gemini Transcribe Live 1), and a fresh
10-screenshot Store and guide visual set.

## Operator interface and saved overlay positions

- **Clearer setup flow:** the setup rail now walks top to bottom through `01 What to show →
  02 Where the audio comes from → 03 Engine → 04 The room reads`, keeping **Second caption
  language**, **Names and terms** and live-rail **Caption style** neatly collapsed until needed
  ([#353](https://github.com/fmadore/Live-translation/pull/353)).
- **Saved overlay positions:** store up to six named placements (*Projector bottom*, *Laptop top*,
  …) from the live rail or **Settings › Captions**, and jump between displays in one click without
  entering move mode or reloading a meeting profile.
- **One-click meeting profiles:** choosing a saved profile loads it immediately, and **Manage
  profiles** adds **Update with current setup** in place.
- **Sharper feedback:** the pre-flight heading reflects readiness (*Before you start* vs *Ready
  when you are*) with a dedicated blocker row for unsupported caption languages; passing an audio
  test stays valid when switching between live engines; recovery, offline-fallback and guard
  banners sit prominently at the top of the stage; the Zoom caption link gains a **Show link**
  toggle; and wording switches to plain everyday terms (*System audio*, *MB*).

## Google Gemini improvements

- **Names and terms for Gemini 4 Live Translate:** Gemini translation now receives the first 100
  entries of your **Names and terms** list at session start via `setup.systemInstruction` so
  speaker names, institutions and acronyms stay consistent across translations
  ([#348](https://github.com/fmadore/Live-translation/issues/348),
  [#352](https://github.com/fmadore/Live-translation/pull/352)).
- **Clean sentence turns on Gemini 4 Live Translate:** continuous speech now finalises cleanly on
  sentence-ending punctuation (with a 2.5 s idle fallback) instead of accumulating in one long
  unfinalised turn ([#353](https://github.com/fmadore/Live-translation/pull/353)).
- **Local Silero pause detection for Gemini subtitles:** `gemini-transcribe-live-1` now pairs with
  the bundled local Silero voice-activity model to send `audioStreamEnd: true` at real speech
  pauses (400 ms after ≥ 1.5 s of speech, tightening to 200 ms after 7 s, plus an idle flush on
  quiet Windows WASAPI loopback), yielding cleaner sentence-shaped captions without losing words
  ([#281](https://github.com/fmadore/Live-translation/issues/281),
  [#352](https://github.com/fmadore/Live-translation/pull/352)).

## Under the surface

- Includes all cloud-session, offline-engine, echo-filter and CSV-import reliability fixes from
  [2.1.1](https://github.com/fmadore/Live-translation/releases/tag/v2.1.1).
- Updated the [privacy policy](https://live-translation.frederickmadore.com/privacy.html)
  (effective 11 December 2026) to cover Gemini translation receiving the first 100 Names and terms
  entries, local pause detection for Gemini subtitles and locally stored saved overlay positions.
  No new network recipient, capability or product declaration.
- Refreshed all 10 Microsoft Store screenshots in English, French and German (`1920×1080`), all
  user-guide screenshots and the public website's interactive tour
  ([#354](https://github.com/fmadore/Live-translation/pull/354)).

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_2.2.0.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v2.2.0/Live.Translation_2.2.0.msixbundle),
  with native x64 and ARM64 packages at version **2.2.0.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_2.2.0_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.
- **Linux, x64:** `Live.Translation_2.2.0_amd64.deb`,
  `Live.Translation_2.2.0_x86_64.rpm` or `Live.Translation_2.2.0_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-220-handoff)
records the package checks and the remaining Store steps.
