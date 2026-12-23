# Documentation

The developers' index. The public home page on GitHub Pages,
<https://live-translation.frederickmadore.com/>, is [`index.html`](index.html) in this folder
([#252](https://github.com/fmadore/Live-translation/issues/252)), with the same page in
[French](fr/index.html) and in [German](de/index.html); it links here as *Developer
documentation*, through GitHub, because Pages publishes this file only as raw Markdown once an
`index.html` exists. Pages publishes `docs/` and nothing above it, so a link from these guides to
a file elsewhere in the repository uses its GitHub URL; `src/lib/docsLinks.test.ts` fails on a
relative link that leaves `docs/`.

Jekyll renders every other Markdown page here with [`_layouts/default.html`](https://github.com/fmadore/Live-translation/blob/main/docs/_layouts/default.html),
which gives it the home page's masthead, palette and footer from
[`assets/site.css`](assets/site.css); [`assets/site.js`](assets/site.js) adds a `#` link to each
heading, the section being read in the bar under the masthead and an *On this page* list. The
user guides the home page lists are in [`_data/guides.yml`](https://github.com/fmadore/Live-translation/blob/main/docs/_data/guides.yml), which names them
*Guide* and lists the others at the foot of each; a new guide goes there and on the home page.
Search engines are asked to list the guides, the home page and the privacy policy, and no other page.

These guides describe the latest version; what is newer than the last release says from which version
it holds. [Releases](release-notes.md) says what each version brought and which one each Store has. The
[23 December review](app-review-2026-12-23.md) lists what is open; earlier audits are in the
[app reviews](app-review-2026-12-21.md) before it and in the [archive](archive/).

## Using the app

- [Installing and updating](installing.md): the file for each system, what Windows and macOS ask, the
  first start, updates, and what stays behind when the app is removed.
- [Troubleshooting](troubleshooting.md): by symptom, with the messages the app shows.
  `src/lib/troubleshooting.test.ts` fails when a message it quotes is worded differently in the app.
- [Offline captions with Whisper and Cohere](local-whisper.md): models (Large v3 Turbo and
  Cohere Transcribe included), languages, offline setup, translation into English, speech
  detection, the graphics processor, pending audio and Stop.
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

- [Architecture](architecture.md), [Kalamu parity checklist](kalamu-parity.md) and [native Whisper build requirements](local-whisper.md#building).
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
