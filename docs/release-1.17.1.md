# Live Translation & Subtitles 1.17.1

Gemini translation moves to Google's new Gemini 4 Live Translate, a stored API key is no longer
removed by a single click, and the app's links open the new documentation site.

## Gemini 4 Live Translate

- Translation with Gemini now uses **`gemini-4-live-translate`**, which Google released on
  2 December 2026 as the stable successor to `gemini-3.5-live-translate-preview`
  ([#300](https://github.com/fmadore/Live-translation/pull/300)). Google says it roughly halves
  the wait before the first translation, from over three seconds to under two.
- Nothing else changes: the same 78 caption languages, the same Gemini key, the same price
  (about $0.037 a minute while it translates, $1.25 to $2.21 an hour), and the original speech
  still shows above the translation.
- Gemini subtitles stay on `gemini-3.5-transcribe-live`: Google announced no newer
  transcription model.

## Remove asks first

- **Remove** beside a saved API key now asks *Remove the … key?* before deleting it from
  Windows Credential Manager (the Keychain on a Mac). **Keep key** has the focus and Escape
  keeps the key, so a stray click no longer costs a key you have to fetch again
  ([#299](https://github.com/fmadore/Live-translation/pull/299)).

## The documentation site

- The guides and the privacy policy are now at
  [live-translation.frederickmadore.com](https://live-translation.frederickmadore.com/). The
  privacy policy linked from the question asked before audio first goes to a provider, and the
  setup guide linked from the Zoom captions dialog, open there
  ([#297](https://github.com/fmadore/Live-translation/pull/297)). The old addresses redirect.

No command, event, error id, capability or CSP changes. The audio still goes only to the
provider you chose, under your own key, so the
[privacy policy](https://live-translation.frederickmadore.com/privacy.html) is unchanged.

Everything in [1.17.0](https://github.com/fmadore/Live-translation/releases/tag/v1.17.0) is
included: Settings › App › Text size for the operator window, and a Loudspeakers? reminder in the
pre-flight checklist under Both sources.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_1.17.1.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v1.17.1/Live.Translation_1.17.1.msixbundle),
  with native x64 and ARM64 packages at version **1.17.1.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_1.17.1_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-1171-handoff)
records the package checks and the remaining Store steps.
