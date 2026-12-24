# Documentation

The developers' index. The public site, <https://live-translation.frederickmadore.com/>, is built from
[`site/`](https://github.com/fmadore/Live-translation/tree/main/site) and from this folder, and
[its README](https://github.com/fmadore/Live-translation/blob/main/site/README.md) says how. Of the
pages here it has the ones under *Using the app* below and a page made from the
[releases](release-notes.md); a link from one of them to any other file here leads to GitHub. A link
from `docs/` to a file outside it uses its GitHub URL: `src/lib/docsLinks.test.ts` fails on a relative
one, and on a link that leads nowhere.

These guides describe the latest version; what is newer than the last release says from which version
it holds. [Releases](release-notes.md) says what each version brought and which one each Store has. The
[23 December review](app-review-2026-12-23.md) lists what is open; earlier audits are in the
[app reviews](app-review-2026-12-21.md) before it and in the [archive](archive/).

## Using the app

- [Installing and updating](installing.md): the file for each system, what Windows and macOS ask, the
  first start, updates, and what stays behind when the app is removed.
- [Captioning an event](captioning-an-event.md): from the week before a talk to its transcript.
- [Troubleshooting](troubleshooting.md): by symptom, with the messages the app shows.
  `src/lib/troubleshooting.test.ts` fails when a message it quotes is worded differently in the app.
- [Offline captions with Whisper and Cohere](local-whisper.md): which model to download, translation
  into English, the graphics processor, and going on with Whisper when a cloud engine stops.
- [Cloud engines and keys](cloud-engines.md): which service to choose, how to get a key, and what an
  hour costs. `site/site.test.ts` holds its rates to the app's.
- [Transcribing a recording](recordings.md): an audio or video file read by a local engine, the kinds
  of file it reads, and how long it takes.
- [Caption languages](language-coverage.md): translation targets and spoken languages for each engine.
- [Capturing one application](application-capture.md).
- [Meeting controls and profiles](usability.md): Pause, two caption languages and shortcuts.
- [Names and terms](names-and-terms.md): the spellings each engine is asked to favour, added
  one at a time, pasted or imported from a file, and exported.
- [Caption layout](caption-layout.md): overlay placement, reading modes and filler-word lists.
- [Captions in Zoom](zoom-captions.md): sharing one caption language with a Zoom meeting's
  caption bar.
- [Qwen LiveTranslate](qwen-livetranslate.md): setting up an Alibaba Cloud Model Studio API key
  (Singapore region) for 60 languages.
- [Transcript export](transcript-export.md) and [optional history](transcript-history.md).
- [Privacy](privacy.md) and [accessibility](accessibility.md).

## Development

- [Architecture](architecture.md) and the [Kalamu parity checklist](kalamu-parity.md).
- [How the local engines run](local-engines.md): the models and their downloads, speech detection and
  the thresholds, the graphics processor, Cohere, and [what the native build needs](local-engines.md#building).
- [Checks before a release](release-checks.md): what the tests cover of each feature and what to try by
  hand, with pages of their own for [accessibility](accessibility-checks.md) and
  [audio devices](audio-device-testing.md).
- [Interface localisation](localization.md).
- [macOS port](macos.md): what is implemented, the test build and the checklist for a first run
  on a Mac ([#195](https://github.com/fmadore/Live-translation/issues/195)), and the
  [Mac App Store submission](mac-app-store.md), with its
  [decision record](decisions/2026-11-05-mac-app-store.md).
- [Linux port](linux.md): system audio (an output's PulseAudio or PipeWire
  monitor), `.deb`/`.rpm`/AppImage packages, what is still to test and the checklist for a first
  run on a desktop.
- Design notes in [decisions/](decisions/): the
  [one-click fallback engine](decisions/2026-11-23-fallback-engine.md) for a cloud source that
  ends mid-session (shipped in 1.16.0, [#248](https://github.com/fmadore/Live-translation/issues/248)).
- Provider integration notes: [Gemini](gemini-live-api.md), [OpenAI translation](openai-realtime-api.md), [OpenAI subtitles](openai-transcribe-api.md), [Mistral](mistral-realtime-api.md), [DeepL](deepl-voice-api.md), [Qwen LiveTranslate](qwen-livetranslate-api.md).
  Research for a possible sixth cloud engine, not built:
  [Soniox](soniox-realtime-api.md) ([#250](https://github.com/fmadore/Live-translation/issues/250)).
- [Security policy](https://github.com/fmadore/Live-translation/blob/main/SECURITY.md) and
  [roadmap](https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md), which has the list of
  what nobody has tried yet.
- [Repository statistics](repository-statistics.md): downloads per version and visits to the
  repository, recorded daily on the `stats` branch.

## Releasing

- [Releasing a version](store-updates.md): the steps from the version number to GitHub and the two
  Stores, and where each thing is written, once.
- [Releases](release-notes.md): every version, what it brought and which Store has it; and how its
  notes are written.
- Microsoft Store: [what it asks and how a package is checked](microsoft-store.md),
  [the text to paste](store-listing.md), [the screens of a submission](partner-center-walkthrough.md),
  [MSIX packaging](packaging-msix.md), and [what the next listing will have to say](store-listing-next.md).
- [Mac App Store](mac-app-store.md): setting it up, the listing, the review notes and the steps for
  each version.
- [Screenshots](store-screenshots/README.md) of both Stores, and how they are taken.
- [Handoffs of the versions up to 2.5.0](archive/store-handoffs.md), as they were written.
