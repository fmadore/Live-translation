# Roadmap

GitHub milestones are the source of truth for active work. This file holds the current status,
the open work and a short record of what each release shipped; the
[release notes](docs/release-notes.md), the [Store handoffs](docs/store-updates.md) and git
history keep the detail.

## Current status — 2.8.1 prepared for release

**2.8.1** is prepared on 31 December 2026 ([release notes](docs/release-2.8.1.md)): notarises and
staples the outer macOS `.dmg` ([#440](https://github.com/fmadore/Live-translation/issues/440)),
anchors default overlay placement to the monitor work area, transfers keyboard focus straight to the
overlay in **Move overlay**, drops the Windows ARM64-only Hexagon NPU wording on macOS and Linux,
silences Cohere's `-1` language-id log ([#441](https://github.com/fmadore/Live-translation/issues/441)),
scrubs the Linux AppImage environment for host tools, and pulls in the `zbus` / `zvariant` /
`minimatch` security updates ([#439](https://github.com/fmadore/Live-translation/pull/439)).

**2.8.0** was published on GitHub on 29 December 2026 ([release notes](docs/release-2.8.0.md)), mostly for Linux:
the captions and the two global keys on a Wayland desktop
([#314](https://github.com/fmadore/Live-translation/issues/314)) and one application's audio
([#392](https://github.com/fmadore/Live-translation/issues/392)). On every system, the silence
filter of Whisper Tiny, Base and Small now also acts on a language that was chosen
([#415](https://github.com/fmadore/Live-translation/issues/415)). Both Stores
still have 2.7.0 in review, and Microsoft's takes one submission at a time.

**2.7.0** was published on GitHub on 28 December 2026 and submitted to both Stores the same day
([release notes](docs/release-2.7.0.md)). It carries the
[23 December review](docs/app-review-2026-12-23.md) fixes, offline recording transcription, Word
export, captions on a second display, live early words for Whisper and Cohere, **Test this
computer**, Snapdragon core-parking / EcoQoS fixes (#434), and the Qualcomm Hexagon NPU helper for
Windows ARM64 (#435, verified under MSIX package identity on a Snapdragon X Elite with `v2.7.0-rc4`:
7.9× faster than CPU on Base, live early words, CPU fallback toggle, offline FR→EN translation, and
clean helper exit). Other Windows, Mac and live provider checks remain in
[Open verification](#open-verification).

Which version each Store has is in [Releases](docs/release-notes.md#published-releases), and what each
earlier version brought is under [Shipped](#shipped).

Store copy leads with offline captions and optional cloud translation; the scripted demo stays
available as a setup-free display check. Fresh installs select Whisper with Base and automatic
detection, while upgrades preserve saved setups.

The public site, <https://live-translation.frederickmadore.com/>, has a home page in English, French
and German ([#252](https://github.com/fmadore/Live-translation/issues/252)); the user guides and the
privacy policy, in English, share its look, with a link to each section and a contents list, and
every page credits the developer. What the guides say of Windows and of a Mac is still to be
followed on one ([Open verification](#open-verification)).

## Open verification

The code for these has landed; what remains is evidence from Windows hardware, an installed
package or a native speaker, kept distinct from unit and fixture tests. The
[2.6.0 handoff](docs/store-updates.md#release-260-handoff) lists what to try first.

- **2.8.0, on Linux:** on a real KDE Plasma and a real GNOME under Wayland, where the app now runs
  under XWayland: the captions in front of full-screen slides, clicks through them at launch, after
  **Lock into place**, and hidden and shown again, and all that at a fractional scale; and clicks in move
  mode, which one user saw fall through (#314). There too, the two global keys, and on another desktop the
  commands that stand in for them.
  [Virtual screens](docs/linux.md#under-a-wayland-compositor) are done.
  One application captured while another plays, paused and played again, then closed (#392): Firefox, a
  Flatpak and a Snap. [Virtual outputs](docs/linux.md#one-application) are done, with Chromium.
- **2.8.0, on every system:** Whisper with a chosen language in a room where people talk in the
  background (#415), on a graphics card too. CI has it decode silence on a Mac's, and through the Vulkan
  helper on a software renderer.
- **2.7.0:**
  - *On Windows:* captions hidden and shown again over slides in full screen, which have to go on
    answering their keys; a chosen output unplugged during a session, and one that is unplugged at Start; the
    buttons that open the system's settings; F5 during a session; quitting and signing out with history
    on; a recording from a phone, one from Zoom and a two-hour one; its Word file opened in Word, in one
    language and in two; captions on a second display, with another scaling than the first, unplugged and
    plugged in again ([what to check](docs/release-checks.md)).
  - *On Windows, a Snapdragon and an Intel or AMD PC:* **Test this computer** on an Intel/AMD PC
    and on battery, offline words as they are spoken with two live sources, and offline captions
    during a real Teams or Zoom call (on Snapdragon X Elite, `v2.7.0-rc4` MSIX already verified
    `whisper-npu.exe` and `npu-runtime/` under package identity, dual GGML+NPU download, live
    early words, offline FR→EN translation, CPU fallback toggle, and **Test this computer** at 7.9×
    NPU speedup and 3 optimal CPU threads).
  - *On a Mac:* the same, with the sandboxed build for the file dialog; one application captured while
    others start and stop playing; two sources with Whisper on Metal, and their memory; the window
    loaded again during a session; the rows of the first caption after launch, and those of *Stable
    reading* after some minutes.
  - *On Linux:* a session longer than ten minutes on a real sound card and over Bluetooth, with a headset
    plugged in and the default output changed during it; the overlay over full-screen slides on KDE
    Plasma, GNOME and MATE; the `.rpm` on openSUSE.
  - *With a key:* DeepL's glossary, spoken terms and six new languages; what Google and Alibaba bill
    against the running cost; how soon each engine finishes a line when Windows' system audio goes
    quiet.
- **On Windows, in an installed build:** a Bluetooth headset connected during a session (#372), a USB
  microphone and a projector unplugged during one; an application closed just before Start; the window
  on a small display or at 150 % scaling; a first launch whose overlay opens along the bottom; a CSV
  list of names saved by Excel; the system-wide keys over full-screen PowerPoint; four caption rows on
  a projector; the spending guard's pause on an idle cloud session; the new-version question of an EXE
  or MSI copy, which a Store copy never asks.
- **On a Mac:** Quit in the Dock and a log-out with unsaved lines; the application menu in French or
  German; AirPods connected during a session; the system-wide keys in the App Store build; a source
  that goes on with Whisper after its cloud engine stopped.
- **With a provider's key:** an engine that stops during a session (a spent quota or a revoked key) and
  the click that goes on offline; an outage longer than 30 seconds; the first words after Start, with
  each engine; OpenAI subtitles past 60 minutes, what they cost on a paid key, and after a few silent
  minutes; Mistral paused in a quiet room (#370); Gemini subtitles in a real room; a second caption
  language with Qwen; Stop in the middle of a sentence with Gemini translation.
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
- **Gemini Transcribe Live 1 and long lists:** a live session in the app on
  `gemini-transcribe-live-1` (its probes ran on 11 December 2026), one with a list of several
  hundred names, and whether Mistral, OpenAI and Qwen take more than 100
  ([guide](docs/names-and-terms.md)).
- **Cohere Transcribe 2 and Qwen:** Cohere on real Windows hardware, and a Qwen session in a
  release build and on a Mac.
- **Cloud caption languages** ([#78](https://github.com/fmadore/Live-translation/issues/78)):
  live endpoint and speech acceptance ([language coverage](docs/language-coverage.md)).
- **Accessibility and tray** ([#24](https://github.com/fmadore/Live-translation/issues/24),
  [#22](https://github.com/fmadore/Live-translation/issues/22)): the Narrator, contrast-theme
  and text-scaling walks in the [accessibility checks](docs/accessibility-checks.md#release-checklist-manual-on-windows),
  and keyboard and Narrator operation of the tray menu. Text scaling at the 980 × 660 minimum
  has been verified only in a browser preview at a forced factor, not with the Windows slider.
- **French and German Store listings** (French:
  [#23](https://github.com/fmadore/Live-translation/issues/23)): both languages to add to the Mac
  App Store, which shows English only, and a native-speaker review of the catalog and Store copy ([localization](docs/localization.md)).
- **Audio** ([#27](https://github.com/fmadore/Live-translation/issues/27),
  [#28](https://github.com/fmadore/Live-translation/issues/28)): the application isolation
  matrix and the [hardware matrix](docs/audio-device-testing.md) — Teams/Zoom, browser child
  processes, device changes, sleep/wake and mixed-DPI displays. System capture was tested on
  ARM64 hardware with wasapi 0.27, not yet with 0.28, and not on x64; a 24-bit microphone has
  not been tried.
- **Export and responsive captions** ([#26](https://github.com/fmadore/Live-translation/issues/26),
  [#77](https://github.com/fmadore/Live-translation/issues/77)): the remaining
  [export checks](docs/release-checks.md#transcript-export); user feedback, packaged Windows checks and
  fresh screenshots for the [caption layout](docs/caption-layout.md), including the overlay's restore
  across launches with a 150% laptop and a 100% projector and its recovery when a display is
  unplugged mid-session.
- **Next test session: guides on the site.** The guides the site links to now hold steps for users, with
  [installing](docs/installing.md) and [troubleshooting](docs/troubleshooting.md) beside them, and the
  developers' notes and checks are on pages of their own. What they say of Windows and of a Mac was
  written without one: the next hands-on session in the installed app is the occasion to follow each
  guide step by step, correct it and retake its pictures.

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

### The 23 December review

[It](docs/app-review-2026-12-23.md) is done but for these:

- **To decide:** whether to delete six old draft releases (H8).
- **On a Mac,** system audio stays on the output it started on when the default one changes
  ([#386](https://github.com/fmadore/Live-translation/issues/386)); Windows and Linux follow it.

### The 21 December review

A review of v2.5.0 and the refactoring roadmap it led to, shipping in 2.6.0 but for one item that needs
a Mac with two displays: [21 December app
review](docs/app-review-2026-12-21.md), with [what is left to
try](docs/app-review-2026-12-21.md#left-to-try) on a Mac, on Windows and with provider keys.

### Linux beta

- **Linux beta, attached to each release from 1.18.2** ([Linux notes](docs/linux.md);
  1.18.1 was tagged before the Linux jobs were added to the release workflow):
  system audio from the chosen output's PulseAudio or PipeWire monitor, microphones through the same server, device changes,
  export through the desktop portal, links through `xdg-open`, the overlay kept out of the
  keyboard while click-through, wording for any desktop in all three languages, and `.deb`,
  `.rpm` and AppImage bundles built and started by a Linux test build workflow, which also
  bundles the Whisper Vulkan helper. `release.yml` attaches the three packages to each release,
  and they get the optional new-version notice. Since 2.8.0, one application's audio
  through the sound server ([#392](https://github.com/fmadore/Live-translation/issues/392)), and on a
  Wayland desktop the captions in front, through XWayland, and the two global keys, through the desktop
  ([#314](https://github.com/fmadore/Live-translation/issues/314)). Still to do:
  a run on real hardware (X11 and Wayland). A channel that updates the app
  itself was dropped ([#315](https://github.com/fmadore/Live-translation/issues/315): Flathub refuses
  AI-written manifests).

### The 20 November audit

A whole-repository audit of v1.15.0 (`cd0289b`) was checked finding by finding against the code
on 20 November 2026. Its fixes shipped in 1.16.0. Since then, on main: the release workflow builds
the Whisper Vulkan helper once per architecture, in a `vulkan-helper` job whose artefact `build`
and both `msix` packages take ([#245](https://github.com/fmadore/Live-translation/issues/245); its first tag run, for
1.17.0, passed). Of [#246](https://github.com/fmadore/Live-translation/issues/246), one item is left on purpose: the
`ProcessGuard` check in the Windows loopback, which is cheap where it is. Both sources now decode
with one `WhisperState`, which takes 170 to 400 MB less with two of them on a Mac or without a usable
graphics processor. No structural change is needed; what it found is filed in the milestone
[1.16 — Audit fixes](https://github.com/fmadore/Live-translation/milestone/4), each issue with
its files, the fix and its acceptance criteria. All are closed. The order was:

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
  was withdrawn after twelve days in App Review, and 1.16.0 (build 9) was submitted on 23 November 2026 and **accepted on 21 December 2026** ([Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754)); **2.4.0 (build 30)** was submitted the same day as the first Mac App Store update and is live since 22 December 2026. First run on a real Mac (an M2 Mac mini on macOS 26, direct and sandboxed builds) on
  10–11 November 2026, whose fixes shipped in 1.13.1
  ([macOS notes](docs/macos.md#first-run-1011-november-2026)). The paid trial proposed in the issue was dropped: the Mac version is
  free, with an optional StoreKit 2 tip jar ([#203](https://github.com/fmadore/Live-translation/issues/203))
  shipped in 2.5.0, checked on TestFlight, and still to be reviewed by Apple.

- **DeepL Voice as a fourth cloud translation engine** (merged in
  [#220](https://github.com/fmadore/Live-translation/pull/220), in 1.14.0, marked experimental
  until a live session has run): DeepL's
  realtime Voice API transcribes and translates in one stream, into 48 caption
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
  ([Whisper notes](docs/local-engines.md#names-and-terms)).

- **Whisper's speech detection, graphics processor and Turbo:** Silero's voice-activity model,
  bundled, skips windows without speech; loops and subtitle credits are cut from captions;
  Whisper runs on the graphics processor through Metal on a Mac and a Vulkan helper on Windows,
  falling back to the processor; Large v3 Turbo is offered for subtitles
  ([Whisper notes](docs/local-engines.md#speech-detection)). Speeds on real graphics
  processors are still to be measured.
  Gemini and Qwen translation take the names-and-terms list too; OpenAI translation does not, and
  DeepL follows a glossary kept in the operator's account instead.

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
- The other feature candidates of the
  [6 October review](docs/app-review-2026-10-06.md#6-feature-candidates), beyond #12 (its F3):
  an OBS mode (F4; [#393](https://github.com/fmadore/Live-translation/issues/393)), only if livestreaming needs it; small provider adoptions (F6; [#249](https://github.com/fmadore/Live-translation/issues/249)); and an opt-in
  transcript polish after the session (F7). Per-origin labels (F5) already show on the overlay
  whenever both sources are on screen; captions on attendees' phones over the LAN (F4) and local
  text translation (F8) were set aside in the
  [#187](https://github.com/fmadore/Live-translation/issues/187) triage.
- Whisper on a Snapdragon's neural processor (NPU): shipped in 2.7.0 (`src-tauri/whisper-npu`,
  dynamic ONNX Runtime 1.30.0 + Qualcomm QNN 2.7.0, bundled in the Windows ARM64 Microsoft Store
  package; see [Hexagon NPU](docs/local-engines.md#hexagon-npu)). Verified end to end under MSIX
  package identity on a Snapdragon X Elite (`v2.7.0-rc4`: 7.9× faster than CPU on Base, 4 min/hr
  recording speed, live early words, CPU fallback, FR→EN translation, clean exit).
- Streaming local recognition ([#391](https://github.com/fmadore/Live-translation/issues/391)): from
  2.7.0 a model on the computer reads what is being said every second or two, and shows it before its
  window is over ([how](docs/local-engines.md#words-before-a-window-is-over)). A model made for it would
  need less work and fewer corrections. NVIDIA's cache-aware streaming models (Nemotron Speech Streaming,
  English; Nemotron 3.5 ASR Streaming, 15 languages with detection) and Parakeet TDT v3 (25 languages) run
  through sherpa-onnx in OpenWhispr. Lessons from their Windows packaging:
  rename the bundled ONNX Runtime and rewrite its importers, because Windows 11 ships an older
  `onnxruntime.dll` in System32 that some loader configurations pick first; and use sherpa's
  `-no-tts` archives, whose TTS builds link espeak-ng (GPL-3.0). whisper.cpp 1.9.0 added
  Parakeet support upstream, which would avoid a second inference runtime, but whisper-rs 0.16
  still vendors 1.8.3 and has no binding for it (checked 20 November 2026). transcribe.cpp,
  which now runs Cohere Transcribe in its own helper, also runs Nemotron's streaming models and
  Parakeet: the trial measured Nemotron 3.5 ASR Streaming's words on screen within a second at
  Whisper Small's accuracy on clean speech
  ([`experiments/cohere-transcribe`](experiments/cohere-transcribe/README.md)), so a live line from the
  same helper is the likely next step where the previews are not enough. Research only.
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
  `gpt-live-transcribe` ([#251](https://github.com/fmadore/Live-translation/issues/251)) shipped in
  1.16.0 as a subtitle engine ([notes](docs/openai-transcribe-api.md)).
- A billable provider smoke workflow: an explicitly manual run of live credentials against a
  golden audio fixture. It is intentionally not automatic because it costs money and CI secrets
  are not available to forked pull requests.

## Shipped

- **2.6.0** (22 December 2026; in the Mac App Store since 23 December): the
  [21 December review](docs/app-review-2026-12-21.md): a clearer window, dictation and reconnection
  that keep their words, Mistral subtitles on Voxtral Realtime 3.1, the overlay's two languages grouped by
  speaker, and new screenshots for both Stores in three languages
  ([#409](https://github.com/fmadore/Live-translation/pull/409), [#410](https://github.com/fmadore/Live-translation/pull/410),
  [#411](https://github.com/fmadore/Live-translation/pull/411), [#412](https://github.com/fmadore/Live-translation/pull/412)).
  [Release body](docs/release-2.6.0.md).
- **2.5.0** (21 December 2026; on GitHub): the optional tip jar of the Mac App Store build
  ([#406](https://github.com/fmadore/Live-translation/pull/406)), the export-format menu styled like its neighbours, and a hint when macOS
  holds back the System Audio Recording question ([#407](https://github.com/fmadore/Live-translation/pull/407)).
  [Release body](docs/release-2.5.0.md).
- **2.4.0** (21 December 2026; live in the Microsoft Store by 22 December and in the Mac App Store
  since 22 December): quick dictation to the clipboard ([#404](https://github.com/fmadore/Live-translation/pull/404)) and Homebrew cask
  updates on release ([#400](https://github.com/fmadore/Live-translation/pull/400)). [Release body](docs/release-2.4.0.md).
- **2.3.2** (18 December 2026; on GitHub): recovery banners for lost apps, outputs and microphones,
  and echo kept out of Zoom captions ([#394](https://github.com/fmadore/Live-translation/pull/394), [#397](https://github.com/fmadore/Live-translation/pull/397),
  [#398](https://github.com/fmadore/Live-translation/pull/398)). [Release body](docs/release-2.3.2.md).
- **2.3.1** (15 December 2026; on GitHub): the fixes from the audit of 2.3.0
  ([#380](https://github.com/fmadore/Live-translation/pull/380)). [Release body](docs/release-2.3.1.md).
- **2.3.0** (14 December 2026; in the Microsoft Store until 2.4.0): resumable model downloads, a
  local model kept ready between sessions, the computer kept awake during a session, and recovery
  from Bluetooth and default-device changes on Windows ([#365](https://github.com/fmadore/Live-translation/pull/365),
  [#366](https://github.com/fmadore/Live-translation/pull/366)). [Release body](docs/release-2.3.0.md).
- **2.2.0** (11 December 2026): a reordered setup, saved overlay positions, names and terms for
  Gemini translation, and pauses found on the computer for Gemini subtitles
  ([#281](https://github.com/fmadore/Live-translation/issues/281)). [Release body](docs/release-2.2.0.md).
- **2.1.1** (11 December 2026; went to the Store inside 2.2.0): cloud sessions on quiet audio and
  long meetings ([#349](https://github.com/fmadore/Live-translation/pull/349), [#350](https://github.com/fmadore/Live-translation/pull/350)). [Release body](docs/release-2.1.1.md).
- **2.1.0** (11 December 2026): names and terms up to 1,000 entries, with import and export, and
  Gemini subtitles on `gemini-transcribe-live-1`. [Release body](docs/release-2.1.0.md).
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
