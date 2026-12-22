# Roadmap

GitHub milestones are the source of truth for active work. This file holds the current status,
the open work and a short record of what each release shipped; the
[release notes](docs/release-notes.md), the [Store handoffs](docs/store-updates.md) and git
history keep the detail.

## Current status — 2.5.0 prepared; 2.4.0 published on GitHub and submitted to both Stores; 2.3.0 live in the Microsoft Store; 1.16.0 live in the Mac App Store

[**2.5.0**](https://github.com/fmadore/Live-translation/releases/tag/v2.5.0), prepared on
21 December 2026 ([release notes](docs/release-2.5.0.md),
[handoff](docs/store-updates.md#release-250-handoff),
[Mac App Store notes](docs/mac-app-store.md)): adds an optional **StoreKit 2 tip jar** for the Mac
App Store ([#203](https://github.com/fmadore/Live-translation/issues/203),
[#406](https://github.com/fmadore/Live-translation/pull/406); three consumable tips unlocking
nothing, verified live on TestFlight build 33 on macOS 27.2), unifies the compact transcript
export-format selector (`<Select compact>`) with the toolbar buttons and Copy-window dropdown, adds
a five-second macOS System Audio Recording stall hint (`start_tap_with_stall_hint`), and refreshes
the 10 Light-theme 1280 × 800 Mac App Store screenshots and EN/FR/DE listings
([#407](https://github.com/fmadore/Live-translation/pull/407)).

[**2.4.0**](https://github.com/fmadore/Live-translation/releases/tag/v2.4.0), published on GitHub
and submitted to both the Microsoft Store (`2.4.0.0`) and the Mac App Store (build `30`) on
21 December 2026 ([release notes](docs/release-2.4.0.md),
[handoff](docs/store-updates.md#release-240-handoff),
[Mac App Store notes](docs/mac-app-store.md)): adds **quick dictation to clipboard**
([#404](https://github.com/fmadore/Live-translation/pull/404)) via a Store-safe **Dictate** button
(`Ctrl+Shift+D` / `⇧⌘D`) and operator-only `write_clipboard` command (`arboard` 3.7.0) that routes
dictated captions solely to the operator window and leaves the overlay, Zoom and meeting history
untouched; adds automatic **Homebrew cask** updates in `release.yml`
([#400](https://github.com/fmadore/Live-translation/pull/400)); and celebrates the acceptance of
1.16.0 on the [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754)
by adding the Mac App Store badge to the README and website and preparing the 2.4.0 Mac App Store
update.

[**2.3.2**](https://github.com/fmadore/Live-translation/releases/tag/v2.3.2), published on
18 December 2026 ([release notes](docs/release-2.3.2.md),
[handoff](docs/store-updates.md#release-232-handoff)): follow-up reliability and audit fixes
([#394](https://github.com/fmadore/Live-translation/pull/394),
[#397](https://github.com/fmadore/Live-translation/pull/397),
[#398](https://github.com/fmadore/Live-translation/pull/398)). Lost apps, disconnected outputs and
missing microphones now surface the recovery banner; a saved output missing at Start reports the
same `OutputDisconnected` error on every system; the reconnecting status clears once every track
recovers; room-microphone echo is kept out of Zoom captions; OpenAI subtitles meter by billed
completion audio; saved history durations stop ticking after stop; `whisper.cpp` logs route through
`whisper_rs::install_logging_hooks()`; local helpers share `src-tauri/helper-common` with
Greek-only `;` sentence endings; and Node 26 is supported.

[**2.3.1**](https://github.com/fmadore/Live-translation/releases/tag/v2.3.1), published on
15 December 2026 ([release notes](docs/release-2.3.1.md),
[handoff](docs/store-updates.md#release-231-handoff)): the fixes from the audit of 2.3.0
([#369](https://github.com/fmadore/Live-translation/issues/369)–[#379](https://github.com/fmadore/Live-translation/issues/379)).
The Linux helpers no longer end with the thread that started them; subtitles keep zero-length
segments and correct times across joined speech; a source changed or stopped while its model loads
keeps the right engine and model; the running cost keeps its estimate for time no provider
reported; and the keep-awake hold, device recovery and model removal no longer race with each
other or leave a process behind. Still to try: a live Mistral session paused in a quiet room, a
default-device change on real hardware, and all of it on a Mac.

[**2.3.0**](https://github.com/fmadore/Live-translation/releases/tag/v2.3.0), published on
14 December 2026 and live in the Store by 15 December 2026 as the maintainer reported
([release notes](docs/release-2.3.0.md),
[handoff](docs/store-updates.md#release-230-handoff)): lands all nine High/Medium improvements
from [#364](https://github.com/fmadore/Live-translation/issues/364)
([#365](https://github.com/fmadore/Live-translation/pull/365)) — resumable HTTP `Range` model
downloads with 256 MiB free-space check, multi-stretch Silero VAD, session keep-awake, 180 s idle
local model cache and clean helper/Metal teardown, Mistral Voxtral Realtime 3 spoken-language
hint, real Gemini/Mistral usage metering, Gemini Transcribe detected-language chip with automatic
RTL layout, and server `Retry-After` backoff — alongside mid-session Bluetooth headset and
default-device recovery fixing Windows `RPC_E_CHANGED_MODE`
([#366](https://github.com/fmadore/Live-translation/pull/366)).

[**2.2.0**](https://github.com/fmadore/Live-translation/releases/tag/v2.2.0), published on
11 December 2026 ([release notes](docs/release-2.2.0.md),
[handoff](docs/store-updates.md#release-220-handoff)): reordered setup rail with collapsible
secondary panels, one-click saved overlay positions (`overlay.presets`) and meeting profiles,
Names and terms (first 100 entries) and clean sentence-end turn finalisation on Gemini 4 Live
Translate, local Silero Hybrid VAD pause detection on Gemini subtitles, and 10 refreshed Store and
guide screenshots in EN/FR/DE (rolling in
[**2.1.1**](https://github.com/fmadore/Live-translation/releases/tag/v2.1.1)'s cloud-session and
local-engine reliability fixes).

[**2.1.0**](https://github.com/fmadore/Live-translation/releases/tag/v2.1.0), published on
11 December 2026 ([release notes](docs/release-2.1.0.md),
[handoff](docs/store-updates.md#release-210-handoff)): the **names and terms** list holds up to
1,000 entries, which can be pasted, imported from a `.txt` or `.csv` file and exported; Gemini is
sent the whole list and Mistral, OpenAI and Qwen its first 100 ([guide](docs/names-and-terms.md)).
Gemini subtitles move to Google's `gemini-transcribe-live-1`, a cheaper drop-in for
`gemini-3.5-transcribe-live` ([Gemini notes](docs/gemini-live-api.md)), and for subtitles
Rehearse plays the recording in the spoken language
([#329](https://github.com/fmadore/Live-translation/pull/329)). Still to try: a live session on
the new model, a long list in a real session, and the file import on Windows and in the Mac's
sandbox.

[**2.0.0**](https://github.com/fmadore/Live-translation/releases/tag/v2.0.0), published on
9 December 2026 and live in the Store by 10 December 2026 as the maintainer reported
([release notes](docs/release-2.0.0.md), [handoff](docs/store-updates.md#release-200-handoff)),
adds **Cohere Transcribe 2 as local models**
([#326](https://github.com/fmadore/Live-translation/pull/326)): Cohere Nano and Cohere 2B join
Whisper's models under the local engine, now called *On this computer*, for 14 languages,
transcription only. In the trial
([`experiments/cohere-transcribe`](experiments/cohere-transcribe/README.md)) Nano matched Large
v3 Turbo's accuracy at about 25 times its speed on the processor. They run in transcribe.cpp in a
helper program, `transcribe-helper`, since its ggml cannot share a program with whisper.cpp's
([Cohere notes](docs/local-whisper.md#cohere-transcribe)). Checked on Linux; still to try on real
Windows and Mac hardware, and in the App Store build, whose sandbox the helper inherits.

[**1.18.2**](https://github.com/fmadore/Live-translation/releases/tag/v1.18.2), published on
8 December 2026 and live in the Store by 9 December 2026 as the maintainer reported ([release notes](docs/release-1.18.2.md),
[handoff](docs/store-updates.md#release-1182-handoff)), is the first release with the Linux
beta's `.deb`, `.rpm` and AppImage, which get the optional new-version notice
([#322](https://github.com/fmadore/Live-translation/pull/322)), with the Linux overlay showing its
captions without a graphics processor, and the operator window fitted to small screens at launch
on every system ([#321](https://github.com/fmadore/Live-translation/pull/321)). 1.18.1 was
tagged before the release workflow built the Linux packages.

[**1.18.1**](https://github.com/fmadore/Live-translation/releases/tag/v1.18.1), tagged on
7 December 2026 ([release notes](docs/release-1.18.1.md),
[handoff](docs/store-updates.md#release-1181-handoff)), carries the fixes from the 7 December run
on an M1 Mac mini ([macOS notes](docs/macos.md#second-run-7-december-2026)): the Mac overlay stays
over full-screen apps again, broken since tao 0.37.3 in 1.17.0
([#317](https://github.com/fmadore/Live-translation/pull/317)); a rehearsal no longer ticks the
pre-flight audio check, the overlay starts along the bottom of the primary display, exports say
Room and Remote as the interface does, and the Mac's application menu has Settings… (⌘,)
([#318](https://github.com/fmadore/Live-translation/pull/318)). Also Tauri 2.13, `wasapi` 0.28
and `serde_json` 1.0.157 (RUSTSEC-2026-0649 and -0650).

[**1.18.0**](https://github.com/fmadore/Live-translation/releases/tag/v1.18.0), published on
4 December 2026 and live in the Store by 7 December 2026 as the maintainer reported
([release notes](docs/release-1.18.0.md),
[handoff](docs/store-updates.md#release-1180-handoff)), adds **Qwen LiveTranslate**
([#302](https://github.com/fmadore/Live-translation/issues/302),
[#303](https://github.com/fmadore/Live-translation/pull/303)): Alibaba Cloud Model Studio's
`qwen3.8-livetranslate-flash-realtime` (Singapore endpoint `dashscope-intl.aliyuncs.com`, text
captions only, 60 languages including Chinese, Cantonese, Japanese, Korean, Thai, Vietnamese,
Indonesian, Malay, Filipino, Hindi, Bengali and Urdu, $0.30–0.51/hr confirmed live) with
glossary support. Before the release, a sentence followed by a pause no longer shows twice, and
a session no longer ends on an untranslated line repeating the whole original speech (Qwen's
`response.text.done` and transcription `completed` repeat the whole text after its lines have
closed; confirmed fixed on the live service on 4 December 2026,
[#304](https://github.com/fmadore/Live-translation/pull/304)). A Qwen session in a release
build, and on a Mac, is still to do.

[**1.17.1**](https://github.com/fmadore/Live-translation/releases/tag/v1.17.1), prepared on
2 December 2026, published on 3 December and live in the Store on 4 December 2026 as the
maintainer reported ([release notes](docs/release-1.17.1.md),
[handoff](docs/store-updates.md#release-1171-handoff)), moves Gemini translation to Google's
stable Gemini 4 Live Translate (`gemini-4-live-translate`, released the same day as a drop-in
upgrade, [#300](https://github.com/fmadore/Live-translation/pull/300)), asks before Remove
deletes a saved API key ([#299](https://github.com/fmadore/Live-translation/pull/299)), and opens
the privacy policy and Zoom guide on the new documentation site
([#297](https://github.com/fmadore/Live-translation/pull/297)). 1.17.0 was never submitted, so
1.17.1 was the Store submission and its What's new covered both.

[**1.17.0**](https://github.com/fmadore/Live-translation/releases/tag/v1.17.0), published on
30 November 2026 ([release notes](docs/release-1.17.0.md),
[handoff](docs/store-updates.md#release-1170-handoff)), adds Settings › App › Text size for the
operator window, on top of Windows' own text size and the only text size there is on a Mac
([#283](https://github.com/fmadore/Live-translation/issues/283)), and a **Loudspeakers?** row in
the pre-flight checklist under Both sources, which turns on the existing echo filter so a call on
the room's loudspeakers is not captioned twice
([#284](https://github.com/fmadore/Live-translation/pull/284)). Its tag was the first real run of
the release workflow's single Whisper Vulkan helper build
([#293](https://github.com/fmadore/Live-translation/pull/293)), which passed. It was not
submitted to the Store: 1.17.1 takes its place.

Before it, the Store served [**1.16.1**](https://github.com/fmadore/Live-translation/releases/tag/v1.16.1)
(24 November 2026, MSIX 1.16.1.0), read with `Get-AppxPackage` on the maintainer's ARM64 PC on
30 November 2026 (SignatureKind Store) ([release notes](docs/release-1.16.1.md),
[handoff](docs/store-updates.md#release-1161-handoff)). It puts Gemini Transcribe on VERBATIM:
1.16.0's notes announced it, but the change had been committed after its pull request merged and
was left off `main` until [#277](https://github.com/fmadore/Live-translation/pull/277). Trying
it in the app found Gemini losing a word where it cuts continuous speech every 8 to 11 seconds;
[#280](https://github.com/fmadore/Live-translation/pull/280) keeps what the client can, and
cutting at real pauses on the client is open
([#281](https://github.com/fmadore/Live-translation/issues/281)).

Before it, the Store served [**1.16.0**](https://github.com/fmadore/Live-translation/releases/tag/v1.16.0)
(23 November 2026, MSIX 1.16.0.0), read with `Get-AppxPackage` on the maintainer's ARM64 PC on
24 November 2026 (SignatureKind Store) ([release notes](docs/release-1.16.0.md),
[handoff](docs/store-updates.md#release-1160-handoff)). It adds OpenAI subtitles through
`gpt-live-transcribe` ([#251](https://github.com/fmadore/Live-translation/issues/251)); a
banner that continues a cloud source with offline Whisper in the same session when its engine
stops on a key, quota or billing error, or has been reconnecting for 30 seconds
([#248](https://github.com/fmadore/Live-translation/issues/248)); a spoken language for Gemini
subtitles and OpenAI noise reduction by source
([#249](https://github.com/fmadore/Live-translation/issues/249)); Gemini subtitles that no
longer repeat everything said before (a bug since 1.4.0; verbatim mode follows in 1.16.1); the
first words after Start kept on cloud engines; and the fixes of the
[20 November audit](#the-20-november-audit). None of the engine changes has run against a real
provider failure or on a Mac; the pull requests list what to check by hand.

Before it, the Store served [**1.15.0**](https://github.com/fmadore/Live-translation/releases/tag/v1.15.0)
(17 November 2026, MSIX 1.15.0.0), read with `Get-AppxPackage` on the maintainer's ARM64 PC on
23 November 2026 (SignatureKind Store); the submission and certification dates were not
recorded ([handoff](docs/store-updates.md#release-1150-handoff),
[release notes](docs/release-1.15.0.md)). It shipped the work of the
[16 November app review](docs/app-review-2026-11-16.md)
([#227](https://github.com/fmadore/Live-translation/pull/227)): a spending guard for cloud
engines, markers and Find in the transcript, a notice on the overlay for breaks, opt-in
system-wide Pause and overlay keys, a new-version notice for copies installed from GitHub
([#217](https://github.com/fmadore/Live-translation/issues/217)), Mistral keeping a quiet source
open ([#230](https://github.com/fmadore/Live-translation/pull/230)) and several saved sessions
deleted or saved at once ([#231](https://github.com/fmadore/Live-translation/pull/231)). On the
Mac, 1.13.1 waited twelve days in App Review unanswered and was withdrawn on 23 November 2026;
1.16.0 (build 9) was submitted in its place the same day.

Before it, the Store served
[**1.14.0**](https://github.com/fmadore/Live-translation/releases/tag/v1.14.0)
(13 November 2026, MSIX 1.14.0.0), read with `Get-AppxPackage` on 17 November 2026
([handoff](docs/store-updates.md#release-1140-handoff),
[release notes](docs/release-1.14.0.md)): DeepL as an experimental fourth cloud translation
engine, for paid DeepL API plans only
([#220](https://github.com/fmadore/Live-translation/pull/220)); Mistral subtitles that reconnect
after a transcription timeout (code 3804); and overlay rows that each show a line when both
sources share a strip sized for one ([#221](https://github.com/fmadore/Live-translation/pull/221)).

Before it, the Store served
[**1.13.1**](https://github.com/fmadore/Live-translation/releases/tag/v1.13.1)
(11 November 2026, MSIX 1.13.1.0), read with `Get-AppxPackage` on 13 November 2026
([handoff](docs/store-updates.md#release-1131-handoff),
[release notes](docs/release-1.13.1.md)). It carried the fixes from the Mac app's first run on a
real Mac on top of 1.13.0, which was tagged on 10 November 2026 and published on GitHub only
([release notes](docs/release-1.13.0.md),
[handoff](docs/store-updates.md#release-1130-handoff)): the Mac
app, Whisper on the graphics processor, speech detection, Large v3 Turbo, names and terms for
Gemini Transcribe and Whisper, the prompt before audio first goes to a cloud provider, and the
switch that leaves out the call heard by the room microphone with Both sources. The
[10 November app review](docs/app-review-2026-11-10.md) lists the findings fixed before the tag
([#213](https://github.com/fmadore/Live-translation/pull/213)) and what is still to check by hand.

Before it, the Store served
[**1.12.0**](https://github.com/fmadore/Live-translation/releases/tag/v1.12.0)
(27 October 2026, MSIX 1.12.0.0), live as reported by the maintainer on 10 November 2026; the
submission and certification dates were not recorded
([handoff](docs/store-updates.md#release-1120-handoff), [release notes](docs/release-1.12.0.md)).
1.12.0 replaced 1.11.0 and added:
- [#189](https://github.com/fmadore/Live-translation/pull/189): captions in Zoom, one caption
  language sent to a Zoom meeting's own caption bar through the host's caption API token
  ([guide](docs/zoom-captions.md)), with a toolbar button labelled *Zoom captions* and a generic
  captions mark rather than Zoom's logo.
- [#188](https://github.com/fmadore/Live-translation/pull/188): no flashes or layout shifts in
  setup and the transcript; [#190](https://github.com/fmadore/Live-translation/pull/190): the
  pre-flight says why Start waits for an application.

Before it, the Store served
[**1.11.0**](https://github.com/fmadore/Live-translation/releases/tag/v1.11.0) (26 October 2026,
MSIX 1.11.0.0), accepted as reported by the maintainer the day it was tagged
([handoff](docs/store-updates.md#release-1110-handoff), [release notes](docs/release-1.11.0.md)).
1.11.0 replaced 1.10.0 (batches 4–6 of the
[22 October app review](docs/app-review-2026-10-22.md), which also lists what is left) and
added:
- [#182](https://github.com/fmadore/Live-translation/pull/182): an optional Buy Me a Coffee
  link in Settings › App and on the start screen, which unlocks nothing, with a README section
  and the repository's Sponsor button; and no empty band at the bottom of the operator window.
  It closed [#180](https://github.com/fmadore/Live-translation/issues/180). The Store
  supporter add-on that issue also proposed is not planned: the Store cannot sell a pure
  donation, and a paid cosmetic extra would contradict "unlocks nothing".

Store copy leads with offline captions and optional cloud translation; the scripted demo stays
available as a setup-free display check. Fresh installs select Whisper with Base and automatic
detection, while upgrades preserve saved setups.

The public site, <https://live-translation.frederickmadore.com/>, has a home page
([#252](https://github.com/fmadore/Live-translation/issues/252)); since 24 November 2026 the
user guides and the privacy policy share its look, with a link to each section and a contents
list, and every page credits the developer. Its guides still need the work listed under
[Open verification](#open-verification).

## Open verification

The code for these has landed; what remains is evidence from Windows hardware, an installed
package or a native speaker, kept distinct from unit and fixture tests. The
[1.16.0 handoff](docs/store-updates.md#release-1160-handoff) carries the open checks, with
[1.15.0's](docs/store-updates.md#release-1150-handoff),
[1.14.0's](docs/store-updates.md#release-1140-handoff),
[1.13.1's](docs/store-updates.md#release-1131-handoff) and
[1.13.0's](docs/store-updates.md#release-1130-handoff).

- **DeepL Voice** ([notes](docs/deepl-voice-api.md)): a first live session with a paid key, which
  confirms the line breaks, segment times, the target codes `en-US`, `zh-Hans` and `nb`, the
  keepalive and the token lifetime; until then the engine picker calls DeepL experimental.

- **Local Whisper:** live hardware, language and Store-package checks
  ([local Whisper](docs/local-whisper.md)), now including Small translating real speech into
  English, the speed of the SIMD builds on x64 and ARM64, an x64 PC without AVX2, a model
  download behind a proxy and quitting with a large backlog.
- **Cloud session resilience** (6 October review, batches 1–2): a live handover, an OpenAI
  session past 60 minutes, Gemini Translate's answer to `audioStreamEnd`, pong replies from
  every provider and Mistral's real `error` payloads.
- **Voxtral Realtime 3.1:** a first live session, and whether the on-demand flush works beside turn
  detection ([what to check](docs/mistral-realtime-api.md#live-check-pending-on-31)).
- **Voxtral Realtime 3** ([#153](https://github.com/fmadore/Live-translation/issues/153)):
  - Real French and English conference speech against 2602 at 240, 480 and 960 ms.
  - Whether the glossary fixes names the model gets wrong.
  - Whether lines break at turn ends and sentence ends on a live speaker and in a Q&A.

  The [21 October check](docs/mistral-realtime-api.md#live-check-21-october-2026) used the
  synthetic rehearsal recordings: both models were word-perfect, and every caption closed on a
  whole sentence.
- **Gemini Transcribe Live 1 and long lists:** a live session on `gemini-transcribe-live-1`
  (the `live_probe` tests), one with a list of several hundred names, and whether Mistral, OpenAI
  and Qwen take more than 100 ([guide](docs/names-and-terms.md)). Importing a file from the
  Mac's sandboxed build is not tried yet.
- **Cloud caption languages** ([#78](https://github.com/fmadore/Live-translation/issues/78)):
  live endpoint and speech acceptance ([language coverage](docs/language-coverage.md)).
- **Accessibility and tray** ([#24](https://github.com/fmadore/Live-translation/issues/24),
  [#22](https://github.com/fmadore/Live-translation/issues/22)): the Narrator, contrast-theme
  and text-scaling walks in [accessibility](docs/accessibility.md#release-checklist-manual-on-windows),
  and keyboard and Narrator operation of the tray menu. Text scaling at the 980 × 660 minimum
  has been verified only in a browser preview at a forced factor, not with the Windows slider.
- **French and German Store listings** (French:
  [#23](https://github.com/fmadore/Live-translation/issues/23)): final-package screenshots and
  a native-speaker review of the catalog and Store copy ([localization](docs/localization.md)).
- **Audio** ([#27](https://github.com/fmadore/Live-translation/issues/27),
  [#28](https://github.com/fmadore/Live-translation/issues/28)): the application isolation
  matrix and the [hardware matrix](docs/audio-device-testing.md) — Teams/Zoom, browser child
  processes, device changes, sleep/wake and mixed-DPI displays. System capture was tested on
  ARM64 hardware with wasapi 0.27, not yet with 0.28, and not on x64; a 24-bit microphone has
  not been tried.
- **Export and responsive captions** ([#26](https://github.com/fmadore/Live-translation/issues/26),
  [#77](https://github.com/fmadore/Live-translation/issues/77)): the remaining
  [export checks](docs/transcript-export.md); user feedback, packaged Windows checks and fresh
  screenshots for the [caption layout](docs/caption-layout.md), including the overlay's restore
  across launches with a 150% laptop and a 100% projector and its recovery when a display is
  unplugged mid-session.

- **Next test session: guides on the site.** The Windows screenshots in the
  [Store listing](docs/store-listing.md) and on the [home page](https://live-translation.frederickmadore.com/)
  were updated to 1.16.1 on 24 November 2026. The next hands-on session in the installed app
  (Windows, Mac and Linux) is the occasion to enrich and improve the user guides the site links to
  (local Whisper, application capture, Zoom, Qwen, meeting controls, caption layout, languages,
  export, history, accessibility): task by task, with what to click, screenshots of each step and
  what to do when it goes wrong, in place of today's mix of user steps, release notes and
  developers' checks. Each guide's developer and verification notes move to the developers' pages
  it links to.

## Planning conventions

- A milestone is a release outcome, not a promised date.
- Each active issue owns one independently testable change and carries its acceptance criteria.
- High-priority correctness, data-safety, and build work lands before optional features in the
  same milestone.
- Windows behavior is verified in an installed MSIX as well as browser/Tauri development; audio
  changes also require real hardware and a meeting-app test.
- Experimental Windows APIs remain outside Store builds until Microsoft documents them as stable
  and Store-eligible.

## Next

### The 21 December review

A review of v2.5.0 and the refactoring roadmap it led to, implemented but for one item that needs
a Mac with two displays, and not released yet: [21 December app
review](docs/app-review-2026-12-21.md), with [what is left to
try](docs/app-review-2026-12-21.md#left-to-try) on a Mac, on Windows and with provider keys.

### On main after 1.18.1

- **Linux beta, attached to each release from 1.18.2** ([Linux notes](docs/linux.md);
  1.18.1 was tagged before the Linux jobs were added to the release workflow):
  system audio from the chosen output's PulseAudio or PipeWire monitor, microphones through the same server, device changes,
  export through the desktop portal, links through `xdg-open`, the overlay kept out of the
  keyboard while click-through, wording for any desktop in all three languages, and `.deb`,
  `.rpm` and AppImage bundles built and started by a Linux test build workflow, which also
  bundles the Whisper Vulkan helper. `release.yml` attaches the three packages to each release,
  and they get the optional new-version notice. Still to do: a run on real hardware (X11 and
  Wayland), application capture through PipeWire, the overlay and shortcuts under Wayland
  ([#314](https://github.com/fmadore/Live-translation/issues/314)), and a channel that updates
  the app itself ([#315](https://github.com/fmadore/Live-translation/issues/315): Flathub refuses
  AI-written manifests).

### The 20 November audit

A whole-repository audit of v1.15.0 (`cd0289b`) was checked finding by finding against the code
on 20 November 2026. Its fixes shipped in 1.16.0. Since then, on main: the release workflow builds
the Whisper Vulkan helper once per architecture, in a `vulkan-helper` job whose artefact `build`
and both `msix` packages take ([#245](https://github.com/fmadore/Live-translation/issues/245); its first tag run, for
1.17.0, passed). Of [#246](https://github.com/fmadore/Live-translation/issues/246), two items are left on purpose: one
`WhisperState` for both sources, which waits for a memory measurement, and the
`ProcessGuard` check in the Windows loopback, which is cheap where it is. No structural change is needed; what it found is filed in the milestone
[1.16 — Audit fixes](https://github.com/fmadore/Live-translation/milestone/4), each issue with
its files, the fix and its acceptance criteria. Suggested order:

1. **Before the next Mac upload and Store submission:** [#232](https://github.com/fmadore/Live-translation/issues/232) (the System Audio Recording
   hint returning after a pause in a call; to try on the Mac), [#235](https://github.com/fmadore/Live-translation/issues/235) (a failed History delete
   blocks the session; the batch confirmation survives a filter change) and [#242](https://github.com/fmadore/Live-translation/issues/242) (interface
   and German and French strings).
2. **Captions and sessions:** [#233](https://github.com/fmadore/Live-translation/issues/233) (echo filter and source-only interims), [#234](https://github.com/fmadore/Live-translation/issues/234) (DeepL
   and Mistral turn closing), [#243](https://github.com/fmadore/Live-translation/issues/243) (one punctuation table for turn ends and Zoom), [#237](https://github.com/fmadore/Live-translation/issues/237)
   (Whisper overlap and loops in Chinese and Japanese), [#238](https://github.com/fmadore/Live-translation/issues/238) (microphone unplugged
   mid-session; Test audio and driver panics).
3. **Overlay and setup:** [#236](https://github.com/fmadore/Live-translation/issues/236) (clamp `undo_overlay_move`; a strip left off an unplugged
   display), [#241](https://github.com/fmadore/Live-translation/issues/241) (reduced motion and the overlay's fit), [#240](https://github.com/fmadore/Live-translation/issues/240) (stale Whisper model
   list), [#239](https://github.com/fmadore/Live-translation/issues/239) (Vulkan helper crash report).
4. **Tests, release workflow and cleanups:** [#244](https://github.com/fmadore/Live-translation/issues/244), [#245](https://github.com/fmadore/Live-translation/issues/245) (check all six artefacts before
   publishing) and [#246](https://github.com/fmadore/Live-translation/issues/246).

Where the audit was wrong or overstated, the issue says so: the Vulkan helper is killed on
purpose and stays so ([#239](https://github.com/fmadore/Live-translation/issues/239)); the placement check is generous by design ([#236](https://github.com/fmadore/Live-translation/issues/236)); the
allocation, cache and memory savings are unmeasured ([#243](https://github.com/fmadore/Live-translation/issues/243), [#245](https://github.com/fmadore/Live-translation/issues/245), [#246](https://github.com/fmadore/Live-translation/issues/246)).

Features and research it raised, outside the milestone: [#248](https://github.com/fmadore/Live-translation/issues/248) (fallback engine), [#247](https://github.com/fmadore/Live-translation/issues/247)
(one DeepL session for two caption languages), [#249](https://github.com/fmadore/Live-translation/issues/249) (provider settings), [#250](https://github.com/fmadore/Live-translation/issues/250) (Soniox),
[#251](https://github.com/fmadore/Live-translation/issues/251) (OpenAI subtitles) and [#252](https://github.com/fmadore/Live-translation/issues/252) (a public home page on GitHub Pages).

### Earlier

- **Deferred from the [16 November app review](docs/app-review-2026-11-16.md):** saving the
  transcript to a chosen folder at Stop (the Mac App Store sandbox needs a security-scoped
  bookmark for a folder kept across launches). The one-click fallback engine it also deferred
  shipped in 1.16.0 ([#248](https://github.com/fmadore/Live-translation/issues/248)).

[#187](https://github.com/fmadore/Live-translation/issues/187) was triaged on 26 October 2026:
captions in Zoom first, then Whisper's names-and-terms prompt and speech detection; OBS output
and a display-only corrections list only if needed; Teams CART, the LAN audience viewer, richer
glossaries, live corrections and offline text translation are not planned.

- **Captions in Zoom:** sharing one caption language with a Zoom meeting's own caption bar
  ([guide](docs/zoom-captions.md)) shipped in 1.12.0, after the maintainer's test in a real
  meeting on 27 October 2026. The finer live meeting checks listed in the guide are still to be
  recorded.

- **macOS ([#195](https://github.com/fmadore/Live-translation/issues/195), closed):** implemented for
  Apple silicon, macOS 15 and later: system audio and one-application capture through Core Audio
  taps, device notifications, the overlay by window level, the Save panel, the Keychain, ⌘Q and
  the Dock, macOS wording and ⌘ shortcuts in all three languages, a macOS CI lane, a test build
  on every push, a notarised disk image built by the release workflow from 1.13.0 on and a free Mac App Store build with its upload workflow
  ([macOS notes](docs/macos.md), [App Store notes](docs/mac-app-store.md)). That workflow
  uploaded a build to App Store Connect on 5 November 2026, which was not submitted; 1.13.1 was,
  was withdrawn after twelve days in App Review, and 1.16.0 (build 9) was submitted on 23 November 2026 and **accepted on 21 December 2026** ([Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754)); **2.4.0 (build 30)** was submitted the same day as the first Mac App Store update (*Waiting for Review*). First run on a real Mac (an M2 Mac mini on macOS 26, direct and sandboxed builds) on
  10–11 November 2026, whose fixes shipped in 1.13.1
  ([macOS notes](docs/macos.md#first-run-1011-november-2026)). The paid trial proposed in the issue was dropped: the Mac version is
  free, with an optional StoreKit 2 tip jar ([#203](https://github.com/fmadore/Live-translation/issues/203))
  implemented for the next Mac App Store submission (pending Paid Applications Agreement, Small
  Business Program enrolment, App Store Connect consumable products and TestFlight sandbox check).

- **DeepL Voice as a fourth cloud translation engine** (merged in
  [#220](https://github.com/fmadore/Live-translation/pull/220), in 1.14.0, marked experimental
  until a live session has run): DeepL's
  realtime Voice API transcribes and translates in one stream, into 42 of the catalog's caption
  languages, from a company based in the EU ([DeepL notes](docs/deepl-voice-api.md)). Each
  session first requests a single-use token over HTTPS, then streams 16 kHz PCM over a WebSocket.
  It needs a paid DeepL API plan: on 11 November 2026 the Voice route answered 404 on the free
  API host and 403 on the paid one, without credentials, so a free key can never open a session.
  Still to settle: the rate (about $1.85 an hour from third-party sources, not
  from DeepL's own page), the target codes `en-US`, `zh-Hans` and `nb`, and the real latency and
  line breaks on French speech. Later: one DeepL session can carry up to five caption languages,
  so sharing it between the session's two caption languages would halve the cost ([#247](https://github.com/fmadore/Live-translation/issues/247)).

- **The [10 November app review](docs/app-review-2026-11-10.md):** its fixes, the release
  workflow's checks among them, shipped in 1.13.0
  ([#213](https://github.com/fmadore/Live-translation/pull/213)); the review tracks each
  finding's status, what is left for the maintainer and what is still to check by hand.

- **Names and terms beyond Voxtral:** the setup's list also goes to Gemini Transcribe as
  `customVocabulary` and to local Whisper as its decoder prompt, cut to the terms that fit
  ([Whisper notes](docs/local-whisper.md#names-and-terms)).

- **Whisper's speech detection, graphics processor and Turbo:** Silero's voice-activity model,
  bundled, skips windows without speech; loops and subtitle credits are cut from captions;
  Whisper runs on the graphics processor through Metal on a Mac and a Vulkan helper on Windows,
  falling back to the processor; Large v3 Turbo is offered for subtitles
  ([Whisper notes](docs/local-whisper.md#speech-detection)). Speeds on real graphics
  processors are still to be measured.
  The translation models document no vocabulary field, so translated captions take no list.

- **One voice captioned once with Both sources:** with a switch under Both, off by default, a
  room-microphone line repeating what the system audio was captioned with at the same moment is
  left out, judged on the text
  ([architecture](docs/architecture.md#one-voice-captioned-twice)); the setup and the stage say
  where Whisper decoded and why the graphics processor could not be used; on Windows the Vulkan
  helper ends with the app even if a driver call hangs. Learnt from OpenWhispr's meeting
  pipeline (November 2026). A real room with loudspeakers, a call and a local speaker talking
  over it is still to be tried; once it has been, the switch could default to on.

## Unscheduled and research

- [#32 — Windows AI speech-recognition prototype](https://github.com/fmadore/Live-translation/issues/32)
  was closed as not planned on 20 November 2026: local Whisper fills the role on every PC, the
  API is still experimental and so barred from Store builds, and it crashed natively on the
  target ARM64 Surface during the 1.0.x certification attempts. To reopen if Microsoft ships it
  in a stable, Store-eligible channel.
- [#12 — automatic FR ⇄ EN direction](https://github.com/fmadore/Live-translation/issues/12)
  needs a measured provider-switching design before it becomes a release commitment. Two
  caption languages already serve the bilingual room: both directions run side by side, at
  twice the cost, with no switching to get wrong. Leads for one stream: Soniox's two-way mode
  ([#250](https://github.com/fmadore/Live-translation/issues/250)) and one DeepL session for both languages ([#247](https://github.com/fmadore/Live-translation/issues/247)).
  The need itself, each utterance captioned once in the other language without switching
  direction, is tracked as a dialogue mode in [#390](https://github.com/fmadore/Live-translation/issues/390).
- Multi-monitor overlay presets: named placements to switch between in a running session, such
  as "bottom of the projector" and "top of the laptop". The overlay already reopens where it was
  last placed on each display arrangement, clamped to a connected display, and a meeting
  profile already carries a placement with its setup, and since 1.7.0 a display unplugged or
  reconnected mid-session moves the overlay off it and back; what remains is choosing among
  several without a profile and without move mode.
- Make rate-card verification dates visible: apart from Mistral's, whose source and date are in
  the [Mistral API notes](docs/mistral-realtime-api.md#scope), the rates in `providers.ts` have
  no in-repo source or date
  ([6 October review](docs/app-review-2026-10-06.md#5-dependencies-and-provider-drift)).
- The other feature candidates of the
  [6 October review](docs/app-review-2026-10-06.md#6-feature-candidates), beyond #12 (its F3):
  an OBS mode (F4; [#393](https://github.com/fmadore/Live-translation/issues/393)), only if livestreaming needs it; small provider adoptions (F6; [#249](https://github.com/fmadore/Live-translation/issues/249)); and an opt-in
  transcript polish after the session (F7). Per-origin labels (F5) already show on the overlay
  whenever both sources are on screen; captions on attendees' phones over the LAN (F4) and local
  text translation (F8) were set aside in the
  [#187](https://github.com/fmadore/Live-translation/issues/187) triage.
- Streaming local recognition ([#391](https://github.com/fmadore/Live-translation/issues/391)): NVIDIA's cache-aware streaming models (Nemotron Speech
  Streaming, English; Nemotron 3.5 ASR Streaming, 15 languages with detection) and Parakeet TDT
  v3 (25 languages) through sherpa-onnx, as OpenWhispr runs them, would give interim captions
  offline, which Whisper's ten-second windows cannot. Lessons from their Windows packaging:
  rename the bundled ONNX Runtime and rewrite its importers, because Windows 11 ships an older
  `onnxruntime.dll` in System32 that some loader configurations pick first; and use sherpa's
  `-no-tts` archives, whose TTS builds link espeak-ng (GPL-3.0). whisper.cpp 1.9.0 added
  Parakeet support upstream, which would avoid a second inference runtime, but whisper-rs 0.16
  still vendors 1.8.3 and has no binding for it (checked 20 November 2026). transcribe.cpp,
  which now runs Cohere Transcribe in its own helper, also runs Nemotron's streaming models and
  Parakeet: the trial measured Nemotron 3.5 ASR Streaming's words on screen within a second at
  Whisper Small's accuracy on clean speech
  ([`experiments/cohere-transcribe`](experiments/cohere-transcribe/README.md)), so a live
  preview line from the same helper is the likely next step. Research only.
- Cohere Transcribe on the graphics processor: the Cohere helper runs on the processor only, which
  holds Cohere 2B back on slower PCs. llama.cpp v1.2.0 (16 December 2026) runs Cohere Transcribe
  2.0 through its multimodal library
  ([ggml-org/llama.cpp#34034](https://github.com/ggml-org/llama.cpp/pull/34034)), on Vulkan and
  Metal as well as the processor. Not yet worth a switch (checked 17 December 2026): the support
  is days old and its server decodes one stream at a time; `llama-cpp-2` 0.1.161, the latest Rust
  binding, predates it; llama.cpp brings its own ggml, so it would still need a helper of its
  own; and it has none of the streaming models transcribe.cpp offers for
  [#391](https://github.com/fmadore/Live-translation/issues/391). A trial in `experiments/` once
  a binding carries it, or once transcribe.cpp gains a graphics backend of its own. Research
  only.
- More engines ([#250](https://github.com/fmadore/Live-translation/issues/250)): Soniox returns transcript and translation on one stream
  at a fraction of the current rates, one target language per session. It needs its
  documentation read, privacy terms and a billable trial before a decision. OpenAI's
  `gpt-live-transcribe` ([#251](https://github.com/fmadore/Live-translation/issues/251)) is on
  main as a subtitle engine, tried on the rehearsal recordings only
  ([notes](docs/openai-transcribe-api.md)); a live session in a real room comes before it is
  advertised.
- A billable provider smoke workflow: an explicitly manual run of live credentials against a
  golden audio fixture. It is intentionally not automatic because it costs money and CI secrets
  are not available to forked pull requests.

## Shipped

- **2.0.0** (9 December 2026; live in the Store by 10 December 2026): Cohere Transcribe 2 as
  local models beside Whisper's, Cohere Nano and Cohere 2B in 14 languages, run by
  `transcribe-helper`; the local engine renamed *On this computer* (#326).
  [Release body](docs/release-2.0.0.md).
- **1.18.2** (8 December 2026; live in the Store by 9 December 2026): the first Linux beta packages, with the new-version
  notice (#322); the Linux overlay without a graphics processor, and the operator window fitted
  to small screens on every system (#321). [Release body](docs/release-1.18.2.md).
- **1.18.1** (7 December 2026; tagged on GitHub): the Mac overlay over full-screen apps again (#317); no
  audio tick from a rehearsal, the overlay starting along the bottom, Room and Remote in
  exports, Settings… (⌘,) on a Mac (#318); Tauri 2.13 and `serde_json` 1.0.157.
  [Release body](docs/release-1.18.1.md).
- **1.18.0** (4 December 2026; live in the Store by 7 December 2026): Qwen LiveTranslate
  (Alibaba Cloud Model Studio, Singapore) as a fifth translation engine, in 60 caption
  languages, with names and terms
  ([#302](https://github.com/fmadore/Live-translation/issues/302),
  [#303](https://github.com/fmadore/Live-translation/pull/303),
  [#304](https://github.com/fmadore/Live-translation/pull/304)). A Qwen session in a release
  build is still to do. [Release body](docs/release-1.18.0.md).
- **1.17.1** (2 December 2026; live in the Store from 4 December 2026): Gemini translation on
  `gemini-4-live-translate` ([#300](https://github.com/fmadore/Live-translation/pull/300)); a
  confirmation before Remove deletes a saved API key
  ([#299](https://github.com/fmadore/Live-translation/pull/299)); the privacy policy and Zoom guide
  links on the new documentation site
  ([#297](https://github.com/fmadore/Live-translation/pull/297)). A live Gemini translation
  session on the new model is still to do. [Release body](docs/release-1.17.1.md).
- **1.17.0** (30 November 2026; published, never submitted: goes to the Store inside 1.17.1): Settings › App › Text size for the operator window,
  90 to 150% of the system's text size, the only factor on a Mac
  ([#283](https://github.com/fmadore/Live-translation/issues/283)); a Loudspeakers? row in the
  pre-flight checklist under Both sources
  ([#284](https://github.com/fmadore/Live-translation/pull/284)); the Whisper Vulkan helper built
  once per architecture in the release workflow
  ([#293](https://github.com/fmadore/Live-translation/pull/293)). Text size was
  walked at 90 and 150% in the published Windows build on 30 November 2026; the walk with
  Windows' slider at 150%, the walk on a Mac ([accessibility](docs/accessibility.md)) and a fresh
  Settings › App screenshot for the [guide](docs/usability.md) are still to do.
  [Release body](docs/release-1.17.0.md).
- **1.16.1** (24 November 2026; live in the Store, read 30 November 2026): Gemini Transcribe on VERBATIM, as 1.16.0 announced,
  with a segment Gemini ends without a final kept from its interim text
  ([#277](https://github.com/fmadore/Live-translation/pull/277)).
- **1.16.0** (23 November 2026; in the Store until 1.16.1): OpenAI
  subtitles through `gpt-live-transcribe` ([#251](https://github.com/fmadore/Live-translation/issues/251)); continuing a cloud source with
  offline Whisper in the same session when its engine stops ([#248](https://github.com/fmadore/Live-translation/issues/248)); a spoken language
  for Gemini subtitles and OpenAI noise reduction by source ([#249](https://github.com/fmadore/Live-translation/issues/249)); Gemini subtitles
  that no longer repeat earlier speech; the first words after Start kept on cloud engines; and
  the fixes of the [20 November audit](#the-20-november-audit)
  ([#257](https://github.com/fmadore/Live-translation/pull/257)–[#261](https://github.com/fmadore/Live-translation/pull/261), [#272](https://github.com/fmadore/Live-translation/pull/272)).
  [Release body](docs/release-1.16.0.md).
- **1.15.0** (17 November 2026; live in the Store, read 23 November 2026): a spending guard for
  cloud engines, markers and Find in the transcript, a notice on the overlay for breaks, opt-in
  system-wide Pause and overlay keys, a new-version notice for copies installed from GitHub
  ([#217](https://github.com/fmadore/Live-translation/issues/217)), Mistral keeping a quiet source open
  ([#230](https://github.com/fmadore/Live-translation/pull/230)), History multi-select ([#231](https://github.com/fmadore/Live-translation/pull/231)), and the fixes of the
  [16 November app review](docs/app-review-2026-11-16.md)
  ([#227](https://github.com/fmadore/Live-translation/pull/227)).
  [Release body](docs/release-1.15.0.md).
- **1.14.0** (13 November 2026; live in the Store, read 17 November 2026): DeepL as an experimental
  fourth cloud translation engine, paid DeepL API plans only
  ([#220](https://github.com/fmadore/Live-translation/pull/220)); Mistral reconnects after a
  transcription timeout (code 3804); every overlay row shows a line when both sources share a
  shallow strip ([#221](https://github.com/fmadore/Live-translation/pull/221)).
  [Release body](docs/release-1.14.0.md).
- **1.13.1** (11 November 2026; live in the Store, read 13 November 2026, replaced by 1.14.0; in Mac App Review): the fixes from the Mac app's
  first run on a real Mac: the overlay over full-screen apps, Stop while System Audio Recording
  is unanswered, a refused permission flagged, plainer capture messages on both systems, and
  the Mac App Store screenshots
  ([#218](https://github.com/fmadore/Live-translation/pull/218)).
  [Release body](docs/release-1.13.1.md).
- **1.13.0** (10 November 2026; published on GitHub, never submitted to the Store): the Mac app for Apple silicon
  ([#202](https://github.com/fmadore/Live-translation/pull/202)); Whisper on the graphics
  processor, speech detection, loop and credit filters and Large v3 Turbo
  ([#208](https://github.com/fmadore/Live-translation/pull/208)); names and terms for Gemini
  Transcribe and Whisper; the question before audio first goes to a cloud provider; the switch
  that leaves out the call heard by the room microphone
  ([#212](https://github.com/fmadore/Live-translation/pull/212)); and the fixes of the
  [10 November app review](docs/app-review-2026-11-10.md)
  ([#213](https://github.com/fmadore/Live-translation/pull/213)).
  [Release body](docs/release-1.13.0.md).
- **1.12.0** (27 October 2026; live in the Store, reported 10 November 2026, replaced by 1.13.1): captions in Zoom, one caption
  language in a Zoom meeting's own caption bar
  ([#189](https://github.com/fmadore/Live-translation/pull/189)); no flashes or layout shifts in
  setup and the transcript ([#188](https://github.com/fmadore/Live-translation/pull/188)); and a
  pre-flight that says why Start waits for an application.
  [Release body](docs/release-1.12.0.md).
- **1.11.0** (26 October 2026; accepted in the Store, reported 26 October 2026, replaced by 1.12.0): an optional Buy Me a Coffee link that unlocks
  nothing, and no empty band at the bottom of the operator window
  ([#182](https://github.com/fmadore/Live-translation/pull/182)).
  [Release body](docs/release-1.11.0.md).
- **1.10.0** (26 October 2026; live in the Store the same day, replaced by 1.11.0): batches 4–6 of the
  [22 October app review](docs/app-review-2026-10-22.md)
  ([#171](https://github.com/fmadore/Live-translation/pull/171)), no process handles outside
  One application capture ([#177](https://github.com/fmadore/Live-translation/pull/177)) and
  move mode left on Alt+F4 ([#179](https://github.com/fmadore/Live-translation/pull/179)).
  [Release body](docs/release-1.10.0.md).
- **1.9.0** (22 October 2026; live in the Store from 25 October 2026, replaced by 1.10.0): a light theme that follows
  Windows' app mode ([#159](https://github.com/fmadore/Live-translation/pull/159)), and batches
  1–3 of the [22 October app review](docs/app-review-2026-10-22.md)
  ([#160](https://github.com/fmadore/Live-translation/pull/160),
  [#162](https://github.com/fmadore/Live-translation/pull/162)).
  [Release body](docs/release-1.9.0.md).
- **1.8.0** (21 October 2026; live in the Store, confirmed 21 October 2026): a Transcript tab for reading
  and copying the transcript during a session
  ([#155](https://github.com/fmadore/Live-translation/pull/155)); Mistral subtitles on Voxtral
  Realtime 3, with lines closed at the speaker's turn and a names-and-terms list
  ([#156](https://github.com/fmadore/Live-translation/pull/156)).
  [Release body](docs/release-1.8.0.md).
- **1.7.1** (20 October 2026; live in the Store, confirmed 21 October 2026): 1.7.0's app code
  with unplated taskbar icon sizes and a resource index in the package, so the taskbar and Start
  no longer draw the icon on an accent-coloured plate. [Release body](docs/release-1.7.1.md).
- **1.7.0** (20 October 2026, GitHub only; superseded in the Store by 1.7.1): the six batches
  of the [6 October app review](docs/app-review-2026-10-06.md)
  ([#116](https://github.com/fmadore/Live-translation/pull/116)–[#121](https://github.com/fmadore/Live-translation/pull/121)),
  with offline Whisper translation into English (F1) and an overlay that reopens where it was
  placed (F2); Mistral reconnects after error 3803
  ([#122](https://github.com/fmadore/Live-translation/pull/122)); overlay recovery when a
  display is disconnected ([#139](https://github.com/fmadore/Live-translation/pull/139));
  SvelteKit 3 ([#138](https://github.com/fmadore/Live-translation/pull/138)).
  [Release body](docs/release-1.7.0.md).
- **1.6.1** (6 October 2026, Store): the wave-to-words icon
  ([#111](https://github.com/fmadore/Live-translation/pull/111)) and the 5 October design
  review ([#112](https://github.com/fmadore/Live-translation/pull/112)).
  [Release body](docs/release-1.6.1.md).
- **1.6.0** (4 October 2026, Store): local Whisper transcription
  ([#99](https://github.com/fmadore/Live-translation/pull/99)), suggested by @valentinrabot in
  [#98](https://github.com/fmadore/Live-translation/issues/98); two translation targets,
  original speech in exports and optionally in the overlay, and Pause/Resume (#90); an
  editable filler-word list (#89 / #85); review batches 3–4 (#87/#88), lighter history and
  caption updates, improved Gemini reconnection. [Release body](docs/release-1.6.0.md).
- **1.5.1** (23 September 2026, Store): batches 1–2 of the
  [22 September app review](docs/app-review-2026-09-22.md)
  ([#86](https://github.com/fmadore/Live-translation/pull/86)). [Release body](docs/release-1.5.1.md).
- **1.5.0** (22 September 2026): searchable caption-language selector with favourites (#78):
  78 Gemini and 13 OpenAI targets, including German
  ([#56](https://github.com/fmadore/Live-translation/issues/56)).
  [Release body](docs/release-1.5.0.md).
- **1.4.2** (21 September 2026): a persistent Start/Stop bar below the app header.
- **1.4.1** (20 September 2026): the [operator UI audit](docs/ui-audit-implementation.md) —
  tabbed Settings, profile picker, history browser, presets and swatches, localized tray labels
  and date fields.
- **1.4.0** (19 September 2026): [meeting profiles, reading controls](docs/usability.md),
  history titles and search, live input status, keyboard shortcuts and Gemini subtitle
  corrections.
- **1.3.0** (19 September 2026): opt-in [transcript history](docs/transcript-history.md) (#81),
  Stable reading, the overlay filler-word filter and the German interface.
- **1.2.3–1.2.4:** native Save As with SRT/VTT export (#26), application audio capture (#27)
  and the responsive caption layout (#77).
- **1.2.1–1.2.2:** device lifecycle and output selection (#28), Jump to latest, shorter
  transcript paragraphs, per-source handling of fatal provider errors and atomic recovery
  snapshots.
- **1.2.0:** the French interface (#23); operator-chosen caption typeface, colours and width
  ([#54](https://github.com/fmadore/Live-translation/issues/54),
  [#55](https://github.com/fmadore/Live-translation/issues/55)) with a composite contrast
  readout; a settings panel; the accessibility pass, including Windows text scaling (#24);
  caption timestamps; and separate operator and overlay capabilities
  ([#31](https://github.com/fmadore/Live-translation/issues/31)).
- **1.1.0** (27 August 2026, the first Store update): Gemini Transcribe Live as a second
  subtitle engine; the transcript as a document with an optional recovery spool
  ([#25](https://github.com/fmadore/Live-translation/issues/25)); a system tray with safe
  close and quit (#22); a truthful audio preflight
  ([#20](https://github.com/fmadore/Live-translation/issues/20)); F2 no longer promises a
  mid-session direction flip ([#21](https://github.com/fmadore/Live-translation/issues/21));
  no Tauri IPC calls in browser previews
  ([#29](https://github.com/fmadore/Live-translation/issues/29)).
- **1.0.5** (first Store certification): MSIX packaging, the privacy policy and a keyless
  default path. Store policy 10.8.3 bars individual accounts from requiring API keys for primary
  functionality, and policy 10.3 requires certification to be able to test the app. On-device
  recognizers failed on unconfigured review hardware, so 1.0.5 replaced them with a
  deterministic bundled demonstration and became native x64 and ARM64. The lesson stands for
  the next attempt: a keyless path that depends on the reviewer's hardware, language packs or
  privacy settings is not a keyless path. macOS support was dropped then; it returned for Apple
  silicon in [#195](https://github.com/fmadore/Live-translation/issues/195), for 1.13.0. The
  Linux CI lane is a compile check only. See [Microsoft Store submission](docs/microsoft-store.md).
- **0.4.0** (August 2026): Mistral Voxtral subtitles, plain-text and Markdown export, current
  provider contracts, a serialized start/stop lifecycle, bounded audio channels, frontend
  tests, Windows and Linux Rust CI with npm/RustSec audits.
- **0.3.0:** fixes from the July and August 2026 reviews — per-origin status and captions,
  capture-error reporting, a shared realtime session runner with backoff reset and fail-fast
  handshakes, stale audio dropped before reconnecting, async commands, overlay move mode and
  the first CI workflow.
