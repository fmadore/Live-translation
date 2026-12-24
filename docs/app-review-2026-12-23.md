# App review — 23 December 2026

Scope: a full audit of `main` at `b043c0a` (2.6.0 and [#414](https://github.com/fmadore/Live-translation/pull/414)):
defects, speed, visual design, refactoring, new features and the open GitHub issues. Items that the
[21 December](app-review-2026-12-21.md) and earlier reviews fixed or declined are not repeated.

**Status:** each item below carries its own. All are done on `claude/elegant-dirac-ujjze1` except H8,
which is the owner's to do, and F9, found while the rest was being done. *Done* means
changed, with tests, on Linux. The tests for Windows were also built and run in Wine: 812 of 814 pass, and
the other two call functions that Wine does not have. What nobody has tried on Windows, on a Mac or with a
key is in the roadmap's
[Open verification](https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md#open-verification).
The findings are kept as they were written before the work.

**How it was done:** five reviewers read the cloud engines, the audio and local engines, the desktop
shell, the interface logic, and the delivery and documentation. The orchestrating pass rechecked
their findings in the source, and the main ones by running them. It staged 26 states of the operator
window and nine of the overlay in Chromium, measured contrast from the pixels, and ran the real Linux
app on virtual screens. *Reproduced* means seen in a run; *read* means followed in the code only.

**Checked, all passing** (Linux): formatting, Clippy and 737 Rust tests; the helpers' tests; 1,360
interface tests; lint, `knip`, the language check and the build.

**Not checked:** nothing ran on Windows or on a Mac, and no provider was called. The Whisper Vulkan
helper was not built, for lack of its SDK. The style suite is made for Edge: in Chromium, 28 of its
206 checks differ by a fraction of a pixel or a default colour, and none is a real change.

## Summary

The structure is sound and needs no rewrite. What matters most:

1. **Reloading the window during a session** loses the transcript so far and the Stop button, while
   the session, and its cost, go on. A right-click offers it (A1).
2. ***Get a key* opens nothing**, on any system: the first step with every cloud engine (G1).
3. **On Linux, system audio stops by itself after about three minutes** (F1), and on KDE the captions
   go behind a full-screen presentation (B2).
4. **Captions fade out over a white slide**, while the setting beside them says they are readable
   (B1). One line fixes it.
5. **Offline Whisper is not offered** when a cloud engine fails, if the app opened on that engine (A2).
6. **The Gemini cost meter may show 1% of the real cost** (E1). One session with a key would tell.
7. **Two decorative animations** use most of the interface's processor time, even while paused (D1).

The code behind all seven is the same in the released 2.6.0. A4 and G6 came with #414 and are not in a
release yet.

## Order of work

1. **Before the next release**, all small: A1, G1, F1, A4, G6, A2, B1.
2. **One live session with a Gemini key:** E1.
3. **What people are told:** I1, G2, I2, I4.
4. **Captions that are late, merged or misfiled:** E2, E3, E4, A3, A5, F2.
5. **Delivery:** H1, H2, H4.
6. **The window:** D1, C1, C2, C3, C12, then the rest of C.
7. **Linux:** B2, with [#314](https://github.com/fmadore/Live-translation/issues/314).
8. **Refactoring** with the fixes it serves: J1 with A3 and A5, J3 with E2.
9. **Features** as wished, K1 to K4 first.

Sizes: S is under half a day, M a day or two, L more.

## A. Sessions, transcript and dictation

| ID | Finding | Severity | Size | Where | Status |
| --- | --- | --- | --- | --- | --- |
| A1 | Reloading the operator window during a session loses the transcript so far and the Stop button, while the session goes on: the overlay keeps captioning and a paid engine keeps billing. Only History or the recovery copy would keep the lines, and both are off by default. The window's own right-click menu offers *Reload*, and on Windows the F5 and Ctrl+R keys do the same (F5 also starts a PowerPoint show). No command lets the window ask whether a session is running. Reproduced in the real Linux app through the menu; the keys were read in Tauri's source. Blocking the menu outside text fields worked when tried; Windows also needs `browserAcceleratorKeys: false`. | High | S to prevent, M to recover | `tauri.conf.json`, `command_names.rs`, `+page.svelte` | Done: the menu's *Reload* and those keys are off, and a window that is loaded again finds the session, with Stop, the clock and new captions. Earlier lines come back only from the recovery copy. |
| A2 | Offline Whisper is not offered when a cloud engine fails, if the window opened on that engine: the installed models are listed only while a local engine is chosen. The session ends instead of waiting for an answer, although the [guide](local-whisper.md) promises the offer. Reproduced, and gone once the list is read at launch. | High | S | `whisperDownload.ts`, `PreflightChecklist.svelte:52`, `sourceFallback.svelte.ts` | Done |
| A3 | A microphone unplugged in the middle of a sentence: the core reports the failure first and sends the end of the sentence up to 4 s later. The window has closed the record by then, so the sentence is written twice, in exports too. *Start* or *Dictate* pressed in those seconds puts the old line into the new run, or on the clipboard. Reproduced. | Medium | S–M | `sessionStatus.ts:266`, `transcriptLog.ts`, `session/capture.rs:65` | Done, with J1 |
| A4 | Quitting during a dictation in which nothing was heard empties the clipboard: whatever had been copied before is lost. Since #414. Reproduced. | Medium | S | `dictationController.svelte.ts:184` | Done |
| A5 | The spending guard counts time spent connecting as silence. A session started 25 minutes after the last one is paused before it connects; a *Resume* can be undone while it connects; and a dictation can be paused with no button left to resume it. The guard is off by default. Reproduced. | Medium | S | `spendingGuard.ts:51`, `sessionStatus.ts:310` | Done |
| A6 | Marker times count from the press of *Start*, caption times from the end of the model's loading. With local Whisper a marker therefore lands seconds late, and in the wrong place in a WebVTT file. Reproduced with an 8 s load. | Low | S | `AddMarker.svelte:57`, `session/mod.rs:366` | Done |
| A7 | Dictated text that the clipboard refused disappears if the next dictation does not start. A test expects this, so it may be deliberate. Reproduced. | Low | S | `dictationController.svelte.ts:95` | Done: it is kept until it is copied, and the panel says so |
| A8 | A key saved before the keychain's first answer arrives is shown as missing. Rare; reproduced with a forced delay. | Low | S | `ApiKeyPanel.svelte:117` | Done |

## B. Captions on the overlay

| ID | Finding | Severity | Size | Where | Status |
| --- | --- | --- | --- | --- | --- |
| B1 | Over a white slide, the upper rows of captions fade out and the slide's text shows through. The backing is strongest at the bottom, so with the default settings the top row of one speaker measures 5.0:1 against what surrounds the letters, two sources 4.0:1, four rows 3.2:1, and names and languages 2.4 to 3.4:1. The setting beside it says "Contrast 5.7:1" and "Readable over a bright slide and a dark one", and still passes with the backing at 0: the calculation treats the soft shadow as solid, and the middle of the gradient as the worst case. *High contrast* has the same gradient. *Stable reading* does not, and stays above 9.9:1. | High | S | `overlay/+page.svelte:439`, `captionColour.ts`, `appearance.ts`, [accessibility](accessibility.md) | Done, with a test that reads the pixels |
| B2 | Linux: on KDE Plasma the captions go behind a full-screen presentation as soon as it has the focus. X11 lets a window manager put a focused full-screen window above "always on top", and KDE's (KWin 5.27) does, as do Openbox and Metacity. Xfce keeps the captions in front, and so did GNOME in the [7 December run](linux.md#run-on-7-december-2026). Reproduced with the real app. On KDE, a window outside the manager's control stayed in front; Move mode would need the present kind. | High on KDE | M | `overlay.rs:110` | Done under X11. Under Wayland it stays with [#314](https://github.com/fmadore/Live-translation/issues/314) |
| B3 | *Lock into place* is cut off when the overlay is narrower than about 784 px or lower than about 107 px, sizes it can be dragged to. Enter, Esc and *Done* in the operator window still work. | Medium | S | `OverlayMoveChrome.svelte`, `placement.rs:30` | Done |
| B4 | Found at the end: on Windows, hidden captions that are shown again take the keyboard from a slide show in full screen. The arrow keys and the clicker then do nothing until someone clicks the slides, and the system-wide key exists for just this moment. In every release since 1.6.1: from 0.37.1 on, the window library shows a window with the call that activates it, and it also wipes the "never activate" flag that the app sets beside it. Reproduced in Wine with the same library. | High | S | `overlay.rs:54`, tao | Done: the overlay is shown by the one call that leaves the keyboard alone. Tried in Wine only; its test runs on GitHub's Windows machines, on `main` and in pull requests |
| B5 | Found at the end: on Linux and on a Mac, the last row of the first caption can be cut in half until the caption goes. The overlay's font was loaded only when that caption was drawn. The caption was fitted in the narrower face that stood in, and the page waited for an event that WebKit never sends. Offline Whisper shows it most, as its lines arrive whole. Reproduced in the real Linux app; the review's pictures were taken in Chromium, which sends the event. | Medium | S | `overlay/+page.svelte:156` | Done: the font is loaded before the first caption, and a caption with letters from another file is fitted again |
| B6 | Found at the end: on Linux and on a Mac, *Stable reading* cuts through its rows as a session grows. WebKit gives each line whole pixels, 50 where the style says 50.92, and the page scrolled by the style's value. The text drifted by almost a pixel a line, up to half a row either way, so that after 30 sentences the lower half of the newest row lay outside the strip. Reproduced in the real Linux app. | High in that layout | S | `OverlayCaptionLine.svelte:90` | Done: the height of a line is measured. In the real Linux app, 129 combinations of layout, size, speakers, languages and script now show whole rows with the newest words |

The change tried for B1 is one line: full strength up to the padding above the first row, then the
fade. Every row then measures 9.6:1 or more, and it held in the real app. The calculation needs the
same correction, and a test that measures pixels.

## C. Operator window

| ID | Finding | Severity | Size | Where | Status |
| --- | --- | --- | --- | --- | --- |
| C1 | Line lengths. Live captions break after about 33 characters, because the 60-character limit is applied to the small text around them. The transcript has no limit: about 200 characters a line at 1536 px, and 330 at 2560. | Medium | S | `LiveTurns.svelte:188`, `TranscriptLog.svelte:459` | Done |
| C2 | When the only source loses its microphone, the window returns to its idle layout although the core still holds the session, and the banner says *Stop and retry session* and "any source still running". Two green buttons compete, and the message prints `(ms-settings:sound)` as text. | Medium | M | `sessionStatus.ts`, `DeviceRecoveryBanner.svelte`, `en.ts:1315` | Done: the session ends at once, so *Start* is the one green button |
| C3 | The toolbar wraps onto a second row: in German at the default size, in all three languages at the minimum width, and at 150% text. The shortcut hints hide only below 768 px, narrower than the window can be. Hiding them sooner fixes most cases. | Medium | S | `SessionControls.svelte:335` | Done |
| C4 | With two caption languages, the live view repeats the speaker for each language. The overlay has grouped them since [#411](https://github.com/fmadore/Live-translation/pull/411). | Low | S–M | `LiveTurns.svelte` | Done |
| C5 | The transcript and History show no times, except on markers. In History the original speech and its translation look alike, and the reading area is small. | Medium | M | `TranscriptLog.svelte`, `TranscriptHistory.svelte:625` | Done, with K2 |
| C6 | Wording: "Rust core" in two messages about keys, in all languages; "Base — balanced— 57 MB" lacks a space; "Swap the first two favourites before starting with F2" is hard to follow; model sizes are counted in MiB and labelled MB; the demo's lines are "Demo" in the live view and "Room" in the transcript. | Low | S | `en.ts:1061`, `WhisperModels.svelte:63`, `en.ts:123` | Done, except the sizes: Windows counts a MB the same way |
| C7 | The banner for continuing offline says the same thing on two lines, with the reason in a separate box. | Low | S | `SourceFallbackBanner.svelte` | Done |
| C8 | First run: the setup column is about 1,380 px tall, and "Download a model" is said three times, with two buttons. *Refresh devices* is a full-width button although the lists refresh by themselves. | Low | S–M | `PreflightChecklist.svelte:198`, `setup/SourceStep.svelte:188` | Done |
| C9 | Dictating with a free local engine shows a "$0.00" cost card and "Room reads: Auto". | Low | S | `LiveRail.svelte:112` | Done |
| C10 | The caption-language field has no arrow, unlike the other menus. Engine rows differ in height and typeface. | Low | S | `LanguagePicker.svelte:148`, `EngineStep.svelte` | Done |
| C11 | Settings: the Reading tab does not show what its layouts look like, and menus run the full width. | Low | M | `settings/` | Done |
| C12 | Accessibility: the *Get a key* link differs from the text around it by colour alone (1.06:1 in the light theme); the spoken name of *Hide overlay* does not contain its label, so voice control cannot find it; the *Include original speech* box is 13 px; the policy's address in the consent dialog is text, not a link. | Medium | S | `ApiKeyPanel.svelte:298`, `LiveRail.svelte:183`, `TranscriptHistory.svelte`, `ProviderConsentPrompt.svelte` | Done |
| C13 | French: two ordinary spaces inside « Système » that can break the line. | Low | S | `mac.ts:142`, `linux.ts:113` | Done |

What works well: the first-run guidance, the light theme, the colours (in 24 states, no other text
fell under its contrast target), German at 150% while running, the Zoom dialog and the website's
layout.

## D. Speed

| ID | Finding | Severity | Size | Where | Status |
| --- | --- | --- | --- | --- | --- |
| D1 | Two endless animations, the green line under the toolbar and the breathing status dot. Either one alone keeps the window redrawing 60 times a second, and both go on while paused. | Medium | S | `+page.svelte:727`, `OperatorToolbar.svelte:278` | Done |

| Processor use, as a share of one core | Today | With both still |
| --- | --- | --- |
| Interface in Chromium, running | 7% | 0.6% |
| Interface in Chromium, paused | 7% | 0.4% |
| Whole Linux app, running | 23% | 14% |
| Whole Linux app, paused | 16% | 4% |

Both runs drew in software. A computer with a graphics chip will show less here and keep that chip
awake instead. Moving in steps halves the cost; standing still removes it. The timer and the level
meter already show that a session is alive.

The rest is sound: a finished caption costs 4 to 21 ms with 2,000 to 12,000 lines logged, the overlay
1 to 3.4 ms a caption, and the app takes about 260 MB on Linux.

## E. Cloud engines

| ID | Finding | Severity | Size | Where | Status |
| --- | --- | --- | --- | --- | --- |
| E1 | The Gemini cost meter may show about 1% of the real cost, and the cost warning would then never fire. The app reads Google's token counts as running totals and bills the increase. The one published sample found, from this model's preview, shows them flat at 25 a message: an hour would read $0.03 instead of $2.21. The arithmetic is reproduced; what Google sends today is not known. No real message is kept in the tests. | High if confirmed | S | `gemini/mod.rs:31`, `billing.ts:36` | Done: Google does not say what the counts mean, so the meter goes by time alone. A session with a key would settle it |
| E2 | Windows system audio: when the other side stops talking, Windows sends nothing, and four engines hold back the last words until their next keep-alive: 10 s for Mistral and DeepL, 15 s for Qwen, 60 s for Gemini. In the test a question was cut in three and joined to its answer. Both OpenAI engines already flush after half a second. Reproduced with modelled services. | Medium | S–M | `realtime/mod.rs:398`, the four clients | Done |
| E3 | Sentences run together when the speaker pauses for only half a second. With Mistral and both OpenAI engines, 21 sentences became one line of 998 characters, so one subtitle a minute long; with pauses of 0.7 s they stayed apart. The comments and notes say this does not happen. Reproduced. | Medium | M | `realtime/turn_timer.rs`, `mistral/client.rs:281`, `openai/` | Done |
| E4 | OpenAI translation: speech already in the caption language is not captioned, and piles up as the original of the next translated sentence, which then starts as much as two minutes early. Reproduced on the app's side. | Medium | S–M | `openai/client.rs:143` | Done, except that such speech still has no caption: OpenAI sends nothing for it |
| E5 | Gemini subtitles can caption the same words twice after a stall of three seconds. Reproduced. | Low | S | `gemini/transcribe.rs:402` | Done |
| E6 | A network stall of half a second drops 400 ms of speech, and nothing records it. Reproduced. | Low | S | `realtime/socket.rs:792` | Done |
| E7 | While a new connection catches up, *Pause* waits and live audio is lost: 3.3 s in the test. It needs a slow uplink. Reproduced. | Low | S | `realtime/socket.rs:265` | Done |
| E8 | Smaller: Mistral's last full stop can become a line of its own; Qwen's own usage reports are ignored, so the meter shows $0.41 an hour for a measured $0.51; an unused branch in the OpenAI client would repeat the last line. | Low | S | `mistral/client.rs:191`, `qwen/protocol.rs:110`, `openai/client.rs:155` | Done |

## F. Audio and local engines

| ID | Finding | Severity | Size | Where | Status |
| --- | --- | --- | --- | --- | --- |
| F1 | Linux: system audio stops by itself after about three minutes, in the packages being released. Every two seconds the app checks that the output is still there, over a new connection to the sound server that is not closed. The server accepts 64, then refuses the app and every other program. Reproduced twice with CI's build of this commit and PulseAudio 16: capture first broke after 198 and 200 s, and ended after 219 and 220. An unoptimised build does not leak, so development and tests look fine. The microphone makes the same check every 5 s and should fail later; PipeWire was not tried. One shared connection cured it when tried. | High | S | `audio/devices.rs:121`, `audio/loopback/linux_impl.rs:18` | Done |
| F2 | With both sources on Whisper, one that ends leaves "Finishing the transcript…" on screen until Stop, and its *Discard* button stops the other source. Reproduced. | Medium | S–M | `whisperProgress.ts:28`, `session/mod.rs:451` | Done |
| F3 | On macOS, and wherever no graphics processor is usable, two sources hold two Whisper states where one is enough: 232 MB more with Base, 334 MB with Small, 407 MB with Turbo. The roadmap was waiting for this measurement. | Medium | S | `whisper/pipeline.rs:363`, `whisper/backend.rs:506` | Done: 206 MB in place of 374 with Base, 440 in place of 841 with Turbo |
| F4 | A device that fails after Stop is still reported, and the error can land in the next session. Reproduced. | Low | S | `audio/supervisor.rs:78`, `session/builder.rs:303` | Done |
| F5 | Windows: an unplugged output gives the general error rather than "the output was disconnected", and one unreadable output empties the whole list. Read. | Low | S | `audio/loopback/windows_impl.rs:158`, `audio/devices.rs:290` | Done |
| F6 | macOS: one failed read of the list of processes ends the capture of an application. Read. | Low | S | `audio/loopback/macos_impl.rs:115` | Done |
| F7 | A Whisper helper stuck in the graphics driver could hold Stop for ever. Suspected. | Low | S | `whisper/helper.rs:630` | Done |
| F8 | Linux, found while following a new default output: a headset or webcam plugged in during a session, on a computer that had no microphone, turns system audio into its microphone, and the engine hears the room. PulseAudio and PipeWire move a recording along with the default input unless asked not to, and cpal cannot ask. Part of what plays on a virtual output is lost as well. Reproduced on both servers. | High | S–M | `audio/capture.rs`, `audio/loopback/linux_impl.rs` | Done |
| F9 | Found at the end: with a chosen spoken language, Whisper's silence filter never acts. whisper.cpp 1.8.3 reads its no-speech probability from a decoder output that it computes only when it detects the language, so the value is what the last window left, mostly 0. On silence it then writes "you" or "Thank you.", where detection gives nothing. Speech detection keeps silence and steady noise from it, but not people talking in the background. Measured with Tiny and Base. | Low | S | `reconcile.rs:26`, whisper.cpp | Open, as [#415](https://github.com/fmadore/Live-translation/issues/415). One more decoder step after a doubtful window, 1 to 4 ms on the processor, gives the right value; it needs a try on a graphics processor, and a report to whisper.cpp |

## G. Desktop shell, keys and storage

| ID | Finding | Severity | Size | Where | Status |
| --- | --- | --- | --- | --- | --- |
| G1 | *Get a key* opens nothing, on any system: Tauri refuses new windows unless told otherwise. It is the app's only link to the page where a key is made. Reproduced with CI's Linux build, where the support link in the same window works; for Windows and macOS, read in Tauri's source. Five comments still say that a window would open. | High | S | `ApiKeyPanel.svelte:252` | Done |
| G2 | An API key set in the environment for another tool is used and billed by the released app, is shown as "Saved in" the keychain, and is used again after *Remove*. The privacy policy says that deleting a key stops all traffic. Reproduced with a dummy key; *Remove* was read. | Medium | S | `secrets.rs:210`, `privacy.md:343` | Done |
| G3 | With History on, quitting and signing out are still held back because captions "would be lost", although every line is on disk. A decision to take. Read. | Low | M | `transcriptLog.ts:72`, `lifecycle.rs:259` | Done: the app asks only for text that would be lost |
| G4 | The page's security policy refuses Tauri's main channel, so every command takes a slower way round: 1.2 s instead of 0.4 s for 10 MB. Allowing Tauri's own two local addresses opens nothing to the outside, but `AGENTS.md` fixes this rule, so it is the maintainer's choice. Reproduced. | Low | S | `tauri.conf.json:15`, `security.test.ts` | Done, at the maintainer's request: the two addresses are allowed, and nothing outside is. Measured again in the real Linux app, the gain is in long answers only: the history list takes about 90 ms in place of 150 with 20 long sessions, and 0.8 s in place of 1.4 with 200. A small command takes 0.3 to 0.8 ms more |
| G5 | Linux: an idle app is woken 20 times a second by the listener for system-wide keys, which are off by default. Measured. | Low | S | `lib.rs:235` | Done |
| G6 | When the problem log is full and cannot be renamed, it keeps growing and loses the messages. Since #414. Reproduced. | Low | S | `log_file.rs:61` | Done |
| G7 | Found while working on F8: when the app ends with a session still running, it crashes instead of stopping the session, because a timer is made outside the async runtime. That happens when the window hangs and is closed, and when Windows ends a sign-out by force. In 2.6.0 too. Reproduced. | Low | S | `lifecycle.rs:380` | Done |

## H. Delivery

| ID | Finding | Severity | Size | Where | Status |
| --- | --- | --- | --- | --- | --- |
| H1 | GitHub sometimes never gives a Mac job a machine. The job ends without a log, and a release waits until someone presses re-run: 5 of the 11 releases since 8 December. 2.6.0 went out three hours after everything else was ready. `main` is red today for the same reason, so the latest merge has not been built on a Mac. A small workflow that re-runs such a job, a limited number of times, would end this. | High | S–M | `release.yml:698` | Done |
| H2 | The Windows and Mac apps are published without ever being started; only the Linux packages are. Versions 1.17.0 to 1.18.0 shipped a Mac overlay that vanished over full-screen apps, which a start shows. | High | S for the Mac, M for Windows | `release.yml:374`, `:413`, `macos.yml:202` | Done; first used at the next tag |
| H3 | One change starts up to five macOS jobs. The builds on branches (67) and the store check on pull requests (31) found nothing in 16 days; running them on `main` and on demand would save about 100 of 318 jobs. The 10 November review kept them on purpose, without these figures. | Medium | S | `macos.yml:24`, `app-store.yml:25`, `linux.yml:22` | Done |
| H4 | The Windows build runs third-party packages with a token that can write to the repository, and uploads the installers before checking that they hold both helpers. Build without a token, check, then upload. | Medium | S–M | `release.yml:314`, `:366` | Done; first used at the next tag |
| H5 | Installing the Linux packages has no time limit: one job spent 40 minutes on it and was cut off. The model download on ARM64 has the same weakness. | Medium | S | `ci.yml:207`, `:349`, `linux.yml:68` | Done |
| H6 | The check that the Linux builds need no glibc newer than 2.35 prints the version and never fails. | Low | S | `linux.yml:164` | Done |
| H7 | Dependabot does not watch the three composite actions. | Low | S | `dependabot.yml:68` | Done |
| H8 | Six draft releases, from 1.1.0-rc.1 to 1.7.1-rc.1, are still there. | Low | S | GitHub | Open: the owner's to delete. Each was checked on 24 December: three repeat a published release and hold no file, and the three candidates were followed by their release |

## I. Documentation, website and stores

| ID | Finding | Severity | Size | Where | Status |
| --- | --- | --- | --- | --- | --- |
| I1 | Nothing says that with a free Gemini key Google may use the audio to improve its products, human reviewers included ([its terms](https://aistudio.google.com/docs/terms) exempt the EEA, Switzerland and the United Kingdom), nor that Mistral has [a setting](https://help.mistral.ai/en/articles/455207-can-i-opt-out-of-my-input-or-output-data-being-used-for-training) for the same. The policy, the home page and the consent dialog only point to the provider's terms. The same terms allow "only Paid Services when making API Clients available to users" in those countries; whether that covers an app where each user brings a key is a question for Google. | High | S | `privacy.md:337`, `index.html:1085`, `en.ts:1237` | Done |
| I2 | The release page tells Windows users about the file for the Microsoft Store, which Windows will not install, and names the EXE without a link. 519 of 1,503 downloads since 1.13.0 were such files. | Medium | S | `release-2.6.0.md:77` | Done; the text of the 2.6.0 page is ready to be put in place |
| I3 | The app is in three languages, and both stores list English only: the packages declare nothing else. To try on an installed package. | Medium | S | `AppxManifest.xml.template:34`, `Info.plist` | Done |
| I4 | The Microsoft Store copy keeps its data in the package's own folder, not where the guides say, and Windows removes it on uninstalling, History and models included. [Documented by Microsoft](https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-behind-the-scenes); to confirm on a PC. | Medium | S | `privacy.md:114`, `transcript-history.md:11`, `bug-report.yml:83` | Done, from Microsoft's documentation |
| I5 | The bug form requires a Windows version, and has no choice for Mac, Linux or Cohere. | Medium | S | `bug-report.yml:48` | Done |
| I6 | There is no page on installing (SmartScreen, Mac permissions, Linux packages) and none for when something goes wrong, while about two fifths of the user guides is material for developers. | Medium | M–L | the 11 guides | Done |
| I7 | Each release is told in 8 to 18 files. Five still say 2.6.0 is "prepared", and `store-updates.md` (158 KB) holds 169 unticked boxes from past releases. | Medium | M | `store-updates.md`, `store-listing*.md`, `docs/README.md` | Done |
| I8 | Small stale statements: the README says "Local Whisper" where the app says "On this computer", and that every push builds the Mac and Linux packages; the home page implies that Cohere uses the graphics processor; `.env.example` says Realtime 3; one Mistral link is dead; Soniox v5 ends on 1 February 2027, not 15 December 2026. | Low | S | `README.md:104`, `:192`, `index.html:671`, `.env.example:13`, `mistral-realtime-api.md:27`, `soniox-realtime-api.md:55` | Done |
| I9 | The site is in English only. 64 developer pages share one description and are open to search engines. Screenshots are PNG, two and a half times the size of WebP. Each view of the home page calls GitHub without saying so. | Low | S–M | `docs/` | Done: the home page is in three languages, the guides in English |

## J. Refactoring

One runner with thin clients, one supervisor for capture, and a page that creates and connects: this
is right, and no large refactoring is worth its risk. These are:

| ID | Change | Why | Size | Status |
| --- | --- | --- | --- | --- |
| J1 | Give each run a number that its captions, statuses and usage carry. | "Does this belong to the current run?" is answered in three places, and not at all for late captions: A3 and part of A5 come from that. | M | Done |
| J2 | Hold each engine's settings once. | They are written three times, about 100 lines. The 10 November review put this off until another engine came; DeepL and Qwen have come since. | M | Done |
| J3 | In the runner, one helper for "wait, but obey Stop and Pause", now written three times, and one small tested type for the timing of what is sent. | About 30 lines, and the ground for E2. | S–M | Done |
| J4 | Move the dictation run out of the page, and compute the running cost once. | Both can be tested only through the whole window, and #414 had to correct the cost in two places. | S–M | Done |
| J5 | Remove the stubs for "other systems", which nothing compiles since Linux became a target; one HTTP client for three; one list of fatal messages for two; one test recorder for eleven. | About 230 lines, with no change in behaviour. | S | Done |

**Tests that would have caught the above:** a page opened on a saved cloud engine whose source then
fails (A2); a reload during a session (A1); a caption after the last source's error (A3); a quit while
dictating silence (A4); the guard driven by real statuses (A5); contrast measured from pixels (B1); a
recorded series of Gemini usage messages (E1); system audio that stops arriving, for every engine
(E2); pauses of half a second (E3); threads counted after a hundred presence checks in an optimised
build (F1); no `target="_blank"` left in the interface (G1).

## K. New features

Not proposed before, except where noted. The order is by what they give for the work.

| ID | Idea | Why | Size | Status |
| --- | --- | --- | --- | --- |
| K1 | **Caption a recording:** open an audio file and get a transcript, SRT or VTT, offline with Whisper or Cohere. | Rehearse already plays a file through the whole pipeline, and the exports exist. It would serve people with a recorded lecture or interview and no key. Needs a decoder for the common formats. | M–L | Done, with a decoder for the common formats |
| K2 | **Times in the transcript,** as an optional margin in the window, in History, and in the text and Markdown exports. | The times are already stored for SRT and VTT, and quoting or checking a passage needs them. Covers part of C5. | S–M | Done |
| K3 | **Two languages side by side** in an export. | Exports give one section per language, which is hard to compare. | S–M | Done, in the Word export |
| K4 | **Word export** (.docx). | It is where most people edit a transcript, and Markdown is unfamiliar to many. | M | Done |
| K5 | **A button to the system's sound or microphone settings,** through a command with fixed targets like the one that opens the Zoom guide. | Part of C2. | S | Done |
| K6 | **More DeepL targets:** Canadian French and Latin American Spanish left beta on 1 October 2026. | The app offers 42 of 48; [the gaps are listed](language-coverage.md). | S | Done |
| K7 | **DeepL glossaries,** chosen by name from the account. | DeepL Voice takes them by id, unlike the word list of the other engines. Needs a paid key to test. | M | Done; never tried with a key |
| K8 | **One overlay per display,** for instance one language on each screen. | For bilingual rooms with two projectors. Much of the code assumed one overlay window. | L | Done, off by default; tried on virtual displays only |
| K9 | **When each rate was last checked,** in the interface. | On the [roadmap](https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md) already. The dates exist only as comments in `providers.ts`. | S | Done |

## L. GitHub issues

Nine are open, with no pull request. All were read with their comments and checked against the code.

| Issue | Today | Next step |
| --- | --- | --- |
| [#203](https://github.com/fmadore/Live-translation/issues/203) Tips in the Mac App Store | Further along than its last comment: TestFlight verified the tip jar on 21 December. | Upload 2.6.0, attach the three products, add the French and German listings, submit. Update the issue. |
| [#250](https://github.com/fmadore/Live-translation/issues/250) Soniox | The research is done in [the notes](soniox-realtime-api.md); the issue's boxes are unticked. | The test with a key, two-way translation first: it decides #390. |
| [#390](https://github.com/fmadore/Live-translation/issues/390) Dialogue mode | Still valid. | Wait for #250. A display-only version is possible now, at the price of two streams. |
| [#391](https://github.com/fmadore/Live-translation/issues/391) Words as they are spoken, offline | Still valid, and the largest gap between the offline and cloud engines. | A streaming model in the helper, or a preview line. |
| [#386](https://github.com/fmadore/Live-translation/issues/386) Following a new default output | Windows done in [#394](https://github.com/fmadore/Live-translation/pull/394), Linux on this branch, once F1 was. macOS remains. | Needs a Mac. |
| [#314](https://github.com/fmadore/Live-translation/issues/314) Wayland overlay and shortcuts | Still valid. | With B2: both are about who decides what is in front. |
| [#392](https://github.com/fmadore/Live-translation/issues/392) One application's audio on Linux | Still valid. | After #314. |
| [#247](https://github.com/fmadore/Live-translation/issues/247) Two languages on one DeepL stream | Still valid: one target is written into `deepl/protocol.rs:24`. | Needs a paid DeepL key. |
| [#393](https://github.com/fmadore/Live-translation/issues/393) OBS | Nearly possible already, with *Stable reading* and a strong backing. | Only if someone asks. |

Suggested order: #203, the #250 test, #390 and #247 as it decides, #391, #314 with B2, #386, #392.

## M. Dependencies and providers

- **Security:** `npm audit` finds nothing. RustSec lists three crates as unmaintained, all accepted
  with a reason in `src-tauri/.cargo/audit.toml`.
- **Updates:** small ones for SvelteKit, Svelte, Vite, Playwright, Tokio and tracing. To plan:
  TypeScript 7, `windows` 0.62 to 0.101 and tauri-windows-bundle 0.3.
- **Prices and models:** read on the providers' pages on 23 December 2026. Google's and OpenAI's
  prices match the app, and no model it uses has an end date. The transcription models that OpenAI
  retires on 26 February 2027 are not used.
- **To watch:** Google released `gemini-live-1` on 16 December, with a new interface beside the one
  the app uses. Tauri 3 is in alpha.

## Checked and sound

Reconnection and handover, DeepL's turns and replay, keys kept out of logs and transcripts, the two
windows' different rights, History and recovery files, exports, the quit paths, Zoom sharing, the
echo guard, the bounded audio queues, verified model downloads, pinned third-party actions and the
release gate. No key leak, no lost history file and no security gap that could be used was found.
