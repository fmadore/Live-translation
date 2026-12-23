# Microsoft Store updates

Every update to this app is submitted **by hand** through Partner Center. That is not a
preference and not a stopgap — it is the only route this account has, for a reason Microsoft
enforces and we cannot work around. [Why by hand](#why-by-hand) has the detail; the short
version is that the submission API is a Company-account feature and this is an Individual
account.

The route below is what shipped every version so far. It takes about five minutes once the
packages are built.

## Release 2.6.0 handoff

**Published on GitHub on 22 December 2026**, and its Mac build uploaded to App Store Connect the same
day ([run 51012075895](https://github.com/fmadore/Live-translation/actions/runs/51012075895)). Whether
it was submitted to either Store is not recorded here yet. The public pages of that day show **2.4.0.0** live in the Microsoft Store and **2.4.0** live in the Mac
App Store. Target version: **2.6.0**, MSIX **2.6.0.0**, in `Live.Translation_2.6.0.msixbundle`, with
`Live.Translation_2.6.0_aarch64.dmg` (and the Homebrew cask) for the Mac, a Mac App Store upload from
tag `v2.6.0`, and Linux's `Live.Translation_2.6.0_amd64.deb`, `_x86_64.rpm` and `_amd64.AppImage`.

**Why a minor release.** The window changes visibly (what Start waits for, one-line engines, the
Export menu, one row per source, the overlay's two languages grouped by speaker) and Mistral
subtitles move to a new model. Saved setups, profiles and transcripts carry over unchanged.

- [#409](https://github.com/fmadore/Live-translation/pull/409): the [21 December review](app-review-2026-12-21.md), and Mistral subtitles on
  Voxtral Realtime 3.1.
- [#410](https://github.com/fmadore/Live-translation/pull/410): what Start waits for, and the quieter setup and live views.
- [#411](https://github.com/fmadore/Live-translation/pull/411): each speaker's two caption languages held together on the overlay.
- [#412](https://github.com/fmadore/Live-translation/pull/412): both Stores' screenshots in three languages, merged on 22 December.
- After it: a review of the documentation and both listings, and this release.

**Changed under the surface:** no new MSIX capability, App Sandbox entitlement, network recipient or
product declaration. The [privacy policy](privacy.md) has a new date, 22 December 2026, because it now
describes two behaviours it had left out; the app itself sends and keeps what it did.

### To try before tagging

- [ ] **Voxtral 3.1:** a short live session with a Mistral key
  ([what to check](mistral-realtime-api.md#live-check-pending-on-31)).
- [ ] **On a Mac:** Quit in the Dock and a log-out with unsaved lines, the application menu in French
  or German, the new screens, and AirPods connected during a session.
- [ ] **On Windows:** a Bluetooth headset connected during a session, and an application closed just
  before Start.
- [ ] **On a projector:** the overlay with two speakers in two caption languages.
- [ ] **Screenshots:** the Mac set against the app on a Mac, and two or three of the Windows set
  against the installed app.
- [ ] **French and German** sentences new in 2.6.0, in [store-listing.md](store-listing.md) and
  [mac-app-store.md](mac-app-store.md), read by the maintainer.

### Preparation

- [x] The version bump in the files of [the route](#the-route), `docs/release-2.6.0.md`, and the
  texts of both Stores.
- [ ] CI passed on the pull request, on every platform.
- [ ] The release preparation merged. The home page already shows the new screenshots, since #412,
  so tag soon after.

### Release and Store acceptance

- [x] Tag `v2.6.0` (annotated: `"Live Translation & Subtitles v2.6.0"`) on the merged commit;
  `release.yml` publishes the release with all nine assets and updates the Homebrew cask.
- [ ] **Microsoft Store:** submit 2.6.0.0 with the
  [walkthrough](partner-center-walkthrough.md). Rollout **gradual**, starting at 10%.
- [ ] **Mac App Store:** run the *Mac App Store* workflow on `v2.6.0` with *upload* ticked, then
  [each version's steps](mac-app-store.md#each-version). Add the **French and German** listings,
  which the store does not have yet, and attach the three tip products unless a 2.5.0 submission
  already carried them.
- [ ] Open checks from the [2.4.0](#release-240-handoff) and earlier handoffs carry over.

## Release 2.5.0 handoff

**Published on GitHub on 21 December 2026**
([run 50827166211](https://github.com/fmadore/Live-translation/actions/runs/50827166211), nine
assets), and its Mac build uploaded the same day
([run 50827165647](https://github.com/fmadore/Live-translation/actions/runs/50827165647)). Whether it
was submitted to either Store is not recorded; both showed 2.4.0 on 22 December 2026. At preparation
time, **2.3.0.0**
is live in the Microsoft Store (with **2.4.0.0** submitted 21 December 2026, awaiting certification)
and **1.16.0** is live in the Mac App Store (with **2.4.0** build **30** submitted 21 December 2026,
awaiting review, and **TestFlight build 33** from `main` verified live on macOS 27.2 on 21 December
2026). Target app version: **2.5.0**, MSIX **2.5.0.0**, in `Live.Translation_2.5.0.msixbundle`,
with `Live.Translation_2.5.0_aarch64.dmg` (and Homebrew cask update) for the Mac, the **2.5.0**
Mac App Store upload from tag `v2.5.0`, and Linux's `Live.Translation_2.5.0_amd64.deb`,
`_x86_64.rpm` and `_amd64.AppImage`.

**Why a minor release.** Adds a new user-facing feature in the Mac App Store build — the optional
**StoreKit 2 tip jar** (`#203`) — alongside consistent compact transcript export-format dropdown
styling, a five-second macOS System Audio Recording stall hint, and refreshed Mac App Store
screenshots and EN/FR/DE listings. Saved setups, profiles and transcripts carry over unchanged.

- [#406](https://github.com/fmadore/Live-translation/pull/406): optional StoreKit 2 tip jar
  (`#203`), offered only in the Mac App Store build, which the app recognises as it runs by its
  sandbox (`support::app_store_build`; `src-tauri/src/tips.rs`,
  `src-tauri/macos/StoreKitBridge.swift`, operator-only `list_tips` / `purchase_tip` commands and
  `tip-completed` event), three consumable IAP products (`io.github.fmadore.live_translation.tip.{small,medium,large}`),
  and [privacy.md](privacy.md) updated effective 21 December 2026. Verified live on macOS 27.2 via
  TestFlight build 33 ([run 50811677430](https://github.com/fmadore/Live-translation/actions/runs/50811677430)).
- [#407](https://github.com/fmadore/Live-translation/pull/407): 10 refreshed Light-theme 1280 × 800
  Mac App Store screenshots + full 10-step Mac tour on `docs/index.html` + EN/FR/DE listings in
  [mac-app-store.md](mac-app-store.md); compact `ExportFormatSelect` unified onto `<Select compact>`
  (with updated Edge computed-style snapshots); and five-second macOS Core Audio `Tap::start` stall
  watchdog (`start_tap_with_stall_hint` in `src-tauri/src/audio/loopback.rs`).

**Changed under the surface:** two operator-only commands (`list_tips`, `purchase_tip`) and one
event (`tip-completed`) active only in the Mac App Store build, checked as the app runs; no new MSIX
capability, App Sandbox entitlement, CSP change, network recipient or Microsoft Store product
declaration. The [21 December 2026 privacy policy](privacy.md) covers optional StoreKit tips;
Windows privacy answers are unchanged.

### Preparation

- [ ] The version bump in the 8 files of [the route](#the-route), `CITATION.cff` (21 December 2026),
  `docs/release-2.5.0.md`, Microsoft Store copy ([store-listing.md](store-listing.md)) and Mac App
  Store copy ([mac-app-store.md](mac-app-store.md)) merged; local `npm run verify` (non-Edge checks)
  and `npm run verify:rust` passed, and CI passed on all platforms (including `styles` and
  `app-store.yml`'s `sandbox` job).
- [x] TestFlight build 33 (`main`, `0ea755a`) verified StoreKit 2 tip jar (`$1.99` / `$4.99` /
  `$9.99`, Sandbox purchase) and compact export dropdown live on Apple silicon (macOS 27.2) on
  21 December 2026.
- [ ] Store copy reviewed by the maintainer.

### Release and Store acceptance

- [x] Tag `v2.5.0` (annotated: `"Live Translation & Subtitles v2.5.0"`) pushed on the merged release
  commit; `release.yml` publishes the release with `docs/release-2.5.0.md`, all nine assets and the
  `fmadore/homebrew-tap` cask update.
- [ ] **Mac App Store:** run *Mac App Store* workflow on tag `v2.5.0` with *upload* ticked; in App
  Store Connect, attach the uploaded 2.5.0 build, the three consumable tip products (with the
  Settings → App review screenshot), the 10 refreshed 1280 × 800 screenshots, and the 2.5.0 EN/FR/DE
  copy and review notes from [mac-app-store.md](mac-app-store.md); submit for App Review.
- [ ] **Microsoft Store** (optional if 2.4.0.0 is already certifying): verify
  `Live.Translation_2.5.0.msixbundle` at **2.5.0.0** and submit in Partner Center with the 2.5.0
  copy from [store-listing.md](store-listing.md).
- [ ] Open checks from the [2.4.0](#release-240-handoff) and earlier handoffs carry over.

## Release 2.4.0 handoff

**Published on GitHub on 21 December 2026**
([run 50755940729](https://github.com/fmadore/Live-translation/actions/runs/50755940729), all 11
jobs including the first live `homebrew` cask update to `fmadore/homebrew-tap`), and **submitted to
both Stores on 21 December 2026**: **2.4.0.0** to the Microsoft Store (where **2.3.0.0** is
currently live; 2.3.1 and 2.3.2 were published on GitHub on 15 and 18 December 2026 and not
submitted separately) and **2.4.0 (build 30)** to the Mac App Store
([run 50755969233](https://github.com/fmadore/Live-translation/actions/runs/50755969233), *Waiting
for Review*, where **1.16.0** went live on 21 December 2026 at the
[App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754)). Target app
version: **2.4.0**, MSIX **2.4.0.0**, in `Live.Translation_2.4.0.msixbundle`, with
`Live.Translation_2.4.0_aarch64.dmg` (and Homebrew cask update) for the Mac, the **2.4.0 (build
30)** Mac App Store upload, and Linux's `Live.Translation_2.4.0_amd64.deb`, `_x86_64.rpm` and
`_amd64.AppImage`.

**Why a minor release.** Adds a new user-facing feature — **Quick dictation to clipboard** — plus
automatic Homebrew cask updates on release and the live Mac App Store listing and badges. Saved
setups, profiles and transcripts carry over unchanged.

- [#404](https://github.com/fmadore/Live-translation/pull/404): Store-safe **Dictate** button
  (`Ctrl+Shift+D` / `⇧⌘D`) beside Rehearse; captures the microphone using any local (Whisper /
  Cohere Transcribe 2) or cloud engine (including translation), routes captions only to the operator
  window (never overlay, Zoom, transcript, history or crash recovery), and copies clean plain text
  on **Stop & copy** via the operator-only `write_clipboard` command (`arboard` 3.7.0, text-only).
- [#400](https://github.com/fmadore/Live-translation/pull/400): `homebrew` job in `release.yml`
  computing the published `.dmg`'s SHA-256 and updating `Casks/live-translation.rb` in
  `fmadore/homebrew-tap` via `HOMEBREW_TAP_TOKEN`, plus Homebrew install documentation.
- [#401](https://github.com/fmadore/Live-translation/pull/401),
  [#402](https://github.com/fmadore/Live-translation/pull/402),
  [#403](https://github.com/fmadore/Live-translation/pull/403): routine Cargo, npm dev and GitHub
  Actions (`taiki-e/install-action` 2.91.2) dependency updates.
- Release PR: Mac App Store live badge and links (`README.md`, `docs/index.html`, `docs/macos.md`,
  `ROADMAP.md`) and refreshed 2.4.0 listing/review copy for both Microsoft Store and Mac App Store.

**Changed under the surface:** new operator-only Tauri command `write_clipboard`
(`src-tauri/src/clipboard.rs`, `arboard` 3.7.0 with `default-features = false` on Windows/macOS and
`wayland-data-control` on Linux), new `StartOptions.dictate` flag, and `error.clipboardWrite`. No
new MSIX capability, App Sandbox entitlement, CSP change, network recipient or product declaration.
The [14 December 2026 privacy policy](privacy.md) stands, so both Stores' privacy answers are
unchanged.

### Preparation

- [x] The version bump in the 8 files of [the route](#the-route), `CITATION.cff` (21 December 2026),
  `docs/release-2.4.0.md`, Microsoft Store copy ([store-listing.md](store-listing.md)) and Mac App
  Store copy ([mac-app-store.md](mac-app-store.md)) merged in PR
  [#405](https://github.com/fmadore/Live-translation/pull/405) (`9ac3fcd`); local `npm run verify`
  and `npm run verify:rust` passed, and CI passed on all platforms (including `app-store.yml`'s
  `sandbox` job).
- [x] Store copy reviewed by the maintainer on 21 December 2026.

### Release and Store acceptance

- [x] Tag `v2.4.0` (annotated: `"Live Translation & Subtitles v2.4.0"`) pushed on `9ac3fcd`;
  [run 50755940729](https://github.com/fmadore/Live-translation/actions/runs/50755940729) published
  the release with `docs/release-2.4.0.md` and all nine assets, and its `homebrew` job updated
  `fmadore/homebrew-tap` on its first live tag run.
- [ ] Verify `Live.Translation_2.4.0.msixbundle` at **2.4.0.0**, with `whisper-vulkan.exe`,
  `transcribe-helper.exe` and `models/ggml-silero-v5.1.2.bin` in both packages, and the disk image
  signed and stapled (CI's in-workflow checks passed).
- [x] **Microsoft Store:** submitted `Live.Translation_2.4.0.msixbundle` (`2.4.0.0`) in Partner
  Center on 21 December 2026, as reported by the maintainer; live as 2.4.0.0 by 22 December 2026,
  read from the public Store page.
- [x] **Mac App Store:** uploaded build **30** from tag `v2.4.0` via
  [run 50755969233](https://github.com/fmadore/Live-translation/actions/runs/50755969233), created
  macOS version **2.4.0** in App Store Connect with the 2.4.0 copy from
  [mac-app-store.md](mac-app-store.md), attached build `2.4.0 (30)`, and submitted for App Review
  on 21 December 2026; live on 22 December 2026, in English only: the French and German texts were
  not added.
- [ ] Open checks from the [2.3.2](#release-232-handoff) and earlier handoffs carry over.

## Release 2.3.2 handoff

**Published on GitHub on 18 December 2026**
([run 50320607098](https://github.com/fmadore/Live-translation/actions/runs/50320607098)) and not
submitted separately to the Microsoft Store (rolled into [2.4.0](#release-240-handoff)). Prepared on
18 December 2026, when the Store served **2.3.0.0** (2.3.1 was published on GitHub
on 15 December 2026 and not submitted separately; [2.3.1's handoff](#release-231-handoff)). Target
app version: **2.3.2**, MSIX **2.3.2.0**, in `Live.Translation_2.3.2.msixbundle`, with
`Live.Translation_2.3.2_aarch64.dmg` for the Mac and Linux's `Live.Translation_2.3.2_amd64.deb`,
`_x86_64.rpm` and `_amd64.AppImage`.

**Why a patch release.** Everything since `v2.3.1` (`57fed23`) fixes faults, cleans up the local
helpers and updates docs/tooling; nothing new is added. Saved setups, profiles and transcripts
carry over unchanged.

- [#394](https://github.com/fmadore/Live-translation/pull/394): recovery banner for closed apps,
  disconnected outputs and missing microphones; consistent `OutputDisconnected` error at Start
  (#386 part 2); Zoom room-mic echo suppression; OpenAI subtitle billed-audio metering; frozen
  history durations after stop.
- [#397](https://github.com/fmadore/Live-translation/pull/397): clear the reconnecting status
  message once every track recovers.
- [#398](https://github.com/fmadore/Live-translation/pull/398): audit housekeeping (#389,
  including `whisper_rs::install_logging_hooks()`), shared `src-tauri/helper-common` crate and
  Greek-only `;` sentence ending (#387), `whisper/gpu.rs` → `whisper/helper.rs`, and Node 26
  support (#388).
- [#381](https://github.com/fmadore/Live-translation/pull/381),
  [#382](https://github.com/fmadore/Live-translation/pull/382),
  [#385](https://github.com/fmadore/Live-translation/pull/385),
  [#395](https://github.com/fmadore/Live-translation/pull/395),
  [#396](https://github.com/fmadore/Live-translation/pull/396): routine dependency updates and
  documentation notes.

**Changed under the surface:** no MSIX capability, CSP or network change. The
[14 December 2026 privacy policy](privacy.md) stands, so the Store's privacy answers are unchanged.

### Tried before release, on 18 December 2026

- [x] Full local `npm run verify` (Node 26.14.0, 121 Vitest suites / 1,279 tests, 201 Playwright
  style tests) and `npm run verify:rust` (`helper-common`, `live-translation`, `transcribe-helper`)
  on Windows ARM64, plus GitHub CI on Windows x64, Windows ARM64, Ubuntu 24.04 (including
  `whisper-vulkan`), macOS 26 (including App Store sandboxed launch) and Linux x64 packages.
- [ ] Live hardware checks on a Mac or native Linux desktop beyond CI builds and headless starts.
- [ ] A live OpenAI subtitles session on a paid key for completion-duration metering.

### Preparation

- [ ] The version bump in the files of [the route](#the-route), `CITATION.cff` (18 December 2026)
  and `docs/release-2.3.2.md` merged in the release PR; `npm run verify` and `npm run verify:rust`
  pass; CI passes on all platforms.
- [ ] The French and German *What's new* for 2.3.2 reviewed by the maintainer.

### Release and Store acceptance

- [ ] Tag `v2.3.2` (annotated: "Live Translation & Subtitles v2.3.2") on the release PR's merge;
  the workflow publishes the release with `docs/release-2.3.2.md` and nine assets.
- [ ] Verify the bundle at **2.3.2.0**, with `whisper-vulkan.exe`, `transcribe-helper.exe` and
  `models/ggml-silero-v5.1.2.bin` in both packages, and the disk image signed and stapled.
- [ ] Submit `Live.Translation_2.3.2.msixbundle` in Partner Center with the 2.3.2 What's new (which
  rolls in 2.3.1) and certification notes ([store-listing.md](store-listing.md)); everything else
  stays as in 2.3.0 ([walkthrough](partner-center-walkthrough.md)). Rollout **gradual**, starting
  at 10%.
- [ ] Open checks from the [2.3.1](#release-231-handoff) and earlier handoffs carry over.

## Release 2.3.1 handoff

**Prepared on 15 December 2026**, when the Store served **2.3.0.0**, as the maintainer reported
that day ([2.3.0's handoff](#release-230-handoff)). Target app version: **2.3.1**, MSIX
**2.3.1.0**, in `Live.Translation_2.3.1.msixbundle`, with `Live.Translation_2.3.1_aarch64.dmg` for
the Mac and Linux's `Live.Translation_2.3.1_amd64.deb`, `_x86_64.rpm` and `_amd64.AppImage`.

**Why a patch release.** Everything since `v2.3.0` (`777224a`) fixes a fault; nothing is added.
Saved setups, profiles and transcripts carry over unchanged.

- [#368](https://github.com/fmadore/Live-translation/pull/368): tests only.
- [#380](https://github.com/fmadore/Live-translation/pull/380): the audit of 2.3.0
  ([#369](https://github.com/fmadore/Live-translation/issues/369)–[#379](https://github.com/fmadore/Live-translation/issues/379)),
  as the [release notes](release-2.3.1.md) describe.

**Changed under the surface:** no MSIX capability, CSP or network change. The
[14 December 2026 privacy policy](privacy.md) stands, so the Store's privacy answers are unchanged.

### Tried before release, on 15 December 2026

- [x] Windows x64, the branch's debug build on an isolated profile: the five native end-to-end
  tests; overlay styles through 12 rounds of 15 concurrent changes (#377); Pashto, Hebrew, Yiddish
  and a malformed code, from synthetic events (#378); removing a model in use, parked and while a
  session starts (#373); a Cohere load discarded, then a full French rehearsal, a warm restart and
  a removal that ended the helper (#371, #373, #375).
- [x] Linux x64, the pull request's `.deb` on Ubuntu 24.04 with virtual devices: a Cohere session
  on both sources whose helper outlived the ten-second limit (#369); the keep-awake hold present
  while captioning, gone after Stop and after the app was killed, with no process left (#374); a
  new default microphone followed once, in place (#372).
- [ ] A live Mistral session paused in a quiet room (#370): the project's test key was refused
  (HTTP 401).
- [ ] A Bluetooth headset connected mid-session on real hardware, on Windows (#372).
- [ ] Any of it on a Mac, beyond CI's build, tests and launch.

### Preparation

- [ ] The version bump in the files of [the route](#the-route), `CITATION.cff` (15 December 2026)
  and `docs/release-2.3.1.md` merged in the release PR; `npm run verify` and `npm run verify:rust` pass;
  CI passes on all platforms.
- [ ] The French and German *What's new* for 2.3.1 reviewed by the maintainer.

### Release and Store acceptance

- [ ] Tag `v2.3.1` (annotated: "Live Translation & Subtitles v2.3.1") on the release PR's merge;
  the workflow publishes the release with `docs/release-2.3.1.md` and nine assets.
- [ ] Verify the bundle at **2.3.1.0**, with `whisper-vulkan.exe`, `transcribe-helper.exe` and
  `models/ggml-silero-v5.1.2.bin` in both packages, and the disk image signed and stapled.
- [ ] Submit `Live.Translation_2.3.1.msixbundle` in Partner Center with the 2.3.1 What's new and
  certification notes ([store-listing.md](store-listing.md)); everything else stays as in 2.3.0
  ([walkthrough](partner-center-walkthrough.md)). Rollout **gradual**, starting at 10%.
- [ ] Open checks from the [2.3.0](#release-230-handoff) and earlier handoffs carry over.

## Release 2.3.0 handoff

**Live in the Store as 2.3.0.0**, as the maintainer reported on 15 December 2026; tagged `v2.3.0`
on `777224a` and published on GitHub on 14 December with all nine assets
([run 49279970513](https://github.com/fmadore/Live-translation/actions/runs/49279970513)).
Prepared on 14 December 2026, following [2.2.0](#release-220-handoff). Target app version:
**2.3.0**, MSIX **2.3.0.0**, in `Live.Translation_2.3.0.msixbundle`, with
`Live.Translation_2.3.0_aarch64.dmg` for the Mac and Linux's `Live.Translation_2.3.0_amd64.deb`,
`_x86_64.rpm` and `_amd64.AppImage`.

**Why a minor release.** Adds nine Kalamu-proven local and cloud transcription improvements
(resumable model downloads with free-space check, multi-stretch Silero VAD, session keep-awake,
180 s idle local model cache and clean helper shutdown, Mistral spoken-language hint, real
Gemini/Mistral usage metering, Gemini detected-language chip with RTL rendering, and server
`Retry-After` backoff) plus mid-session Bluetooth headset and default-device recovery fixing the
Windows `RPC_E_CHANGED_MODE` microphone error. Saved setups, profiles and transcripts carry over
unchanged.

Since `v2.2.0`:

- [#355](https://github.com/fmadore/Live-translation/pull/355),
  [#356](https://github.com/fmadore/Live-translation/pull/356): documentation-site screenshot
  lightbox and SVG alignment.
- [#357](https://github.com/fmadore/Live-translation/pull/357)–[#362](https://github.com/fmadore/Live-translation/pull/362):
  routine npm, Cargo and GitHub Actions dependency updates (`sha2`, `@fontsource/*`, dev tools,
  `taiki-e/install-action`).
- [#365](https://github.com/fmadore/Live-translation/pull/365): all 3 High and 6 Medium items from
  [#364](https://github.com/fmadore/Live-translation/issues/364) — resumable HTTP `Range` model
  downloads with 256 MiB free-space check (`fs4`), multi-stretch Silero VAD, session keep-awake
  (`awake.rs`), 180 s idle local `ModelCache` and clean helper/Metal exit teardown, Mistral
  Voxtral Realtime 3 spoken-language hint (98 ISO 639-1 codes), real provider usage metering
  (`events::USAGE`) for Gemini and Mistral, Gemini Transcribe `detected_language` live chip and
  RTL direction, server `Retry-After` backoff on handshakes and DeepL REST, plus
  [docs/kalamu-parity.md](kalamu-parity.md) and three doc accuracy fixes.
- [#366](https://github.com/fmadore/Live-translation/pull/366): fix `cpal` 0.18 Windows STA-thread
  `RPC_E_CHANGED_MODE` (`os error -2147417850`) on the default microphone by resolving a concrete
  input device, and add shared cancellable `reopen_with_backoff` recovery so mid-session Bluetooth
  headset connections (A2DP ↔ HFP) and OS default microphone/output switches recover in place
  without disrupting the other audio source.

**Changed under the surface:** no new MSIX capability, CSP change or network recipient. The
[14 December 2026 privacy policy](privacy.md) reflects Mistral subtitles receiving the optional
spoken-language hint when set and interrupted local model downloads keeping `.part` files locally
so downloads can resume. Keep-awake uses Win32 `PowerCreateRequest`/`PowerSetRequest` inside the
existing `runFullTrust` desktop process; no new capability is needed.

### Preparation

- [x] Version bump in all 8 files (`2.3.0`, `CITATION.cff` 14 December 2026),
  `docs/release-2.3.0.md`, `docs/privacy.md` (14 December 2026) and 2.3.0 Store copy.
- [x] PR #365, PR #366 and the 2.3.0 release PR (#367) pass CI on all platforms (Windows x64, Windows
  ARM64, macOS, Linux) and are merged to `main`.
- [ ] The French and German sentences added to 2.3.0's *What's new* reviewed by the maintainer.

### Release and Store acceptance

- [x] Tag `v2.3.0` (annotated: `"Live Translation & Subtitles v2.3.0"`) on `main` after merging;
  the workflow publishes the release with `docs/release-2.3.0.md` and nine assets.
- [ ] Verify `Live.Translation_2.3.0.msixbundle` at **2.3.0.0** (both x64 and ARM64 packages with
  `whisper-vulkan.exe`, `transcribe-helper.exe` and `models/ggml-silero-v5.1.2.bin`) and confirm
  the Apple silicon `.dmg` is signed and stapled.
- [ ] Sideload-test the per-architecture `.msix` on Windows (Bluetooth headset connect/disconnect
  mid-session with Cohere and a cloud engine, resumable model download cancel + resume, Mistral
  spoken-language hint, real Gemini/Mistral usage meter).
- [x] Submit `Live.Translation_2.3.0.msixbundle` in Partner Center with the 2.3.0 *What's new*
  and certification notes ([store-listing.md](store-listing.md)); descriptions, features, short
  descriptions, keywords, screenshots (if 2.2.0's 10-screenshot set is already live) and *Pricing
  and properties* stay unchanged ([walkthrough](partner-center-walkthrough.md)). Rollout
  **gradual**, starting at 10%. Live as 2.3.0.0, as the maintainer reported on 15 December 2026;
  the submission and certification dates and the rollout percentage were not recorded, nor
  whether the open checks above were done first.

## Release 2.2.0 handoff

**Prepared on 11 December 2026** in PR [#354](https://github.com/fmadore/Live-translation/pull/354)
(with release candidate `v2.2.0-rc1` tagged), when the Store served **2.1.0.0**
([2.1.0's handoff](#release-210-handoff)). Target app version: **2.2.0**, MSIX **2.2.0.0**, in
`Live.Translation_2.2.0.msixbundle`, with `Live.Translation_2.2.0_aarch64.dmg` for the Mac and
Linux's `Live.Translation_2.2.0_amd64.deb`, `_x86_64.rpm` and `_amd64.AppImage`.

**Why a minor release.** Operator UI redesign with one-click saved overlay positions and profile
updates, Names and terms + sentence-end finalisation on Gemini 4 Live Translate, local Silero
Hybrid VAD pause detection on Gemini subtitles, and a refreshed 10-screenshot Store and guide set
(rolling in 2.1.1's reliability fixes for Store users upgrading from 2.1.0). Saved setups,
profiles and transcripts carry over unchanged.

Since `v2.1.1`:

- [#352](https://github.com/fmadore/Live-translation/pull/352): Names and terms (first 100
  entries via `setup.systemInstruction`) on Gemini 4 Live Translate (#348) and local Silero Hybrid
  VAD pause detection (`audioStreamEnd: true`) on Gemini subtitles (#281).
- [#353](https://github.com/fmadore/Live-translation/pull/353): sentence-end and 2.5 s idle turn
  finalisation on Gemini 4 Live Translate (live-verified on `rehearsal-en.wav`), plus the full
  operator UI intuitiveness overhaul (reordered 01–04 rail, collapsible secondary sections, saved
  overlay positions `overlay.presets`, one-click profile loading and in-place updates, coherent
  pre-flight headings, high-salience banners, Zoom link reveal toggle, plain-language labels).
- [#354](https://github.com/fmadore/Live-translation/pull/354): 2.2.0 version bump, 10 refreshed
  Microsoft Store screenshots in EN/FR/DE (`1920×1080`), 11 refreshed/new guide screenshots,
  expanded 10-screen Windows tour on the home page, and 2.2.0 release/Store copy.

**Changed under the surface:** no new MSIX capability, CSP change or network recipient. The
[11 December 2026 privacy policy](privacy.md) reflects Gemini translation receiving the first 100
Names and terms entries, local pause detection for Gemini subtitles and locally stored saved
overlay positions. RC package verification (`Live.Translation_2.2.0_x64.msix` and `Live.Translation_2.2.0_arm64.msix`
from `v2.2.0-rc1`) confirmed `Version="2.2.0.0"`, `runFullTrust` + `microphone`,
`live-translation.exe`, `whisper-vulkan.exe`, `transcribe-helper.exe` and
`models/ggml-silero-v5.1.2.bin` in both architectures, with all nine release assets built.

### Preparation

- [x] Version bump in all 8 files (`2.2.0`, `CITATION.cff` 11 December 2026), `docs/release-2.2.0.md`,
  10 EN/FR/DE Store screenshots, 11 guide screenshots and `docs/index.html`; `npm run verify` and
  CI pass on all platforms.
- [ ] The French and German sentences added to 2.2.0's *What's new* and screenshot captions
  reviewed by the maintainer.

### Release and Store acceptance

- [ ] Merge PR [#354](https://github.com/fmadore/Live-translation/pull/354) and tag `v2.2.0`
  (annotated: "Live Translation & Subtitles v2.2.0") on `main`; the workflow publishes the release
  with `docs/release-2.2.0.md` and nine assets. Delete the draft `v2.2.0-rc1` prerelease/tag once
  `v2.2.0` is published.
- [ ] Verify the final `Live.Translation_2.2.0.msixbundle` at **2.2.0.0** (both x64 and ARM64
  packages with `whisper-vulkan.exe`, `transcribe-helper.exe` and `models/ggml-silero-v5.1.2.bin`)
  and confirm the Apple silicon `.dmg` is signed and stapled.
- [ ] Sideload-test the per-architecture `.msix` on Windows (saved overlay positions across
  displays, one-click profile loading, Gemini translation + Names and terms).
- [ ] Submit `Live.Translation_2.2.0.msixbundle` in Partner Center with the 2.2.0 *What's new*,
  certification notes and all **10 new screenshots** per language (`en/`, `fr/`, `de/`) with their
  captions ([store-listing.md](store-listing.md)); descriptions, features, short descriptions,
  keywords and *Pricing and properties* stay as in 2.1.0
  ([walkthrough](partner-center-walkthrough.md)). Rollout **gradual**, starting at 10%.

## Release 2.1.1 handoff

**Prepared on 11 December 2026** in the release PR, when the Store served **2.1.0.0**, as the
maintainer reported on 11 December 2026 ([2.1.0's handoff](#release-210-handoff)). Target app
version: **2.1.1**, MSIX **2.1.1.0**, in `Live.Translation_2.1.1.msixbundle`, with
`Live.Translation_2.1.1_aarch64.dmg` for the Mac and Linux's `Live.Translation_2.1.1_amd64.deb`,
`_x86_64.rpm` and `_amd64.AppImage`.

**Why a patch release.** All changes since `v2.1.0` are reliability fixes for cloud sessions,
offline helpers, the echo filter and Names and terms; no new user-facing feature or permission.
Saved setups, profiles and transcripts carry over unchanged.

Since `v2.1.0` (`8d7372f`):

- [#335](https://github.com/fmadore/Live-translation/pull/335): documentation only (*Download for
  Linux* button on the home page, Linux no longer marked beta).
- [#349](https://github.com/fmadore/Live-translation/pull/349): 12 audit fixes (#336–#347),
  including Gemini 120 s inactivity keepalive and non-fatal 1008 inactivity reconnect, `TurnTimer`
  disarm on sentence-closing finals, OpenAI Subtitles close drain for just-committed turns and
  newly buffered speech, streaming SHA-256 verification of helper models, Names and terms
  CSV/paste/clear fixes, EchoGuard punctuation handling, Cohere `transcribe-helper` multi-chunk
  reset, preserving `spokenLanguage` for OpenAI Subtitles, excluding setup/prepare time from
  stable uptime, and release/CI helper checks.
- [#350](https://github.com/fmadore/Live-translation/pull/350): non-Gemini realtime provider
  hardening, adding OpenAI Subtitles `on_audio_idle` commit, 24 kHz keepalive and `noise_reduction`
  parity (`far_field` / `null`), OpenAI Translate 3×200 ms silence flush and 24 kHz keepalive, Qwen
  15 s keepalive and DashScope `Gateway:IDLE_TIMEOUT`/`Throttling` retry, Mistral mid-session
  65,536-token context-window handover, and DeepL handover backlog paced at 60 ms (~1.67× real
  time).

**Changed under the surface:** no command, event, error id, capability, CSP or privacy-policy
change. The MSIX template, `bundle.config.json` and the 11 December 2026 [privacy policy](privacy.md)
stand, so the Store's privacy answers are unchanged ([walkthrough](partner-center-walkthrough.md)).

### Preparation

- [ ] The release PR merged with the version bump in the files of [the route](#the-route),
  `CITATION.cff` (2.1.1, 11 December 2026) and `docs/release-2.1.1.md`; `npm run verify` and
  `npm run verify:rust` pass; CI passes on all platforms.
- [ ] The French and German sentences added to 2.1.1's *What's new* reviewed by the maintainer.

### Release and Store acceptance

- [ ] Tag `v2.1.1` (annotated: "Live Translation & Subtitles v2.1.1") on the release PR's merge;
  the workflow publishes the release with `docs/release-2.1.1.md` and nine assets.
- [ ] Verify the bundle at **2.1.1.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe`, `transcribe-helper.exe` and `models/ggml-silero-v5.1.2.bin` in both
  packages, each helper built for its package's processor; the disk image signed and stapled.
- [ ] Sideload-test the per-architecture `.msix` on Windows (including Names and terms import from
  an Excel `.csv` file and quiet system audio on a cloud engine).
- [ ] Submit `Live.Translation_2.1.1.msixbundle` in Partner Center with the 2.1.1 What's new and
  certification notes ([store-listing.md](store-listing.md)); descriptions, features, short
  descriptions, keywords and *Pricing and properties* stay as in 2.1.0
  ([walkthrough](partner-center-walkthrough.md)). Rollout **gradual**, starting at 10%.
- [ ] Open checks from the [2.1.0](#release-210-handoff) and earlier handoffs carry over.

## Release 2.1.0 handoff

**Live in the Store as 2.1.0.0**, as the maintainer reported on 11 December 2026; tagged `v2.1.0`
on `8d7372f` and published on GitHub on 11 December 2026 with all nine assets. Prepared on
11 December 2026 in the release PR, when the Store served **2.0.0.0**, as the maintainer reported
on 10 December 2026 ([2.0.0's handoff](#release-200-handoff)). Target app version: **2.1.0**,
MSIX **2.1.0.0**, in `Live.Translation_2.1.0.msixbundle`, with `Live.Translation_2.1.0_aarch64.dmg`
for the Mac and Linux's `Live.Translation_2.1.0_amd64.deb`, `_x86_64.rpm` and `_amd64.AppImage`.

**Why a minor release.** A longer names and terms list with import and export is a new feature,
and Gemini subtitles change model; saved setups, profiles and transcripts carry over unchanged.

Since `v2.0.0` (`667e804`):

- [#329](https://github.com/fmadore/Live-translation/pull/329): for subtitles, Rehearse plays the
  recording in the spoken language the engine is told to expect (French when that is French,
  English otherwise), found in the 2.0.0 Linux check below.
- The release PR: Gemini subtitles on `gemini-transcribe-live-1`, Google's stable drop-in for
  `gemini-3.5-transcribe-live` (same endpoint, setup and messages; $0.23–0.38 an hour instead of
  $0.30–0.54) ([Gemini notes](gemini-live-api.md)); the names and terms list holds 1,000 entries,
  takes several pasted lines, imports a `.txt` or `.csv` file, exports a text file and clears in
  one step, with a search field from 30 entries; Gemini is sent the whole list and Voxtral, OpenAI
  and Qwen its first 100 (`glossary::engine_limit`) ([guide](names-and-terms.md)).
- [#330](https://github.com/fmadore/Live-translation/pull/330),
  [#331](https://github.com/fmadore/Live-translation/pull/331): documentation only (the Mac and
  Linux downloads straight from the home page).
- The Linux overlay fix: the overlay is created unfocusable (`focusable: false` in
  `tauri.linux.conf.json`), after the AppImage catalog's test of 2.0.0 found the empty overlay,
  not the operator window, active at launch and so took a black, empty screenshot.

**Changed under the surface:** no command, event, error id, capability or CSP change: the file is
read with the WebView's own file input, and the export goes through `save_transcript`'s Save
dialog. The MSIX template, `bundle.config.json` and the package's capabilities are unchanged.
[privacy.md](privacy.md) is dated 11 December 2026: it says how many entries each provider
receives and that imported and exported files stay on the computer. No new recipient, so the
Store's privacy answers stand ([walkthrough](partner-center-walkthrough.md)).

### Preparation

- [ ] The release PR merged with the version bump in the files of [the route](#the-route),
  `CITATION.cff` (2.1.0, 11 December 2026) and `docs/release-2.1.0.md`; `npm run verify` and
  `npm run verify:rust` pass; its CI passes, the Edge computed-style snapshots included (their
  six new lines per Voxtral and Whisper state were worked out on Chromium).
- [ ] **Gemini check before the tag:** the `live_probe` tests against `gemini-transcribe-live-1`
  ([Gemini notes](gemini-live-api.md#re-verifying-against-the-live-endpoint)), then a Rehearse
  and a few minutes of live speech with Gemini subtitles; one session with a list of several
  hundred names. On 11 December 2026: the seven `live_probe` tests passed, and a Rehearse in
  French with a list of 315 names went live in 0.3 s, with a first caption 1.9 s later and the
  recording transcribed accurately. Live speech is still to try.
- [ ] **Names and terms on Windows:** in a release build, Import from file… opens the Windows Open
  dialog and reads a `.txt` and a `.csv` file (one saved by Excel included); Export… writes a
  `.txt` file that imports back; pasting several lines adds each.
  On 11 December 2026, in the e2e debug build on a Windows set to French (Canada): pasting,
  a `.txt` file, a comma-separated `.csv`, 300 names, search, Clear all, Export… through the
  Save dialog and Import from file… through the Open dialog all worked, but both CSV files Excel
  saved there (its "CSV" and "CSV UTF-8") used `;` between cells, and "CSV" was Windows-1252:
  whole rows became entries, with `�` for accents. The import now detects `;`, tab or `,` and
  reads a file that is not UTF-8 as Windows-1252; retry with a release build.
- [ ] **On a Mac:** the same import in the Developer ID build, and in the App Store build, whose
  sandbox must let the WebView's Open panel read the chosen file.
- [x] **Rehearse:** with subtitles and the spoken language French, Rehearse plays the French
  recording, on the local engine and on a cloud engine (Whisper Tiny and Gemini, 11 December
  2026, in the e2e debug build).
- [ ] The French and German Store copy new in 2.1.0 (What's new, the description's sentence on the
  list, the fifth feature line) reviewed by the maintainer.

### Release and Store acceptance

- [ ] Tag `v2.1.0` (annotated: "Live Translation & Subtitles v2.1.0") on the release PR's merge;
  the workflow publishes the release with `docs/release-2.1.0.md` and nine assets.
- [ ] Verify the bundle at **2.1.0.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe`, `transcribe-helper.exe` and `models/ggml-silero-v5.1.2.bin` in both
  packages, each helper built for its package's processor; the disk image signed and stapled.
- [ ] Submit `Live.Translation_2.1.0.msixbundle` in Partner Center with the 2.1.0 What's new,
  description, feature line and certification notes ([store-listing.md](store-listing.md));
  *Pricing and properties* unchanged ([walkthrough](partner-center-walkthrough.md)). Rollout
  **gradual**, starting at 10%.
- [ ] The open checks of the [2.0.0](#release-200-handoff), [1.18.2](#release-1182-handoff),
  [1.18.1](#release-1181-handoff), [1.18.0](#release-1180-handoff),
  [1.17.1](#release-1171-handoff), [1.17.0](#release-1170-handoff),
  [1.16.1](#release-1161-handoff) and [1.16.0](#release-1160-handoff) handoffs carry over.

## Release 2.0.0 handoff

**Live in the Store as 2.0.0.0**, as the maintainer reported on 10 December 2026; tagged `v2.0.0`
on `667e804` and published on GitHub on 9 December with all nine assets
([run 48294446001](https://github.com/fmadore/Live-translation/actions/runs/48294446001)).
Prepared on 9 December 2026 in the release PR, when the Store served **1.18.2.0**,
as the maintainer reported that day ([1.18.2's handoff](#release-1182-handoff)).
Target app version: **2.0.0**, MSIX **2.0.0.0**, in `Live.Translation_2.0.0.msixbundle`, with
`Live.Translation_2.0.0_aarch64.dmg` for the Mac and the Linux beta's
`Live.Translation_2.0.0_amd64.deb`, `_x86_64.rpm` and `_amd64.AppImage`.

**Why a major release.** Cohere Transcribe 2 is a second local engine beside Whisper, and the
local engine is renamed *On this computer*. Settings, saved setups and transcripts carry over
unchanged; the new major number marks the new engine, not a break.

Since `v1.18.2`:

- [#326](https://github.com/fmadore/Live-translation/pull/326): Cohere Nano and Cohere 2B as
  models of the local engine, run by `transcribe-helper` (transcribe.cpp 0.6.0) on the
  processor; the engine renamed in English, French and German; the cloud-to-offline fallback
  prefers an installed Cohere model where it knows the spoken language; the helper built and
  checked by `release.yml`, `macos.yml`, `linux.yml` and `app-store.yml`, and smoke-tested by CI
  on every lane; the trial that motivated it, in `experiments/cohere-transcribe`.

**Changed under the surface:** no command, event, error id, capability or CSP change; the model
list gains `cohere-nano` and `cohere`. The MSIX template, `bundle.config.json` and the package's
capabilities are unchanged; the package carries `transcribe-helper.exe` beside
`whisper-vulkan.exe`. [privacy.md](privacy.md) is dated 9 December 2026: it names the helper and
the Cohere model downloads from Hugging Face. Cohere sends nothing anywhere, so the Store's
privacy answers stand; *Personal-information transmission* and *Recommended memory* only gain a
mention of Cohere ([walkthrough](partner-center-walkthrough.md)).

### Preparation

- [x] The release PR merged with the version bump in the files of [the route](#the-route),
  `CITATION.cff` (2.0.0, 9 December 2026) and `docs/release-2.0.0.md`; `npm run verify` and
  `npm run verify:rust` pass; its CI passes. [#327](https://github.com/fmadore/Live-translation/pull/327)
  merged on 9 December 2026; CI, the macOS test build and the Linux test build passed on
  `667e804`.
- [ ] **Cohere check before the tag, on Windows x64:** in a release build, choose On this
  computer › Cohere Nano, download it, and caption the bundled French rehearsal and a few
  minutes of live speech in a supported language; captions appear, silence stays silent, and Stop
  ends the session cleanly. Repeat on Windows ARM64 if a device is at hand. Not done before the
  tag; still open. Expect the English recording: see the Linux check.
- [ ] **On a Mac:** the same check in the Developer ID build; and in the App Store build
  (`app-store.yml`), that the sandboxed `transcribe-helper` starts and captions.
- [x] **Linux check:** the `.deb` from `linux.yml` on the release PR's merge, in the Linux virtual
  machine ([linux.md](linux.md)): Cohere Nano downloads and captions. Done on 9 December 2026
  with the release's `.deb` (digest matching GitHub's), installed with `apt` over 1.18.2 in the
  Ubuntu 24.04 GNOME (X11) virtual machine (4 cores, 8 GB) and launched from the app grid. The
  model list offers Cohere Nano (shown as 504 MiB) and Cohere 2B, the spoken-language list
  narrows to the 14 languages, and the names-and-terms note says Cohere does not read them.
  Nano downloaded from the preflight in about 20 seconds. A rehearsal captioned on the window
  and the overlay. A live session on system audio, spoken language French, captioned 28 seconds
  of espeak-ng French accurately, twice; 30 seconds of silence added no line, with
  `transcribe-helper` at 0 % CPU (about 570 MiB resident); Stop returned to idle and the helper
  exited. Two findings: **Rehearse played the English recording** although the spoken language
  was French, because for the local engine `fixtureLanguage` reads `targetLanguage`, which
  Subtitles mode no longer shows, rather than the spoken language (Cohere still transcribed it
  correctly). And a clip's last words came out once more as a stray line ("Une à tous." after
  "bonne journée à tous.") on the second pass.
- [ ] The French and German Store copy new in 2.0.0 (What's new, the description's sentence on
  Cohere, the second feature line) reviewed by the maintainer.

### Release and Store acceptance

- [x] Tag `v2.0.0` (annotated: "Live Translation & Subtitles v2.0.0") on the release PR's merge;
  the workflow publishes the release with `docs/release-2.0.0.md` and nine assets. All ten jobs
  of [run 48294446001](https://github.com/fmadore/Live-translation/actions/runs/48294446001)
  passed on the first attempt.
- [ ] Verify the bundle at **2.0.0.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe`, `transcribe-helper.exe` and `models/ggml-silero-v5.1.2.bin` in both
  packages, each helper built for its package's processor; the disk image signed and stapled.
  The Windows part passed on 9 December 2026, 36 checks on the published assets: GitHub's
  digests match; the bundle holds exactly both packages, byte for byte, with no signature; the
  assigned identity and publisher at 2.0.0.0; `live-translation.exe`, `whisper-vulkan.exe` and
  `transcribe-helper.exe` native in each (x64 `0x8664`, ARM64 `0xAA64`); only `runFullTrust` and
  `microphone`; the Silero model and no other weights; both rehearsal WAVs; seven licence
  notices, `cohere-models.txt` and `transcribe-cpp.txt` among them; the 46 `Assets/` files
  byte-identical to the repository, with a single `resources.pri`. Bundle: 54,378,149 bytes,
  SHA-256 `1304dd12d6b39ec1a65e5691894866e3241d9223ca5f8f639f499f486ce9af12`. The disk image's
  signature and staple are still to check on a Mac.
- [x] Submit `Live.Translation_2.0.0.msixbundle` in Partner Center with the 2.0.0 What's new,
  description, feature line and certification notes ([store-listing.md](store-listing.md)), and
  the two property clarifications ([walkthrough](partner-center-walkthrough.md)). Rollout
  **gradual**, starting at 10%. Live as 2.0.0.0, as the maintainer reported on 10 December 2026;
  the submission and certification dates and the rollout percentage were not recorded. It went
  live before the Windows x64 Cohere check above was done.
- [ ] Mac App Store, when a 2.0.0 build is uploaded: App Store Connect accepts the signed
  `transcribe-helper` and the build passes its TestFlight check
  ([mac-app-store.md](mac-app-store.md)).
- [ ] The open checks of the [1.18.2](#release-1182-handoff), [1.18.1](#release-1181-handoff),
  [1.18.0](#release-1180-handoff), [1.17.1](#release-1171-handoff),
  [1.17.0](#release-1170-handoff), [1.16.1](#release-1161-handoff) and
  [1.16.0](#release-1160-handoff) handoffs carry over.

## Release 1.18.2 handoff

**Live in the Store as 1.18.2.0**, as the maintainer reported on 9 December 2026; tagged `v1.18.2`
on `b8d8766` and published on GitHub on 8 December with all nine assets. Prepared on 8 December
2026, when the Store served **1.18.0.0**
([1.18.0's handoff](#release-1180-handoff)); 1.18.1 is on GitHub and its Store submission was
still open when this was prepared. Target app version: **1.18.2**, MSIX **1.18.2.0**, in
`Live.Translation_1.18.2.msixbundle`, with `Live.Translation_1.18.2_aarch64.dmg` for the Mac and,
the first time in a release, the Linux beta's `Live.Translation_1.18.2_amd64.deb`,
`_x86_64.rpm` and `_amd64.AppImage`.

**Why a patch release.** 1.18.1 was tagged on 7 December before the release workflow built the
Linux packages, so it has none. 1.18.2 is the first release with them, and adds one fix on every
system: the operator window fits small screens at launch. If 1.18.1 has not been submitted to the
Store, submit 1.18.2 instead: its What's new covers both.

Since `v1.18.1` (`6b1b297`):

- [#321](https://github.com/fmadore/Live-translation/pull/321): on Linux, the overlay's captions
  on a desktop without a graphics processor (WebKit compositing off, by restarting the process
  once with `WEBKIT_DISABLE_COMPOSITING_MODE=1`); on every system, `window_fit` shrinks the
  operator window, and its minimum when need be, to the display's work area at launch.
- [#322](https://github.com/fmadore/Live-translation/pull/322): `release.yml` calls `linux.yml`
  for the tag and attaches the three Linux packages (`linux`, `linux-attach`); Linux copies,
  except a Flatpak, get the optional new-version notice; the privacy policy covers the Linux
  packages.
- [#323](https://github.com/fmadore/Live-translation/pull/323),
  [#324](https://github.com/fmadore/Live-translation/pull/324): documentation only.

**Changed under the surface:** no command, event, error id, capability or CSP change. The MSIX
template, `bundle.config.json` and the package's capabilities are unchanged.
[privacy.md](privacy.md) is dated 7 December 2026 for the Linux packages alone; nothing it says
about Windows or the Mac changes, so the Store's privacy answers stand.

### Preparation

- [ ] The release PR merged with the version bump in the seven files of [the route](#the-route),
  `CITATION.cff` (1.18.2, 8 December 2026) and `docs/release-1.18.2.md`; `npm run verify` and
  `npm run verify:rust` pass; its CI passes.
- [ ] **Window check before the tag:** in a release build on a small display (or at 150 % scaling
  on a 1080p one), the operator window opens with its title bar and controls on the screen;
  on a large display it opens at 1200×820 as before. On Windows, and on a Mac if one is at hand.
- [x] **Linux check before the tag:** the `.deb` from `linux.yml` on the release PR's merge,
  installed in the Linux virtual machine ([linux.md](linux.md)): the window fits, the overlay
  shows captions during a session. Done on 8 December 2026 in the Ubuntu 24.04 GNOME (X11)
  virtual machine at 1024×768, launched from the app grid: the operator window opened at 958×688
  with its title bar on the screen, `WEBKIT_DISABLE_COMPOSITING_MODE=1` was set, and the overlay
  showed captions.
- [ ] The French and German What's new for 1.18.2 reviewed by the maintainer.

### Release and Store acceptance

- [x] Tag `v1.18.2` (annotated: "Live Translation & Subtitles v1.18.2") on the release PR's
  merge; the workflow publishes the release with `docs/release-1.18.2.md` and nine assets. It is
  the first release to run `linux` and `linux-attach`: if one fails, the release stays a draft;
  re-run that job. Release run 48072865614 published it on its second attempt (the first
  cancelled the disk-image job); `linux` and `linux-attach` passed.
- [x] The three Linux packages on the release: the `.deb` installs with `apt` in the virtual
  machine and starts; the AppImage starts. Done on 8 December 2026 with the files downloaded
  from the release: `apt` installed `live-translation 1.18.2`, which started from the app grid
  with the window fitted (958×688) and offered the opt-in version check; the AppImage started
  without extra packages, fitted its window and ran with compositing off. The `.rpm` was not
  tried.
- [ ] Verify the bundle at **1.18.2.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled.
- [ ] Submit `Live.Translation_1.18.2.msixbundle` in Partner Center with the 1.18.2 What's new and
  certification notes ([store-listing.md](store-listing.md)); everything else as 1.18.0 left it
  ([walkthrough](partner-center-walkthrough.md)). Rollout **gradual**, starting at 10%.
- [ ] The open checks of the [1.18.1](#release-1181-handoff), [1.18.0](#release-1180-handoff),
  [1.17.1](#release-1171-handoff), [1.17.0](#release-1170-handoff),
  [1.16.1](#release-1161-handoff) and [1.16.0](#release-1160-handoff) handoffs carry over.

## Release 1.18.1 handoff

**Prepared on 7 December 2026** in the release PR, tagged `v1.18.1` on `6b1b297` and published
on GitHub the same day, without Linux packages (the release workflow did not build them yet;
[1.18.2](#release-1182-handoff) is the first with them). Its Store submission was still open on
8 December 2026; if it has not been made, 1.18.2 replaces it. When it was prepared, the Store
served **1.18.0.0**,
live on 7 December 2026 as the maintainer reported ([1.18.0's handoff](#release-1180-handoff)).
Target app version: **1.18.1**, MSIX **1.18.1.0**, in `Live.Translation_1.18.1.msixbundle`, with
`Live.Translation_1.18.1_aarch64.dmg` for the Mac.

**Why a patch release.** Fixes found by the first full run on a Mac (M1 Mac mini, 7 December
2026), with no new feature and nothing new sent anywhere.

Since `v1.18.0`:

- [#317](https://github.com/fmadore/Live-translation/pull/317): the Mac overlay stays over
  full-screen apps again (tao 0.37.3), and the macOS test build fails when the overlay does not
  become a panel.
- [#318](https://github.com/fmadore/Live-translation/pull/318): a rehearsal no longer ticks the
  pre-flight audio check; the overlay starts along the bottom of the primary display until it is
  placed; saved transcripts label the sources Room and Remote, as the interface does; Settings…
  (⌘,) in the Mac's application menu; serde_json 1.0.157 (RUSTSEC-2026-0649, -0650); the
  [macOS notes](macos.md) record the run.
- [#311](https://github.com/fmadore/Live-translation/pull/311): Tauri 2.13 and wasapi 0.28.
- [#312](https://github.com/fmadore/Live-translation/pull/312),
  [#313](https://github.com/fmadore/Live-translation/pull/313),
  [#316](https://github.com/fmadore/Live-translation/pull/316): the Linux port in beta
  ([linux.md](linux.md)), built by `linux.yml` and not released.
- [#306](https://github.com/fmadore/Live-translation/pull/306),
  [#309](https://github.com/fmadore/Live-translation/pull/309),
  [#310](https://github.com/fmadore/Live-translation/pull/310): Dependabot bumps (CI and
  development only).

**Changed under the surface:** a new tray command `open-settings` on both sides of the contract
(`tray.rs`, `types.ts`), sent only by the Mac's menu. No new command, event, error id, capability
or CSP change. The MSIX template, `bundle.config.json` and the package's capabilities are
unchanged. [privacy.md](privacy.md) keeps its date.

### Preparation

- [x] #317 merged on `main`; the fixes in #318 tried in a local build on the Mac on 7 December
  2026 (overlay at the bottom, Settings…, no tick after a rehearsal).
- [ ] #318 merged, CI green on Linux, Windows x64, Windows ARM64 and macOS.
- [ ] The release PR merged with the version bump in the seven files of [the route](#the-route),
  `CITATION.cff` (1.18.1, 7 December 2026) and `docs/release-1.18.1.md`; `npm run verify` and
  `npm run verify:rust` pass; its CI passes.
- [ ] **Windows check before the tag:** in a release build, a fresh profile's overlay opens along
  the bottom of the primary display, a rehearsal leaves the system-audio check unticked until a
  real session hears sound, and a saved transcript says Room and Remote.
- [ ] The French and German What's new for 1.18.1 reviewed by the maintainer.

### Release and Store acceptance

- [ ] Tag `v1.18.1` (annotated: "Live Translation & Subtitles v1.18.1") on the release PR's
  merge; the workflow publishes the release with `docs/release-1.18.1.md` and six assets.
- [ ] Verify the bundle at **1.18.1.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled; the overlay over a full-screen app on a Mac.
- [ ] Submit `Live.Translation_1.18.1.msixbundle` in Partner Center with the 1.18.1 What's new and
  certification notes ([store-listing.md](store-listing.md)); everything else as 1.18.0 left it
  ([walkthrough](partner-center-walkthrough.md)). Rollout **gradual**, starting at 10%.
- [ ] The open checks of the [1.18.0](#release-1180-handoff), [1.17.1](#release-1171-handoff),
  [1.17.0](#release-1170-handoff), [1.16.1](#release-1161-handoff) and
  [1.16.0](#release-1160-handoff) handoffs carry over.

## Release 1.18.0 handoff

**Prepared on 4 December 2026** in the release PR
([#305](https://github.com/fmadore/Live-translation/pull/305)), tagged `v1.18.0` on `9fc5cf0`,
its merge, on 4 December 2026. **Live in the Store by 7 December 2026**, as the maintainer
reported. When it was prepared, the Store served **1.17.1.0**,
live on 4 December 2026 as the maintainer reported ([1.17.1's handoff](#release-1171-handoff)).
Target app version: **1.18.0**, MSIX **1.18.0.0**, in `Live.Translation_1.18.0.msixbundle`, with
`Live.Translation_1.18.0_aarch64.dmg` for the Mac.

**Why a minor release.** A new engine: Qwen LiveTranslate joins the translation engines.

Since `v1.17.1`:

- [#303](https://github.com/fmadore/Live-translation/pull/303) (closes
  [#302](https://github.com/fmadore/Live-translation/issues/302)): Qwen LiveTranslate,
  Alibaba Cloud Model Studio's `qwen3.8-livetranslate-flash-realtime` on the Singapore endpoint
  (`wss://dashscope-intl.aliyuncs.com`), translation only, 60 caption languages, the spoken
  language detected, names and terms sent as `translation.corpus.phrases`, the key in Credential
  Manager or the Keychain as `qwen-api-key`. Pricing $7.50/M audio input and $20/M text output
  tokens, $0.30–0.51 an hour measured live on 3 December 2026
  ([API notes](qwen-livetranslate-api.md), [guide](qwen-livetranslate.md)).
- [#304](https://github.com/fmadore/Live-translation/pull/304): a sentence followed by a pause
  shown once, and no closing line repeating the whole original speech (Qwen's
  `response.text.done` and transcription `completed` repeat text already streamed); an opt-in
  live probe passed against the Singapore endpoint on 4 December 2026. Qwen named wherever the
  README, site, citation, Zoom guide and issue template list the engines; the 4 December audit's
  fixes (one `ChipList` behind the names-and-terms and filler-word lists, `idleCore` answering
  every value-returning command).
- [#301](https://github.com/fmadore/Live-translation/pull/301): `cross-spawn` 7.1.2 (development
  only).

**Changed under the surface:** a new provider id `qwen` on both sides of the contract
(`types.rs`, `types.ts`), a `qwen` secret, and new catalogue keys for its name, vendor and rate
note. No new command, event, error id, capability or CSP change: the core opens the WebSocket.
The MSIX template, `bundle.config.json` and the package's capabilities are unchanged. The
[privacy policy](privacy.md) is effective **3 December 2026** and names Alibaba Cloud; the
release PR corrects two of its sentences on names and terms, which said no translation engine
receives them.

### Preparation

- [x] #301, #303 and #304 merged on `main`, CI green on Linux, Windows x64, Windows ARM64 and
  macOS on #304's head.
- [x] The release PR merged with the version bump in the seven files of [the route](#the-route),
  `CITATION.cff` (1.18.0, 4 December 2026) and `docs/release-1.18.0.md`; `npm run verify`
  passes locally; `npm run verify:rust` needs libclang on the maintainer's PC, so CI's Rust jobs
  stand for it; its CI passes.
- [ ] **Live check before the tag:** one Qwen translation session with a real Singapore key, in a
  release or dev build on Windows: the provider question names Alibaba Cloud, captions arrive
  sentence by sentence, a sentence followed by a pause shows once, the original speech shows
  under the translation, the names and terms are kept, Stop ends on the last translated line,
  and the cost estimate counts Qwen. A key from another region is refused with the app's message.
- [ ] A second caption language with Qwen (two sessions per source), and Continue with offline
  Whisper after a Qwen error (a revoked key).
- [ ] The French and German sentences new in 1.18.0 (What's new, descriptions, feature line)
  reviewed by the maintainer.

### Release and Store acceptance

- [x] Tag `v1.18.0` (annotated: "Live Translation & Subtitles v1.18.0") on the release PR's
  merge; the workflow publishes the release with `docs/release-1.18.0.md` and six assets.
- [ ] Verify the bundle at **1.18.0.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled.
- [x] Submit `Live.Translation_1.18.0.msixbundle` in Partner Center with the 1.18.0 What's new,
  descriptions, cloud translation feature line and certification notes
  ([store-listing.md](store-listing.md)), and *Generative AI* and *Personal-information
  transmission* naming Qwen ([walkthrough](partner-center-walkthrough.md#pricing-and-properties)).
  Screenshots stay 1.16.1's. Rollout **gradual**, starting at 10%.
- [ ] **Mac:** Qwen has not been tried in the Mac app. Before the first Mac App Store upload that
  carries it, a Qwen session on a Mac, and the listing and review note changes drafted in
  [store-listing-next.md](store-listing-next.md#qwen-in-the-store-copy).
- [ ] The open checks of the [1.17.1](#release-1171-handoff), [1.17.0](#release-1170-handoff),
  [1.16.1](#release-1161-handoff) and [1.16.0](#release-1160-handoff) handoffs carry over.

## Release 1.17.1 handoff

**Prepared on 2 December 2026** in the release PR
([#300](https://github.com/fmadore/Live-translation/pull/300)), which also carries the model
change, tagged `v1.17.1` on `6c3d683`, its merge, and published on 3 December 2026. **Live in the
Store on 4 December 2026**, as the maintainer reported. When it was prepared, the Store served
**1.16.1.0**, read with `Get-AppxPackage` on the maintainer's ARM64 PC on 30 November 2026
(SignatureKind Store). 1.17.0 was published on GitHub
but never submitted, so 1.17.1 replaces 1.16.1 directly and its What's new covers both. Target
app version: **1.17.1**, MSIX **1.17.1.0**, in `Live.Translation_1.17.1.msixbundle`, with
`Live.Translation_1.17.1_aarch64.dmg` for the Mac.

**Why a patch release.** Google released Gemini 4 Live Translate on 2 December 2026 as the
stable, drop-in successor to the preview model the app used; nothing else in the app's Gemini
client changes.

Since `v1.17.0`:

- [#300](https://github.com/fmadore/Live-translation/pull/300): Gemini translation on
  `gemini-4-live-translate` (was `gemini-3.5-live-translate-preview`): same endpoint, setup,
  16 kHz PCM input, 78 target languages and token prices, checked against Google's model page and
  Live translation guide on 2 December 2026 ([Gemini notes](gemini-live-api.md)). Gemini
  Transcribe is unchanged. The site follows: the home page's engine table and API-key line, the
  [meeting controls guide](usability.md) (saving and removing keys) and the
  [caption languages guide](language-coverage.md) (the 2 December language check).
- [#299](https://github.com/fmadore/Live-translation/pull/299): Remove beside a saved API key
  asks first (*Remove the … key?*, Keep key focused, Escape keeps it); EN/FR/DE, with the
  Keychain wording on a Mac.
- [#297](https://github.com/fmadore/Live-translation/pull/297),
  [#298](https://github.com/fmadore/Live-translation/pull/298): the documentation site at
  <https://live-translation.frederickmadore.com/>; the privacy policy in the provider question
  and the Zoom guide in the Zoom dialog open there.

**Changed under the surface:** no command, event, error id, capability, dependency or CSP
change. New catalogue keys `removePrompt.*` (#299). The MSIX template, `bundle.config.json` and
the package's capabilities are unchanged. The audio goes to the same Google API under the user's
key, so [privacy.md](privacy.md) keeps its date.

### Preparation

- [x] #297, #298 and #299 merged on `main`.
- [x] The release PR (#300) merged on 2 December 2026 with the version bump in the seven files of
  [the route](#the-route), `CITATION.cff` (1.17.1, 2 December 2026) and
  `docs/release-1.17.1.md`; `npm run verify` and `npm run verify:rust` pass locally (the style
  suite needs Edge and was checked in Chromium for the Gemini engine card only) and its CI passes.
- [ ] **Live check before the tag:** one Gemini translation session on `gemini-4-live-translate`
  with a real key, in a release or dev build: captions arrive, the first words come sooner than
  on 3.5, the original speech shows above the translation, and Stop mid-sentence still
  translates the last words (the `audioStreamEnd` drain in the [Gemini notes](gemini-live-api.md)).
- [ ] Remove on a saved key: Keep key and Escape keep it, Remove key deletes it (also the
  `keyring-core` 1.1.0 check carried over from 1.17.0); the privacy link in the provider question
  and the Zoom guide link open the new site.
- [ ] The French and German What's new sentences new in 1.17.1 reviewed by the maintainer, with
  1.17.0's.

### Release and Store acceptance

- [x] Tag `v1.17.1` (annotated: "Live Translation & Subtitles v1.17.1") on the release PR's
  merge; the workflow published the release with `docs/release-1.17.1.md` on 3 December 2026.
- [ ] Verify the bundle at **1.17.1.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled.
- [x] Submit `Live.Translation_1.17.1.msixbundle` in Partner Center: live on 4 December 2026, as
  the maintainer reported. Submitted with the 1.17.1 What's new,
  1.17.0's description sentence and feature line, and the certification notes
  ([store-listing.md](store-listing.md)); set the Privacy URL and Website to the new site, as
  1.17.0's handoff planned. Screenshots stay 1.16.1's. Rollout **gradual**, starting at 10%.
- [ ] **Mac:** upload 1.17.1 from its tag with the *Mac App Store* workflow once 1.16.0's review
  is decided ([status](mac-app-store.md)).
- [ ] The open checks of the [1.17.0](#release-1170-handoff), [1.16.1](#release-1161-handoff) and
  [1.16.0](#release-1160-handoff) handoffs carry over.

## Release 1.17.0 handoff

**Prepared on 30 November 2026** in the release PR and tagged `v1.17.0` on `419e63e`, its merge;
published the same day. The
Store serves **1.16.1.0**, read with `Get-AppxPackage` on the maintainer's ARM64 PC on
30 November 2026 (SignatureKind Store; [1.16.1's handoff](#release-1161-handoff)). Target app
version: **1.17.0**, MSIX **1.17.0.0**, in `Live.Translation_1.17.0.msixbundle`, with
`Live.Translation_1.17.0_aarch64.dmg` for the Mac.

Since `v1.16.1`:

- [#284](https://github.com/fmadore/Live-translation/pull/284): under Both sources, the
  pre-flight checklist has a **Loudspeakers?** row whose button sets the same `dropMicEcho`
  option as the source step; a reminder that never blocks Start. `preflight.echo` in EN/FR/DE;
  the meeting controls guide ([usability](usability.md)) explains headphones versus loudspeakers.
- [#293](https://github.com/fmadore/Live-translation/pull/293): Settings › App › Text size
  (90, 100, 115, 130, 150%), multiplied with Windows' text size and held to 0.9 … 2.25; on a Mac
  it is the only factor ([#283](https://github.com/fmadore/Live-translation/issues/283),
  [accessibility](accessibility.md)). Also the release workflow's `vulkan-helper` job, which
  builds `whisper-vulkan.exe` once per architecture for `build` and both `msix` legs and checks
  its PE machine field ([#245](https://github.com/fmadore/Live-translation/issues/245)).
- Dependabot: `keyring-core` 1.1.0, the cargo patch group and a lockfile refresh (Tauri 2.12
  patch releases, wry, tao), Rust 1.100.1, Svelte 5.59, SvelteKit 3.4, `@tauri-apps/api` and CLI
  2.12, jest-dom 8, prettier-plugin-svelte 4.2 (markup reformatted), `taiki-e/install-action`.

**Changed under the surface:** no command, event, error id, capability or CSP change. New
catalogue keys `textSize.*` and `preflight.echo.*`, with a macOS override for the Text size note.
The MSIX template, `bundle.config.json` and the package's capabilities are unchanged. Nothing new
is sent anywhere, so [privacy.md](privacy.md) keeps its date.

### Preparation

- [x] #284, #292 and #293 merged with CI green on Linux, Windows x64, Windows ARM64 and macOS
  (28 November 2026).
- [x] The release PR ([#294](https://github.com/fmadore/Live-translation/pull/294)) merged on
  30 November 2026 as `419e63e`, with the version bump in the seven files of
  [the route](#the-route), `CITATION.cff` (1.17.0, 30 November 2026) and
  `docs/release-1.17.0.md`; `npm run verify` and `npm run verify:rust` pass locally (one style
  test timed out under load and passed on its own), and its CI passes, as does `main`'s on the
  merge.
- [x] **In the published build, 30 November 2026** (the x64 installer from the release, run on
  the maintainer's ARM64 PC under emulation, interface in French, display at 150%): the Gemini
  key saved by 1.16.1 is read (the pre-flight shows it saved in Credential Manager);
  Settings › App › Text size at 150% and 90% with the window at 960 × 640, slightly under its
  980 × 660 minimum: at 150% the layout stacks into one column and the toolbar takes two rows,
  at 90% it keeps two columns, with nothing cut off or overflowing at either; under Both
  sources, the Loudspeakers? button ticks the source step's switch and unticking the switch
  clears the row. Restored to 100% and Room microphone afterwards.
- [ ] Still to do by hand: save and remove a key (`keyring-core` 1.1.0); Text size with
  Windows' *Text size* slider at 150%; the same checks on a Mac, where Text size is the only
  factor and the key is in the Keychain.
- [ ] The French and German What's new and the new description and feature words reviewed by
  the maintainer.

### Release and Store acceptance

- [x] Tag `v1.17.0` (annotated: "Live Translation & Subtitles v1.17.0") on the release PR's
  merge. The workflow ([run 46425578176](https://github.com/fmadore/Live-translation/actions/runs/46425578176))
  published the release on 30 November 2026 with `docs/release-1.17.0.md` and six assets: the
  bundle, both MSIX packages, the x64 installers and the disk image. It was the first tag run of
  the `vulkan-helper` job: each helper was built once, and `build` and both `msix` legs took
  them.
- [ ] Verify the bundle at **1.17.0.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled.
- [ ] **New address for the site, from 30 November 2026:** <https://live-translation.frederickmadore.com/>
  (Cloudflare CNAME to `fmadore.github.io`, `docs/CNAME`, HTTPS enforced). The old
  `fmadore.github.io/Live-translation/` addresses redirect to it. With this submission, set the
  Privacy URL to `https://live-translation.frederickmadore.com/privacy.html` and the Website to
  `https://live-translation.frederickmadore.com/` ([walkthrough](partner-center-walkthrough.md#pricing-and-properties));
  in App Store Connect, the Privacy Policy and Marketing URLs ([Mac](mac-app-store.md)). The
  publisher website in Partner Center's account settings, which winget shows, can follow.
  1.17.0's own privacy and Zoom guide links still point at GitHub, which keeps them; the next
  release opens the site's pages.
- [ ] ~~Submit `Live.Translation_1.17.0.msixbundle`~~ Not submitted: 1.17.1 goes in its place
  ([its handoff](#release-1171-handoff)). Planned: submit it in Partner Center with the 1.17.0 What's new,
  description sentence, feature line and certification notes ([store-listing.md](store-listing.md));
  the screenshots stay 1.16.1's. Rollout **gradual**, starting at 10%.
- [ ] **Mac:** 1.16.0 (build 9) is still *Waiting for Review* on 30 November 2026, a week after
  its submission. Upload 1.17.0 from its tag with the *Mac App Store* workflow once it is
  decided ([status](mac-app-store.md)).
- [ ] The open checks of the [1.16.1](#release-1161-handoff) and [1.16.0](#release-1160-handoff)
  handoffs carry over.

## Release 1.16.1 handoff

**Prepared on 24 November 2026** in the release PR and tagged `v1.16.1` on `f6aea72`; **live in
the Store** as 1.16.1.0, read with `Get-AppxPackage` on the maintainer's ARM64 PC on 30 November
2026 (SignatureKind Store); the submission and certification dates were not recorded. Before it,
the Store served **1.16.0.0**, read with `Get-AppxPackage` on the maintainer's ARM64 PC on
24 November 2026 (SignatureKind Store; [1.16.0's handoff](#release-1160-handoff)). Target app
version: **1.16.1**, MSIX **1.16.1.0**, in `Live.Translation_1.16.1.msixbundle`, with
`Live.Translation_1.16.1_aarch64.dmg` for the Mac.

**Why a patch release.** 1.16.0's release notes, its Store What's new and certification notes and
the roadmap all said Gemini subtitles used Google's VERBATIM mode, but the change was committed
after [#268](https://github.com/fmadore/Live-translation/pull/268) had merged and never reached
`main`: 1.16.0 still asks Gemini for SMART. Its captions no longer repeat the session (1.16.0
captions only what each cumulative final adds), but they come 15 to 30 seconds late, a repeated
sentence is dropped and spoken edits ("delete that") apply. 1.16.1 brings what 1.16.0 described.

Since `v1.16.0`:

- [#277](https://github.com/fmadore/Live-translation/pull/277): Gemini Transcribe on VERBATIM;
  a segment Gemini ends without a final keeps its interim text; the engine card and the
  filler-filter note say Gemini writes word for word (EN/FR/DE); the Gemini, privacy, export,
  caption-layout and usability docs follow (the privacy policy's effective date is unchanged:
  same audio, same recipient, same retention). Also the fallback engine's design note records
  the answers agreed on 23 November, and `AGENTS.md` asks for worktree and branch cleanup.
- [#280](https://github.com/fmadore/Live-translation/pull/280): found by trying Rehearse on
  Gemini before the tag. In continuous speech Transcribe Live cuts a segment every 8 to 11
  seconds and the audio at the cut reaches no text; the app now keeps the opening words of an
  interim its final leaves out, and puts back the space in run-together sentences. A new probe,
  `every_frame_of_continuous_speech`, prints every frame; the boundary losses are recorded in
  [the Gemini notes](gemini-live-api.md) and left open (cutting at real pauses on the client).
- Docs only: the guides and privacy policy in the home page's look
  ([#276](https://github.com/fmadore/Live-translation/pull/276)), new hero art
  ([#275](https://github.com/fmadore/Live-translation/pull/275)), the Mac App Store 1.16.0 record
  ([#274](https://github.com/fmadore/Live-translation/pull/274)) and a copy-edit round
  ([#278](https://github.com/fmadore/Live-translation/pull/278)).

**Changed under the surface:** no command, event, error id, capability, dependency or CSP
change. Two catalogue keys renamed (`design.geminiTranscribeSummary`, `usability.geminiVerbatim`).
The MSIX template, `bundle.config.json` and the package's capabilities are unchanged.

### Preparation

- [x] #277 merged on 24 November 2026 with CI green on Linux, Windows x64, Windows ARM64 and
  macOS.
- [x] **Live check, 24 November 2026:** `captions_across_three_passages_as_the_app_shows_them`
  (the production client through the real session runner, the maintainer's key): five captions,
  no repetition, each 3 to 5 seconds after its passage's audio; the segment Gemini ended without
  a final was kept from its interim text, missing "A" and "after the words", as on 23 November
  ([notes](gemini-live-api.md)).
- [x] **In the app, 24 November 2026:** Rehearse on Gemini in a local release build, before and
  after #280: captions within seconds, no repetition; words lost where Gemini cuts continuous
  speech ("every sentence is scribed", "Use this the overlay"), the run-together sentence
  spaced after #280.
- [x] The release PR ([#279](https://github.com/fmadore/Live-translation/pull/279)) merged on
  24 November 2026 as `f6aea72`, with the version bump in the seven files of
  [the route](#the-route), `CITATION.cff` (1.16.1, 24 November 2026) and
  `docs/release-1.16.1.md`; `npm run verify` and `npm run verify:rust` pass, and its CI passes.
- [ ] The French and German What's new sentences for 1.16.1 reviewed by the maintainer.

### Release and Store acceptance

- [x] Tag `v1.16.1` (annotated: "Live Translation & Subtitles v1.16.1") on the release PR's
  merge; the workflow published the release on 24 November 2026 with `docs/release-1.16.1.md`
  and six assets: the bundle, both MSIX packages, the x64 installers and the disk image.
- [x] **Exercised in a release build of the tag, 24 November 2026** (ARM64, run unpackaged under
  the Local Test identity, system audio from a synthesized talk; no DeepL): Whisper Base
  subtitles in English, French and German, with the model downloaded from the setup; Gemini
  translation into one language and into two with the original speech; the overlay in Fit
  window and Stable reading, moved, resized and locked; Transcript history saving, titling,
  search and bulk deletion; a marker; the *Zoom captions* dialog (opened only); the
  one-application capture mode (list not opened); the language picker; the interface in
  English, French and German. Nothing failed. The new [screenshots](store-screenshots/README.md)
  and the guide images come from these sessions.
- [ ] Verify the bundle at **1.16.1.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled.
- [ ] Submit `Live.Translation_1.16.1.msixbundle` in Partner Center with the 1.16.1 What's new
  and certification notes ([store-listing.md](store-listing.md)); the descriptions and features
  are 1.16.0's. Replace the screenshots in each language with the set captured from 1.16.1 on
  24 November 2026 ([store-screenshots](store-screenshots/README.md)), in filename order, with
  the unchanged captions. Rollout **gradual**, starting at 10%.
- [ ] **Mac:** 1.16.0 (build 9) is in App Review. Once it is decided, upload 1.16.1 from its tag
  with the *Mac App Store* workflow and submit it, or wait for the next feature release.
- [ ] The open checks of the [1.16.0](#release-1160-handoff) handoff carry over.

## Release 1.16.0 handoff

**Prepared on 23 November 2026** in the release PR and tagged `v1.16.0` on `52fe57c`; **live in
the Store** as 1.16.0.0, read with `Get-AppxPackage` on the maintainer's ARM64 PC on 24 November
2026 (SignatureKind Store). Its notes' Gemini VERBATIM line was wrong: see
[1.16.1](#release-1161-handoff). It replaced **1.15.0.0** ([1.15.0's handoff](#release-1150-handoff)). Target app
version: **1.16.0**, MSIX **1.16.0.0**, in `Live.Translation_1.16.0.msixbundle`, with
`Live.Translation_1.16.0_aarch64.dmg` for the Mac and the Mac App Store build uploaded from the
tag. What's new and the certification notes' first paragraph cover the changes since 1.15.0; the
descriptions, the cloud-subtitles feature line and the certification notes' *Optional cloud
features* add OpenAI subtitles and the fallback to Whisper ([store-listing.md](store-listing.md),
[what changed](store-listing-next.md#what-1160-adds)).

Since `v1.15.0`:

- [#266](https://github.com/fmadore/Live-translation/pull/266): OpenAI subtitles through
  `gpt-live-transcribe` on Realtime transcription, as provider `openai-transcribe`, on the one
  OpenAI key, at $1.02 an hour ([notes](openai-transcribe-api.md)). Also a cross-engine fix: on a
  fresh start (Start, or Resume after a pause), audio captured while the socket opens is kept in
  the bounded backlog and sent in order, instead of being dropped as a stall's backlog.
- [#268](https://github.com/fmadore/Live-translation/pull/268): Gemini Transcribe captions only
  what each SMART final adds, since SMART's cumulative finals made every caption since 1.4.0
  repeat the session so far (the move to VERBATIM described here was left off `main` and ships
  in [1.16.1](#release-1161-handoff)). With
  [#249](https://github.com/fmadore/Live-translation/issues/249): OpenAI noise reduction by source
  (`far_field` for the microphone, none for system audio) and a spoken language for Gemini
  Transcribe (71 languages, BCP-47).
- [#270](https://github.com/fmadore/Live-translation/pull/270) and
  [#271](https://github.com/fmadore/Live-translation/pull/271): one `SourceSlot` per source, then
  continuing a cloud source with offline Whisper inside the running session
  ([#248](https://github.com/fmadore/Live-translation/issues/248),
  [design note](decisions/2026-11-23-fallback-engine.md)); the cost estimate becomes a ledger.
- [#272](https://github.com/fmadore/Live-translation/pull/272): marker-only transcripts kept
  through close, recovery, history and export; Stop interrupts a pending switch; a failed switch
  on a reconnecting source retires it, worded as the switch's failure when the model loaded;
  costs per track by engine and pause; the overlay's caption language per track.
- The [20 November audit](https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md#the-20-november-audit):
  [#257](https://github.com/fmadore/Live-translation/pull/257) (microphone unplug, Test audio
  panic, overlay placement, the macOS audio hint),
  [#258](https://github.com/fmadore/Live-translation/pull/258) (Whisper in unspaced scripts, the
  Vulkan helper's crash report), [#259](https://github.com/fmadore/Live-translation/pull/259)
  (tests, the release workflow's asset check, cleanups, privacy wording),
  [#260](https://github.com/fmadore/Live-translation/pull/260) (History deletes, the Whisper model
  list, reduced motion, interface polish),
  [#261](https://github.com/fmadore/Live-translation/pull/261) (echo filter, DeepL and Mistral
  turn closing, one table of sentence ends).
- Docs: the public home page on GitHub Pages
  ([#264](https://github.com/fmadore/Live-translation/pull/264)), Soniox notes
  ([#263](https://github.com/fmadore/Live-translation/pull/263)), a copy-edit round
  ([#265](https://github.com/fmadore/Live-translation/pull/265)) and the rule to keep the docs site
  current ([#269](https://github.com/fmadore/Live-translation/pull/269)).
- Dependencies: `url` 2.5.9 (#256, RUSTSEC-2026-0592), `cookie` 0.18.3 (#267,
  RUSTSEC-2026-0594), the npm dev group (#255), `taiki-e/install-action` 2.90.5 (#254).

**Changed under the surface:** one new command, `switch_source_engine`, in `lib.rs`,
`command_names.rs` and the operator capability only (`src-tauri/capabilities/operator.json`); a
test pins that `overlay.json` never gets it. One new error id, `error.sessionFallback`, in
`errors.rs` and the three catalogues. One new `Provider` value, `openai-transcribe`, on both sides
of the contract, sharing the `openai-api-key` credential; `StatusUpdate` gains an optional
`engine`. No new Rust or npm dependency. The CSP keeps `connect-src 'self'`. The MSIX template,
`bundle.config.json` and the package's capabilities are unchanged (pinned by
`src/lib/msixIdentity.test.ts`). The [privacy policy](privacy.md) is effective 23 November 2026
(OpenAI as a recipient of subtitle audio and the names-and-terms list; where the list goes).

### Preparation

- [x] #257–#272 merged by 23 November 2026, each with CI green on Linux, Windows x64, Windows
  ARM64 and macOS.
- [x] The release PR merged, with the version bump in the seven files of
  [the route](#the-route), `CITATION.cff` (1.16.0, 23 November 2026) and
  `docs/release-1.16.0.md`; `npm run verify` and `npm run verify:rust` pass, and its CI passes,
  the macOS lane included.
- [ ] **By hand, never tried before the tag** (the pull requests' own lists): a real provider
  failure mid-session (a spent quota or a revoked key) and the banner's click; an outage of more
  than 30 seconds, then the click; Stop during a slow model load; an OpenAI subtitles session
  past the 60-minute handover and a quiet system source for several minutes; Gemini subtitles in
  a real room, with and without a spoken language; the first words after Start with each cloud
  engine; an unplugged USB microphone; an overlay on an unplugged projector.
- [ ] The French and German sentences new in 1.16.0 (What's new, the descriptions' and feature
  line's changes, the certification notes) reviewed by the maintainer.
- [ ] Partner Center limits rechecked ([walkthrough](partner-center-walkthrough.md)).

### Release and Store acceptance

- [x] Tag `v1.16.0` (annotated: "Live Translation & Subtitles v1.16.0") on the release PR's
  merge; the workflow publishes the release with `docs/release-1.16.0.md`, the bundle and the
  disk image attached.
- [ ] Verify the bundle at **1.16.0.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled.
- [ ] The open checks of the [1.15.0](#release-1150-handoff), [1.14.0](#release-1140-handoff),
  [1.13.1](#release-1131-handoff) and [1.13.0](#release-1130-handoff) handoffs apply to 1.16.0.
- [x] Submit `Live.Translation_1.16.0.msixbundle` in Partner Center with the 1.16.0 copy
  ([walkthrough](partner-center-walkthrough.md)); live by 24 November 2026 (submission date and
  rollout not recorded).
- [x] **Mac:** the 1.16.0 build uploaded from its tag (build 9, run 45222738780) and submitted
  for review on 23 November 2026, after 1.13.1 was withdrawn from a twelve-day wait
  ([status](mac-app-store.md#status-22-december-2026)); release automatic once approved.
- [ ] **Mac, TestFlight:** the system-wide keys in the sandbox, and continuing with Whisper after
  a cloud source ends.
- [ ] Partner Center *Website* (and *Support*, if wanted) and the App Store Connect *Marketing
  URL* switched to <https://fmadore.github.io/Live-translation/>, carried over from 1.15.0's
  handoff; the repository homepage already points there.

## Release 1.15.0 handoff

**Tagged and published on GitHub on 17 November 2026** (`v1.15.0` at `cd0289b`); **live in the
Store** as 1.15.0.0, read with `Get-AppxPackage 49346FMadore.LiveTranslationSubtitles` on the
maintainer's ARM64 PC on 23 November 2026 (Version 1.15.0.0, SignatureKind Store). The
submission and certification dates and the rollout were not recorded; the checks below that stay
unticked were not recorded as done and stay open against the Store build. No 1.15.0 Mac build was
uploaded. 1.16.0 follows it ([handoff](#release-1160-handoff)). It replaced **1.14.0.0**
([1.14.0's handoff](#release-1140-handoff)).
Target app version: **1.15.0**, MSIX **1.15.0.0**, in `Live.Translation_1.15.0.msixbundle`, with
`Live.Translation_1.15.0_aarch64.dmg` for the Mac. What's new and the certification notes' first
paragraph cover the changes since 1.14.0; the descriptions' fifth and sixth paragraphs and three
feature lines add the operator tools ([store-listing.md](store-listing.md),
[what changed](store-listing-next.md#what-1150-adds)).

Since `v1.14.0`:

- [#227](https://github.com/fmadore/Live-translation/pull/227): the
  [16 November app review](app-review-2026-11-16.md) and what followed it. Operator features: a
  spending guard for cloud engines (idle pause, cost and duration warnings, all off by
  default), Add marker (Ctrl+Shift+M), Find in the live transcript (Ctrl+F), a notice on the
  overlay for breaks, and opt-in system-wide Pause and Show/hide overlay keys
  (Ctrl+Alt+Shift+P/O, `src-tauri/src/hotkeys.rs`, through `tauri-plugin-global-shortcut`);
  a new-version notice for copies without package identity
  ([#217](https://github.com/fmadore/Live-translation/issues/217), `src-tauri/src/update.rs`).
  Fixes B1–B12 and U1–U5 of the review: four overlay rows that each show a line, with a notice
  when captions are drawn smaller; DeepL keeping concluded text, showing the next sentence's
  start and draining at Pause and Stop; the echo filter by session time; the pre-flight's stream
  count and first-run Download button; a capped retry for a provider that closes each
  connection as it opens; a loopback format refused at open; the Vulkan helper's write timeout.
  CI: the Windows Vulkan helper cached, guarded smoke tests, pins for the CSP, the MSIX
  identity and 1.14.0's stored settings.
- Dependencies: vite (#226), jsdom 31.0.1 (#215), typescript-eslint 8.72.2 and `rust-version`
  1.100 (#225), the Rust toolchain 1.100.0, and prettier 3.10.1 in the release PR (superseding
  Dependabot's 3.10.0 in #228).
- [#229](https://github.com/fmadore/Live-translation/pull/229): the release PR (version bump,
  Store copy and docs).
- [#230](https://github.com/fmadore/Live-translation/pull/230): Mistral keeps a quiet source
  open with 100 ms of silence after 10 seconds without audio (Mistral ends a session after
  30 idle seconds, code 3401), and reconnects when its recogniser dies (code 3800,
  `EngineDeadError`) or a 3401 still arrives
  ([Mistral notes](mistral-realtime-api.md#errors-and-the-end-of-a-session)).
- [#231](https://github.com/fmadore/Live-translation/pull/231): History selects several saved
  sessions to delete or save to a folder at once, with one counted confirmation; a batch export
  never overwrites a file and reports each item that failed.

**Changed under the surface:** eight new commands, five for the update check (`update_status`,
`check_for_update`, `set_update_checks`, `skip_update_version`, `open_release_page`),
`set_global_shortcuts`, and `delete_histories` and `export_transcripts` for History's
selection (#231), each in `lib.rs`, `command_names.rs` and the operator capability
(`src-tauri/capabilities/operator.json`); the overlay gains none, and no window is granted the
global-shortcut plugin's own commands (a test in `command_names.rs` says so). Markers, Find,
the overlay notice and the spending guard need no new command. No new error id: the two batch
commands report each failed item as `{ item, error }` (`ItemFailure` in `errors.rs`), a batch
export's failures with `error.transcriptWrite`. The CSP keeps
`connect-src 'self'`: the update check is made by the core, to `api.github.com` only, with a
User-Agent of the app's name and version. One new Rust dependency, `tauri-plugin-global-shortcut`
(with `global-hotkey`). The MSIX template, `bundle.config.json` and the package's capabilities
are unchanged, now pinned by `src/lib/msixIdentity.test.ts`. The
[privacy policy](privacy.md) changed in #227 (effective 16 November 2026).

### Preparation

- [x] #227 merged (17 November 2026), with every CI lane green on Linux, Windows x64, Windows
  ARM64 and macOS.
- [ ] The release PR merged, with the version bump in the seven files of
  [the route](#the-route), `CITATION.cff` (1.15.0, 17 November 2026), `docs/release-1.15.0.md`
  and prettier 3.10.1; its CI passes, the macOS lane included.
- [ ] **Windows hardware:** nothing in #227 had run on Windows when it was merged. Before the
  tag, on a Local Test or sideloaded build: the system-wide keys over full-screen PowerPoint and
  the refusal line when another app holds a combination; four overlay rows on a projector and
  the "drawn smaller" notice; Find, with Ctrl+F keeping WebView2's own find bar shut and the
  highlight in contrast themes; a marker in the transcript, an export and the history; the
  overlay notice, with reduced motion on; the spending guard's idle pause and one warning; Both
  sources with local Whisper under a backlog (the echo filter); Narrator on the guard notice,
  the find count, marker headings and the update line.
- [ ] **Update notice** (#217's acceptance criteria): the NSIS or MSI copy asks from the second
  launch and shows the notice once turned on; the Store MSIX and a sideloaded MSIX show nothing
  and send nothing, read with a proxy.
- [ ] The French and German sentences new in 1.15.0 (What's new, the descriptions' new
  sentences, three feature lines, the certification notes) reviewed by the maintainer; the
  German listing still awaits a native speaker's review.
- [x] Partner Center limits: What's new EN 1,237, FR 1,494, DE 1,451 of 1,500 characters (recounted 20 November 2026,
  with #231's sentence); feature
  lines 4, 12 and 14 at most 154 of 200; the descriptions at most 6,965 of 10,000; the
  certification notes' first paragraph is 1,646 characters, with no limit recorded.

### Release and Store acceptance

- [x] Tag `v1.15.0` (annotated: "Live Translation & Subtitles v1.15.0") pushed on 17 November
  2026 at `cd0289b`, the merge of #231, which followed the release PR (#229) and #230; the
  workflow published the release with `docs/release-1.15.0.md`, the bundle and the disk image
  attached.
- [ ] Verify the bundle at **1.15.0.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled (`spctl -a -t open --context context:primary-signature -v`, `xcrun stapler validate`).
- [ ] The open checks of the [1.14.0](#release-1140-handoff), [1.13.1](#release-1131-handoff) and
  [1.13.0](#release-1130-handoff) handoffs (maintainer test on Windows, WACK, sideload and
  accessibility checks, the Store screenshots decision) apply to 1.15.0.
- [ ] The published privacy page reads "23 November 2026" (#246 corrected the names-and-terms
  wording after the 16 November version #227 published).
- [ ] **Public home page** ([#252](https://github.com/fmadore/Live-translation/issues/252)):
  once `docs/index.html` is on `main`, open <https://fmadore.github.io/Live-translation/> and
  follow every link on it on the published site (`src/lib/docsLinks.test.ts` only checks that the
  files exist). Then the maintainer switches the URLs: the repository homepage
  (`gh repo edit fmadore/Live-translation --homepage https://fmadore.github.io/Live-translation/`);
  in Partner Center, *Website* (and *Support*, if it should be the page rather than GitHub Issues,
  which the page's Support link leads to) in the
  [walkthrough's table](partner-center-walkthrough.md); in App Store Connect, the *Marketing URL*
  (and the *Support URL* on the same terms) of the [Mac listing](mac-app-store.md). Update those
  two documents with what was chosen, then close #252. The page carries no Buy Me a Coffee link,
  so it can be linked from the Mac listing (App Review 3.1.1).
- [ ] Submit `Live.Translation_1.15.0.msixbundle` in Partner Center with the 1.15.0 copy
  ([walkthrough](partner-center-walkthrough.md)); rollout **gradual**, starting at 10%.
- [ ] **Mac:** once 1.13.1's App Review is settled (still in review on 17 November 2026), the
  [Mac App Store steps](mac-app-store.md#each-version) with the 1.15.0 build from its tag, as the
  next version (1.14.0 was not uploaded); on TestFlight, the system-wide keys work in the
  sandbox and macOS asks for no permission.

## Release 1.14.0 handoff

**Tagged and published on GitHub on 13 November 2026; live in the Store** as 1.14.0.0, read with
`Get-AppxPackage` on the maintainer's ARM64 PC on 17 November 2026 (SignatureKind Store). The
submission and certification dates and the rollout were not recorded; the checks below that
stay unticked were not recorded as done and stay open against the Store build. 1.15.0 follows it
([handoff](#release-1150-handoff)). It replaced **1.13.1.0**, read in the Store on 13 November
2026 ([1.13.1's handoff](#release-1131-handoff)).
Target app version: **1.14.0**, MSIX **1.14.0.0**, in `Live.Translation_1.14.0.msixbundle`, with
`Live.Translation_1.14.0_aarch64.dmg` for the Mac. What's new and the certification notes' first
paragraph cover the changes since 1.13.1; the descriptions, the fourth feature line and the
certification notes' *Optional cloud features* add DeepL ([store-listing.md](store-listing.md),
[what changed](store-listing-next.md#what-1140-adds)).

Since `v1.13.1`:

- [#220](https://github.com/fmadore/Live-translation/pull/220): DeepL (DeepL Voice API, DeepL SE)
  as a fourth cloud engine, for live translation only, into 42 caption languages
  ([DeepL notes](deepl-voice-api.md)). Voice is on DeepL's paid API only: a free key (ending in
  `:fx`) is refused when saved and again at Start (`error.deeplPaidPlan`), with no request made.
  Marked **experimental** in the engine picker: built from DeepL's documentation and tested
  against its documented messages and loopback servers, but never run against the live API. The
  shared realtime runner gains three hooks (a preparation step before each connection, an
  optional setup message, a keepalive), no-ops for Gemini, OpenAI and Mistral, whose wire output
  is unchanged. Privacy policy effective 11 November 2026, naming DeepL.
- `1d9a5b6`: Mistral's "Timeout waiting for response from streaming transcription" (code 3804),
  seen in a live stream on 11 November 2026, now reconnects like 3803 instead of stopping the
  source.
- [#221](https://github.com/fmadore/Live-translation/pull/221): with both sources, an overlay
  strip sized for one source (160 px at 150 %, font 52) left each row too shallow for one line,
  so the Room and Remote labels showed over empty rows; rows are now drawn at the largest size
  that fits, down to 20 px. Reported from a real Zoom meeting with Mistral subtitles. The release
  PR is merged after #221.

**Changed under the surface:** no new command or permission; the CSP (`tauri.conf.json`), both
windows' capabilities and `command_names.rs` are unchanged since `v1.13.1`; DeepL goes through
the existing session and key commands as a new `Provider` value (`deepl`, on both sides of the
contract). One new error id, `error.deeplPaidPlan`, in `errors.rs` and the three catalogs. One
new credential, `deepl-api-key`, in Credential Manager or the Keychain. No new Rust or npm
dependency (`Cargo.lock` and `package-lock.json` change only in the version). The MSIX template,
`bundle.config.json` and the package's contents are unchanged. The
[privacy policy](privacy.md) changed in #220 (effective 11 November 2026, DeepL named as a
recipient).

### Preparation

- [x] #220 merged; `1d9a5b6` on `main`.
- [x] #221 merged, then the release PR (#222), which carries the version bump in the seven files of
  [the route](#the-route) and `CITATION.cff` (1.14.0, 13 November 2026) and
  `docs/release-1.14.0.md`.
- [ ] The release PR's CI passes, the macOS lane included (nothing in it is platform-specific,
  and none of it has been tried on a Mac).
- [x] **DeepL:** the maintainer decided on 13 November 2026 to submit 1.14.0 with DeepL untested
  against the live API and labelled experimental, as the app and the copy say. A live session
  with a key from a paid DeepL API plan (the ignored `live_probe`, then real speech in the app)
  is still owed, checking what [the DeepL notes](deepl-voice-api.md) list as unverified.
- [ ] **Overlay:** both sources in a 160 px strip on the installed package: each row shows a
  line in Fit window, Compact and Stable reading.
- [ ] The French and German sentences new in 1.14.0 (What's new, the descriptions' DeepL
  sentences, the fourth feature line, the certification notes) reviewed by the maintainer; the
  German listing still awaits a native speaker's review.
- [ ] Partner Center limits: What's new EN 588, FR 709, DE 718 of 1,500 characters (counted in
  [store-listing.md](store-listing.md)); feature line 4 EN 130, FR 144, DE 153 of 200; the
  certification notes' first paragraph is 1,009 characters, with no limit recorded.

### Release and Store acceptance

- [x] Tag `v1.14.0` (annotated: "Live Translation & Subtitles v1.14.0") on the merge of the release
  PR (`6a92c6e`) and push it, done 13 November 2026; the workflow publishes the release with `docs/release-1.14.0.md` once the bundle
  and the disk image are attached.
- [ ] Verify the bundle at **1.14.0.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled (`spctl -a -t open --context context:primary-signature -v`, `xcrun stapler validate`).
- [ ] The open checks of the [1.13.1](#release-1131-handoff) and [1.13.0](#release-1130-handoff)
  handoffs (maintainer test on Windows, WACK, sideload and accessibility checks, the Store
  screenshots decision) apply to 1.14.0.
- [ ] The published privacy page reads "11 November 2026" and names DeepL.
- [x] Submit `Live.Translation_1.14.0.msixbundle` in Partner Center with the 1.14.0 copy
  ([walkthrough](partner-center-walkthrough.md)): live as 1.14.0.0 by 17 November 2026; the
  rollout chosen was not recorded.
- [ ] **Mac:** not uploaded. 1.13.1 was still in App Review on 17 November 2026, so the next Mac
  build is 1.15.0 ([its handoff](#release-1150-handoff)).

## Release 1.13.1 handoff

**Tagged and published on GitHub on 11 November 2026; live in the Store** as 1.13.1.0, read with
`Get-AppxPackage` on the maintainer's ARM64 PC on 13 November 2026 (SignatureKind Store). The
submission and certification dates and the rollout were not recorded; the checks below that
stay unticked were not recorded as done and stay open against the Store build. 1.14.0 follows it
([handoff](#release-1140-handoff)). 1.13.0 was tagged and published on GitHub on 10 November 2026
and **never submitted**; 1.13.1 replaced it, as 1.7.1 once replaced 1.7.0, and replaced 1.12.0.0
in the Store. Target app version: **1.13.1**, MSIX **1.13.1.0**, in
`Live.Translation_1.13.1.msixbundle`, with `Live.Translation_1.13.1_aarch64.dmg` for the Mac.
What's new and the certification notes still cover everything since 1.12.0, now with one
sentence on 1.13.1's own fixes ([store-listing.md](store-listing.md),
[what changed](store-listing-next.md#what-1131-adds)).

1.13.1 is the Mac app's first run on a real Mac (an M2 Mac mini on macOS 26.7.3, direct and
sandboxed builds; [macOS notes](macos.md#first-run-1011-november-2026)) and its fixes:

- [#218](https://github.com/fmadore/Live-translation/pull/218): Stop no longer hangs while the
  System Audio Recording question is unanswered, and on Windows too a local Whisper source no
  longer waits on a capture thread Stop has given up on (`ActiveSession::abandoned`); a refused
  permission is flagged while something plays (`AudioLevel.silenced`, new optional field on both
  sides of the contract); no microphone, a closed application and a disconnected output each get
  their own error id (`error.micNone`, `error.applicationClosed`, `error.outputDisconnected`), on
  both systems; no single-instance plugin in the App Sandbox; RAUMMIKROFON on one line in
  WebKit; the hidden date input no longer overflows; README: CMake for a Mac build.
- The overlay as a non-activating panel on macOS, so it stays over full-screen apps; the audio
  test's macOS wording; the app's own tap devices left out of device lists. Gemini was tried in
  both Mac builds.
- [#214](https://github.com/fmadore/Live-translation/pull/214): two npm dev-dependency updates.
- The Mac App Store screenshots, English, in
  [store-screenshots/mac/en](store-screenshots/README.md#mac-app-store).

**Changed under the surface:** no new command or permission; the CSP and both windows'
capabilities are unchanged since `v1.13.0`. Three new error ids in `errors.rs` and the catalogs.
The MSIX template, `bundle.config.json` and the package's contents are unchanged. For macOS
only, `objc2-app-kit` gains its `NSPanel` feature. The [privacy policy](privacy.md) needs no
change: nothing new is sent or kept.

### Preparation

- [x] #218 merged; the overlay, wording and device-list fixes and the screenshots in the release
  PR, which carries the version bump in the seven files of [the route](#the-route) and
  `CITATION.cff` (1.13.1, 11 November 2026) and `docs/release-1.13.1.md`.
- [ ] The release PR's CI passes, the Windows lanes included (the typed capture errors touch
  `windows_impl` and `applications.rs`, which the branch could not compile on a Mac).
- [ ] The French and German sentences new in 1.13.1 (What's new, the certification notes, the
  macOS strings in `i18n/mac.ts`) reviewed by the maintainer.
- [ ] Partner Center limits: What's new EN 1,175, FR 1,354, DE 1,330 of 1,500 characters
  (counted in [store-listing.md](store-listing.md)); the certification notes' first paragraph
  is 1,411 characters, with no limit recorded.

### Release and Store acceptance

- [x] Tag `v1.13.1` (annotated: "Live Translation & Subtitles v1.13.1") on the merge of the release
  PR and push it; the workflow publishes the release with `docs/release-1.13.1.md` once the bundle
  and the disk image are attached. Tagged 11 November 2026; the release was published the same
  day with the bundle and the disk image.
- [ ] Verify the bundle at **1.13.1.0** with the [1.8.0 checks](#release-180-handoff), plus
  `whisper-vulkan.exe` and `models/ggml-silero-v5.1.2.bin` in both packages; the disk image signed
  and stapled (`spctl -a -t open --context context:primary-signature -v`, `xcrun stapler validate`).
- [ ] The open checks of the [1.13.0 handoff](#release-1130-handoff) (maintainer test on Windows,
  WACK, sideload and accessibility checks, the Store screenshots decision) apply to 1.13.1.
- [ ] Submit `Live.Translation_1.13.1.msixbundle` in Partner Center with the 1.13.1 copy
  ([walkthrough](partner-center-walkthrough.md)); rollout **gradual**, starting at 10%. It was
  submitted and is live (read 13 November 2026); the date and the rollout were not recorded.
- [x] **Mac:** the [Mac App Store steps](mac-app-store.md#each-version) with the 1.13.1 build from
  its tag and the screenshots in `store-screenshots/mac/en`; not the 5 November upload. Submitted,
  and in App Review on 13 November 2026 (the maintainer); the dates were not recorded.

## Release 1.13.0 handoff

**Tagged and published on GitHub on 10 November 2026; never submitted: 1.13.1 replaces it
([handoff](#release-1131-handoff)).** Its open checks carry over to 1.13.1. The Store then served **1.12.0.0**, live as reported by
the maintainer on 10 November 2026; the submission and certification dates were not recorded
([1.12.0's handoff](#release-1120-handoff)). Target app version: **1.13.0**, MSIX **1.13.0.0**,
in `Live.Translation_1.13.0.msixbundle`, with `Live.Translation_1.13.0_aarch64.dmg` for the Mac.
What's new and the certification notes cover the changes since 1.12.0. What 1.12.0 brought to
the listing (the Zoom privacy section, the trademark line, the certification notes' Zoom
paragraph) is already in the Store and stays.

1.13.0 adds the Mac app, a faster and quieter local Whisper, and the fixes of a review:

- [#202](https://github.com/fmadore/Live-translation/pull/202) (for
  [#195](https://github.com/fmadore/Live-translation/issues/195)): **the macOS app** for Apple
  silicon, macOS 15 and later, with Core Audio taps for system audio and one application, the
  Keychain, the menu bar, macOS's words in all three languages and ⌘ shortcuts; a notarised disk
  image built by the release workflow, and a free Mac App Store build uploaded by its own
  workflow. In the same PR: **the question asked once for each cloud provider** before audio is
  first sent to it, on both systems. [#204](https://github.com/fmadore/Live-translation/pull/204)
  moved the macOS jobs to macOS 26 with Xcode 26. Not run on a real Mac
  ([macOS notes](macos.md)).
- [#208](https://github.com/fmadore/Live-translation/pull/208): **Whisper on the graphics
  processor** (Metal on a Mac; on Windows, Vulkan in the `whisper-vulkan.exe` helper, with
  Snapdragon PCs kept on the processor), **bundled speech detection** (Silero VAD), the **loop
  and credit filters** and **Large v3 Turbo** (547 MiB, transcription only), with *Use the
  graphics processor* under the model ([local Whisper](local-whisper.md#graphics-processor)).
- [#193](https://github.com/fmadore/Live-translation/pull/193): the **names-and-terms list** also
  goes to Gemini Transcribe (`customVocabulary`) and to local Whisper as its decoder prompt, cut
  to the terms that fit.
- [#212](https://github.com/fmadore/Live-translation/pull/212): with Both sources, **Leave out
  the call heard by the room mic**, off by default; the setup says where the latest Whisper
  session decoded and why the graphics processor could not be used.
- [#213](https://github.com/fmadore/Live-translation/pull/213), open, from this branch: the
  fixes of the [10 November app review](app-review-2026-11-10.md) (B1–B19, A1, A2, V1–V4,
  E1–E5, S1–S9, C2–C7), including no rehearsal captions in a Zoom share, close frames read and
  reported, a Start that cannot be pressed no longer looking pressable, and the release
  workflow's CI gate, `msix` without `build` and one compiler action.
- [#211](https://github.com/fmadore/Live-translation/pull/211): the Rust crates on the 2024
  edition, and `AGENTS.md`. [#210](https://github.com/fmadore/Live-translation/pull/210): daily
  download and visit statistics on the `stats` branch (repository only).
- Dependabot: [#196](https://github.com/fmadore/Live-translation/pull/196)–[#200](https://github.com/fmadore/Live-translation/pull/200),
  [#205](https://github.com/fmadore/Live-translation/pull/205)–[#207](https://github.com/fmadore/Live-translation/pull/207)
  (tokio 1.54.1 and other patch releases), and the npm overrides of minimatch and glob
  ([#201](https://github.com/fmadore/Live-translation/pull/201)). The review's C7 brought wasapi
  0.27, rfd 0.18 and sha2 0.11.

**Changed under the surface:**
- **One new operator command, `support_link_allowed`** (`src-tauri/src/support.rs`), in
  `command_names.rs` and `capabilities/operator.json`: it answers false only in the Mac App
  Store build, which hides the support link. The overlay's capability is unchanged since
  `v1.12.0`, and the CSP is unchanged. One new event, `whisper-engine`, tells the operator
  window where each Whisper source decodes.
- **New files in the Windows packages and installers:** `whisper-vulkan.exe` beside
  `live-translation.exe`, declared as a sidecar in `tauri.vulkan.conf.json`, which only release
  and MSIX builds lay in; and `models/ggml-silero-v5.1.2.bin` (885,098 bytes, 864 KiB), through
  the new `resources/models/*` entry in `tauri.conf.json`. The release workflow's `msix` job
  refuses a package that lacks either. The helper is started only by the app, put in a job
  object that ends it with the app, reads audio only through standard input, and opens no
  network connection.
- **The package still declares only `runFullTrust` and `microphone`:**
  `AppxManifest.xml.template` and `bundle.config.json` are unchanged since `v1.12.0` (and the
  template since `v1.11.0`).
- **Cargo:** `src-tauri` is a workspace with `whisper-vulkan` as its second package (whisper-rs
  with its `vulkan` feature, serde, serde_json and sha2, all already in the app's graph); the
  edition is 2024. For Windows no crate was added: wasapi 0.26 → 0.27, rfd 0.17.2 → 0.18.0 and
  sha2 0.10 → 0.11, and `windows-sys` gained the `Win32_Security` and
  `Win32_System_JobObjects` features for the job object. For macOS only: whisper-rs with
  `metal`, libc and the `objc2` crates for AppKit and Core Audio.
- **New macOS configuration** (no effect on Windows): `tauri.macos.conf.json`,
  `tauri.appstore.conf.json` and the entitlements under `src-tauri/macos/`.
- **The release workflow** now builds the Vulkan helper, the signed and notarised disk image in
  a `macos` job that `bundle` waits on, and the package-content check (#202, #208); #213 adds
  the CI gate on the tagged commit, `msix` without `build`, the shared compiler action and the
  helper's version in `prepare`. **None of these has run on a tag yet.**
- **New for the Store:** a second executable and a bundled model in the package, and a question
  before audio first goes to a cloud provider, which the certification notes describe. See
  [store-listing-next.md](store-listing-next.md).

The [privacy policy](privacy.md) needs no change for 1.13.0. Its effective date is 5 November
2026 and it already covers what 1.13.0 sends and keeps: the macOS app (Keychain, *System Audio
Recording*, the Mac App Store sandbox and container), the per-provider question and the answer
kept on the device, names and terms sent to Gemini subtitles and kept local with Whisper, and
the Vulkan helper, reached only through the computer's own memory. Its *Preferences* paragraph
still says "the names and terms entered for Mistral subtitles", which remains true but no longer
names the other engines: an editorial change for the maintainer, without a new date.
[GitHub release copy](release-1.13.0.md) · [EN/FR/DE Store fields](store-listing.md) ·
[Partner Center walkthrough](partner-center-walkthrough.md) ·
[Mac App Store steps](mac-app-store.md).

### Preparation and validation

- [x] #193, #202, #204, #208, #211 and #212 merged, with the dependency updates #196–#201 and
  #205–#207.
- [ ] [#213](https://github.com/fmadore/Live-translation/pull/213) (`fix/review-2026-11-10`, the
  10 November review's fixes and these docs) reviewed and merged after all its CI jobs pass,
  including the macOS lanes and the helper's, which the branch could not compile locally.
- [x] 1.12.0's Store status recorded: live as 1.12.0.0, reported by the maintainer on
  10 November 2026, in [1.12.0's row](#release-history) and section below, and in README,
  ROADMAP and docs/README.
- [x] **Version bump** in the release PR, in the seven files of [the route](#the-route):
  `package.json`, `src-tauri/Cargo.toml`, `src-tauri/whisper-vulkan/Cargo.toml` and
  `src-tauri/tauri.conf.json`; the `live-translation` and `whisper-vulkan` entries of
  `src-tauri/Cargo.lock`, the root entries of `package-lock.json`; and `version` and
  `date-released` in `CITATION.cff`, set to 1.13.0 and the tag date. `npm test` checks that they
  agree. Commit as `chore(release): 1.13.0` with `docs/release-1.13.0.md`, and replace "Not yet
  tagged" in [release-notes.md](release-notes.md) with the tag date. Done on 10 November 2026,
  the tag date.
- [x] Lockfiles: nothing changes besides the root version lines (`git diff --text`).
- [ ] Validation of the release branch: `npm run test:coverage`, `check`, `lint`, `knip`,
  `format:check`, `check:languages`, `build` and `test:style`; `cargo fmt --check`, Clippy with
  `-D warnings` and `cargo test --locked`. Record the counts here.
- [ ] **Validation tag, before the real tag.** The release workflow's macOS disk image, Vulkan
  helper build, package-content check, CI gate on the tagged commit, `msix` without `build` and
  shared compiler action have never run in a release (review item C1). Push a hyphenated tag
  such as `v1.13.0-validation.1` on a commit that carries the 1.13.0 version and that CI has
  passed on (the release PR's head): `prepare` accepts `v<version>-<suffix>` and the workflow
  builds every asset into a **draft prerelease that is never published**. This is a one-off
  rehearsal of the workflow for this release, the maintainer's decision; it is not a release
  candidate of the app, and the convention of tagging `vX.Y.Z` straight from the release merge
  stands. Check that every job passes, that both MSIX packages list `whisper-vulkan.exe` and
  `models/ggml-silero-v5.1.2.bin`, and that the disk image is attached, signed and stapled
  (`spctl -a -t open --context context:primary-signature -v` and `xcrun stapler validate` on a
  Mac, if one is at hand). Then delete the draft and the tag:
  `gh release delete v1.13.0-validation.1 --yes`, `git push origin --delete
  v1.13.0-validation.1` and `git tag -d v1.13.0-validation.1`. Not done: the maintainer
  asked for `v1.13.0` to be tagged directly on 10 November 2026, so these steps run for the
  first time on the release itself; a job that fails leaves the release a draft.
- [ ] The Store fields are within Partner Center's limits. Counted when drafted (characters in
  each block, line breaks included), not yet checked in Partner Center: What's new EN 1,043,
  FR 1,200, DE 1,177 of 1,500; 20 of 20 features, the longest 135 of 200 (FR); descriptions
  EN 5,050, FR 6,071, DE 5,621 of 10,000; short descriptions 264, 268 and 265 of 270; additional
  requirements, the longest 170 of 200; certification notes 8,488 (no limit is recorded in these
  documents). French What's new is the closest to its limit.
- [ ] The French and German sentences new in 1.13.0 (What's new, the offline-subtitles
  paragraph, names and terms, the question before audio is sent, the feature lines and the
  requirements line) reviewed by the maintainer.
- [ ] Update the version-bound guides in the release PR, as 1.12.0's did:
  [partner-center-walkthrough.md](partner-center-walkthrough.md),
  [microsoft-store.md](microsoft-store.md) and [packaging-msix.md](packaging-msix.md) (prepared
  for 1.13.0 on this branch; check them against the merge); README, ROADMAP and docs/README once
  tagged.

### Testing

- [ ] **Maintainer test** of the side-by-side Local Test build of the release merge (ARM64, and
  x64 where a PC is at hand), **before the tag**, from the
  [10 November review's hand checks](app-review-2026-11-10.md#10-notes-from-doing-it) and the
  open points of [local Whisper](local-whisper.md#graphics-processor):
  - **Graphics processor:** on a PC with a usable card, the setup and the log name it
    (`Whisper model loaded device=vulkan: …`); with *Use the graphics processor* off, `cpu`; on
    a Snapdragon, the processor. Time the same speech with the switch on and off (speed has not
    been measured). A window that fails is retried once, then the session moves to the
    processor; quitting during a hung model load does not wait on it; the stage and the setup
    say why the graphics processor could not be used.
  - **Speech detection and filters:** a quiet room, a paused call and music produce no
    invented captions; speech after silence is captioned at its real time; a word said over
    and over, and stray subtitle credits, are removed.
  - **Large v3 Turbo:** downloads, verifies and transcribes real speech, keeping up on the
    graphics processor or a fast processor; translation does not offer it.
  - **Names and terms:** with Gemini Transcribe, the list's spellings appear; with Whisper, the
    note under the list, a long list cut to what fits, and no caption that only reads the list
    back over noise.
  - **The question before audio is sent:** on the first session and on the first rehearsal with
    Gemini, OpenAI and Mistral, in English, French and German; Cancel has the focus and starts
    nothing; one answer covers both Gemini engines; Whisper and the demo are never asked about;
    Narrator reads it with Cancel focused.
  - **Both sources:** *Leave out the call heard by the room mic* in a real room with loudspeakers,
    with a cloud engine and with local Whisper under a backlog; whether the brief interim of a
    held line is noticeable; how long local speech over the loudspeaker waits; that the meter's
    session times line up with caption times. Off, captions are as in 1.12.0.
  - **Zoom:** a rehearsal with sharing on posts nothing in a real meeting.
  - **Cloud engines:** how each provider's real mid-stream close codes are classified, and the
    reason shown while reconnecting.
  - **Audio devices:** a Bluetooth endpoint no longer causes repeated checks; renaming a device
    in Sound settings still refreshes the lists; system capture on wasapi 0.27 on x64 and ARM64.
  - **Session:** Start, then Rehearse, after a run whose sources all failed; Stop straight after
    Start; no flash of the setup screen and no stuck clock.
  - **Narrator:** each notice read once (profile saved or loaded, no matching language, the
    application notes, no timing, long session); Rehearse reads only its sentence.
  - **By eye:** the disabled Start in Dark, Light and the contrast themes; the custom-colour
    chips at 980 px in French and German; the tray's minutes in all three languages; the
    projector unplugged and plugged back.
  - SRT export of a line with `Q&A` and `<`; History showing the original speech once per line.
- [ ] **First run on a real Mac**, with Part A of the [macOS checklist](macos.md#part-a-the-direct-app-disk-image)
  on the disk image (the validation tag's, or the release's), including the menu-bar item opening
  its menu on a click and the loopback's parking loop, which the review could not compile on
  Windows. Record the results in [macOS notes](macos.md#results). The Windows release does not
  wait on it; the Mac App Store submission does.
- [ ] **No release candidate.** Tag `v1.13.0` straight from the merge once the test passes. A
  bug found afterwards ships as 1.13.1; never move a tag.

Still open from the [1.12.0 handoff](#release-1120-handoff), the
[1.11.0 handoff](#release-1110-handoff) and earlier, never recorded as done: their lists carry
over unchanged.

### Release and Store acceptance

- [ ] Tag `v1.13.0` (annotated: "Live Translation & Subtitles v1.13.0") on the merge of the
  release PR, and push it.
- [ ] The workflow waits for CI on the tagged commit, then publishes the release with
  `docs/release-1.13.0.md` once the bundle and the disk image are attached; if a job fails, the
  release stays a draft and the failed job is re-run.
- [ ] Verify `Live.Translation_1.13.0.msixbundle` with the [1.8.0 checks](#release-180-handoff)
  at **1.13.0.0**, plus `whisper-vulkan.exe` (native for each architecture) and
  `models/ggml-silero-v5.1.2.bin` in both packages, and record the sizes and SHA-256 digests
  here.
- [ ] Sideload-test the per-architecture MSIX packages and walk the
  [accessibility release checklist](accessibility-checks.md#release-checklist-manual-on-windows); under
  package identity, the helper starts on a PC with a usable graphics processor.
- [ ] **Screenshots:** the current images, from 1.7.1, do not show the *Zoom captions* button
  (1.12.0), *Use the graphics processor* under the model, *Leave out the call heard by the room
  mic* under Both, the disabled Start's new look or the custom-colour chips' new place. Decide
  whether to retake; if so, keep Zoom's windows and artwork out of them. See
  [store-screenshots](store-screenshots/README.md).
- [ ] Run Windows App Certification Kit on the final packages, the first with a second
  executable.
- [ ] Check that the published [privacy policy](https://fmadore.github.io/Live-translation/privacy)
  shows the 5 November 2026 date, the *Optional captions in Zoom* section, the *macOS* section
  and the question under *Third-party processing*.
- [ ] Submit the single combined bundle in Partner Center with the 1.13.0 What's new, the three
  descriptions (with the Zoom trademark line), the changed feature lines, the second requirements
  line and the updated certification notes. The product declarations are unchanged from 1.12.0.
  Rollout: **gradual**, starting at 10% ([route step 9](#the-route)): capture changed (wasapi
  0.27) and the session lifecycle changed (the question before a cloud session, the echo
  filter's held lines, the Whisper helper's start, fallback and end).
- [ ] Record submission and certification, and confirm with
  `Get-AppxPackage 49346FMadore.LiveTranslationSubtitles` (`SignatureKind` `Store`, Version
  `1.13.0.0`).
- [ ] **Mac:** the disk image is on the release; then the [Mac App Store steps for each
  version](mac-app-store.md#each-version): upload the 1.13.0 build from the tag, TestFlight on a
  real Mac with [Part B](macos.md#part-b-the-sandboxed-app) (system audio in the sandbox is the
  open question), the version page, and submission for review. The 5 November 2026 build in App
  Store Connect has not been submitted for review as far as this repository records.

## The route

1. **Bump the version** in `package.json`, `src-tauri/Cargo.toml`,
   `src-tauri/whisper-vulkan/Cargo.toml`, `src-tauri/transcribe-helper/Cargo.toml` and
   `src-tauri/tauri.conf.json`, synchronize the root app versions in `package-lock.json` and
   `src-tauri/Cargo.lock` (the `live-translation`, `whisper-vulkan` and `transcribe-helper`
   entries), and set `version` and `date-released` in `CITATION.cff`.
   `npm test` fails until the files it reads agree (`src/lib/version.test.ts`); the release
   workflow also refuses a tag when the five manifests differ. They must match and be
   **higher than the version already in the Store** — Partner Center
   rejects a package that does not increase. The first segment can never be `0`. Commit them
   together as `chore(release): X.Y.Z`, with the release body in `docs/release-X.Y.Z.md`
   ([`release-notes.md`](release-notes.md) has the register). The body has to be **in the
   tagged commit**: the workflow publishes it from there, and refuses a plain tag without it.
2. **Tag and push after manual testing**: `git tag vX.Y.Z` then `git push origin vX.Y.Z`,
   with the tested version; never reuse a published tag. The
   [`Release installers`](https://github.com/fmadore/Live-translation/blob/main/.github/workflows/release.yml) workflow first checks that the tag
   is `v` followed by the version in all five manifests, then that CI passed on the tagged
   commit, waiting up to four hours for a run still going or due another try, before anything
   is built. It then
   creates the GitHub release as a **draft** and attaches the NSIS and MSI installers, the
   macOS disk image, the Linux `.deb`, `.rpm` and AppImage packages (from 1.18.2), both
   architectures' `.msix` and one multi-architecture `Live.Translation_<version>.msixbundle`. Only once the bundle is attached does it publish
   the release, titled "Live Translation & Subtitles X.Y.Z", with `docs/release-X.Y.Z.md` as
   the body. Download the bundle from there.
3. **If a job fails, nothing is public.** The release stays a draft; re-run the failed jobs,
   and the `bundle` job publishes it when it passes; it refuses to publish until all nine
   assets are attached to the release under their exact names. A job that GitHub gave no machine
   (cancelled, with no log; the macOS ones, mostly) needs nothing: *Jobs without a machine*
   ([`rerun.yml`](https://github.com/fmadore/Live-translation/blob/main/.github/workflows/rerun.yml))
   starts it again, up to five times over about three hours. After that, re-run it by hand. If
   the version or CI check fails, nothing was built and no
   release exists for the tag, so it can be deleted (`git push origin --delete
   vX.Y.Z` and `git tag -d vX.Y.Z`) and the fixed commit tagged again. A hyphenated tag
   (`vX.Y.Z-rc.1`) builds the same assets into a draft prerelease, which is never published
   automatically.
4. **Sideload-test before submitting.** Install the bare per-architecture `.msix` with
   [`scripts/install-local-msix.ps1`](https://github.com/fmadore/Live-translation/blob/main/scripts/install-local-msix.ps1), *not* the bundle —
   signing a bundle does not sign the packages inside it. Walk the manual release checklist in
   [`accessibility-checks.md`](accessibility-checks.md#release-checklist-manual-on-windows) against this
   install, because package identity changes how Windows treats the window.
5. **Re-capture the screenshots** in every listing language if anything they show has
   changed — see [Screenshots](#screenshots).
6. Partner Center → **Apps and games** → *Live Translation & Subtitles* → **Create new
   submission**. In French: **Applications et jeux**, **Créer une soumission**.
7. Under **Packages**, **delete every package already listed**, then upload the single
   `.msixbundle`. One bundle in, nothing else — see
   [Why the package is one bundle](#why-the-package-is-one-bundle).
8. **Paste the listing text** for every language if it changed, from
   [`store-listing.md`](store-listing.md). **What's new in this version** has to be rewritten
   for every release, in every listing language. Editing that file changes nothing on its own;
   the Store only knows what is typed into Partner Center.
9. Set a **gradual rollout** percentage for anything touching audio capture or the session
   lifecycle. Start at 10% and raise it once the crash and review data look clean.
10. **Submit to the Store**, then watch certification: an accepted upload is not a pass.

[`partner-center-walkthrough.md`](partner-center-walkthrough.md) has the screen-by-screen
version of steps 6–10.

## Screenshots

The Store listing is per-language, so each language has its own set under
`docs/store-screenshots/<language>/`, named in upload order — the order is what a visitor
scrolls through. The [capture plan](store-screenshots/README.md) lists the current set and its
status. Each set is re-captured and overwritten in place; git history holds the previous ones.

All but the Windows `2-overlay.png` come from `npm run screenshots:store`
([how](store-screenshots/README.md#recapturing)); take that one by hand, from a sideloaded MSIX or
a release build. Compare the set with the installed app before uploading it. Store rules:

- `.png`, at least 1366×768 and under 50 MB. Ten desktop screenshots at most; Microsoft
  recommends five to eight.
- Anything that matters belongs in the **top two-thirds**, because the Store draws its own text
  overlays across the bottom third.
- No logo, wordmark or marketing line burned into the image. The per-screenshot Description
  field in Partner Center carries that instead, in 200 characters, doubling as the alt text a
  screen reader announces.

Re-capture whenever the UI they show changes; the
[acceptance checklist](microsoft-store.md#acceptance-checklist) includes it.

## Why by hand

Verified 27 August 2026.

The submission API authenticates as a Microsoft Entra application, which has to live in a
tenant associated with the Partner Center account. Tenant association, user management and
Entra applications are **Company-account features**. This is an Individual account, and
Microsoft is explicit that
[Entra ID sign-up "is currently supported only for Company accounts"](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account?tabs=individual).
In the dashboard it shows up as `account-settings/organization/tenant-management` rendering a
blank page. Nothing is misconfigured; the feature is not there.

**Converting is not a way out.** Partner Center does not support changing an account from
Individual to Company — it needs a *new* account, which means a new publisher identity, which
means a new Store listing at a new URL. The current identity
(`49346FMadore.LiveTranslationSubtitles`) is baked into every package shipped so far, so
switching would abandon the published listing and its installs.

A `Microsoft Store submission` workflow driving the `msstore` CLI was removed because a
workflow that cannot run reads as an option that exists. It is in the git history;
[If the account ever becomes a Company account](#if-the-account-ever-becomes-a-company-account)
has what it needed.

## Why the package is one bundle

The Store submission is a single multi-architecture `.msixbundle` containing both the x64 and
the ARM64 package, rather than two single-architecture bundles.

Partner Center treats packages in a submission as a set to be replaced, and it is on the person
doing the replacing to remove the old ones — which is why step 7 says delete every package
already listed. One bundle in and nothing else leaves no room for an architecture to survive
from the previous submission and ship stale. 1.0.5 went up as two per-architecture packages and
had to be cleaned up by hand for exactly this reason.

## Constraints worth knowing

- **One pending submission per product.** Finish or delete the pending one before starting
  another.
- **Certification can still fail.** 1.0.3 uploaded perfectly well and then failed policy
  10.1.2.20 — the reviewer pressed **Start Subtitles** and nothing happened on their device.
  See [`microsoft-store.md`](microsoft-store.md) for what the bundled demonstration exists to
  prevent.
- **The listing is not in this repository.** `store-listing.md` is paste-ready source text, not
  a deployment. Nothing in `docs/` reaches the Store without someone typing or uploading it.

## If the account ever becomes a Company account

None of this is possible on an Individual account; it is kept because it is correct.

1. **Give the Partner Center account a Microsoft Entra tenant.** Partner Center → **Account
   settings** → **Tenants**. Either
   [associate an existing tenant](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/associate-existing-azure-ad-tenant-with-partner-center-account)
   or [create one](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/create-new-azure-ad-tenant).
   The API authenticates against the tenant, not the Microsoft account used to sign in.
2. **Register an application in the tenant.** [Entra admin center](https://entra.microsoft.com/)
   → **Identity** → **Applications** → **App registrations** → **New registration**. No
   redirect URI and no API permissions; it exists only to hold a client secret. Then
   **Certificates & secrets** → **New client secret**, copied immediately because it is shown
   once, and noted for its expiry.
3. **Give that application the Manager role.** Partner Center → **Account settings** → **User
   management** → **Microsoft Entra applications**. Without it the credentials authenticate and
   every submission call is refused.
4. **Add four repository secrets** — `AZURE_AD_TENANT_ID`,
   `AZURE_AD_APPLICATION_CLIENT_ID`, `AZURE_AD_APPLICATION_SECRET` (step 2) and `SELLER_ID`
   (Partner Center → Account settings → Identifiers).

What the removed workflow had learned: Microsoft supports Store update operations through
GitHub Actions for **free products only**, which this app is; and the `msstore` CLI is in
preview with documentation that trails it — Learn documents an `--inputFile` option for
`msstore publish` that the released CLI does not have, taking the package path as a positional
argument instead.

`msstore submission updateMetadata` could also replace the listing text from a committed JSON
file, making the Store description reviewable in a pull request. But a bad metadata push is
more disruptive than a bad package push: it goes live on the product page rather than waiting
for certification.

## Release history

Earlier handoffs, one row each. Their full checklists, CI runs, artifact sizes and SHA-256
digests are in this file's
[commit history](https://github.com/fmadore/Live-translation/commits/main/docs/store-updates.md);
each release page has the assets and the published body. Checks left unticked when a version
was submitted were not recorded as done and stay open against the Store build.

| Version | GitHub release | Store | Summary |
| --- | --- | --- | --- |
| 1.12.0 | [27 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.12.0) · [body](release-1.12.0.md) | Live as 1.12.0.0, reported by the maintainer on 10 November 2026; submission and certification dates not recorded; replaced by 1.13.1 | Captions in Zoom (#189, #190), no flashes or layout shifts in setup and the transcript (#188), and a pre-flight that asks for the application to capture. |
| 1.11.0 | [26 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.11.0) · [body](release-1.11.0.md) | Accepted as 1.11.0.0, reported by the maintainer on 26 October 2026; submission and certification dates not recorded; replaced by 1.12.0 | An optional Buy Me a Coffee link that unlocks nothing, and no empty band at the bottom of the operator window (#182). |
| 1.10.0 | [26 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.10.0) · [body](release-1.10.0.md) | Live as 1.10.0.0, reported by the maintainer on 26 October 2026 and confirmed with `Get-AppxPackage` the same day; submission and certification dates not recorded; replaced by 1.11.0 | Batches 4–6 of the 22 October review (#171), no process handles outside One application capture (#177) and move mode left on Alt+F4 (#179). |
| 1.9.0 | [22 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.9.0) · [body](release-1.9.0.md) | Live as 1.9.0.0, confirmed with `Get-AppxPackage` on 25 October 2026; submission and certification dates not recorded; replaced by 1.10.0 | A light theme that follows Windows' app mode (#159) and batches 1–3 of the 22 October review (#160, #162). |
| 1.8.0 | [21 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.8.0) · [body](release-1.8.0.md) | Live as 1.8.0.0, reported by the maintainer on 21 October 2026 and confirmed with `Get-AppxPackage`; submission and certification dates not recorded; replaced by 1.9.0 | The Transcript tab with Copy (#155) and Mistral subtitles on Voxtral Realtime 3 (#156). |
| 1.7.1 | [20 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.7.1) · [body](release-1.7.1.md) | Live as 1.7.1.0, confirmed by the maintainer on 21 October 2026; submission and certification dates not recorded; replaced by 1.8.0 | 1.7.0's app code, with the icon shown on the taskbar and in Start without an accent-coloured plate (#152). |
| 1.7.0 | [20 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.7.0) · [body](release-1.7.0.md) | Not submitted; superseded by 1.7.1 | Offline Whisper translation into English and overlay placement per display layout (#121), overlay recovery when a display goes (#139), cloud sessions that reconnect (#116, #122). |
| 1.6.1 | [6 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.6.1) · [body](release-1.6.1.md) | Live as 1.6.1.0, confirmed by the maintainer on 20 October 2026; submission and certification dates not recorded; replaced by 1.7.1 | The wave-to-words icon (#111) and the 5 October design review (#112); no new features. |
| 1.6.0 | [4 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.6.0) · [body](release-1.6.0.md) | Live as 1.6.0.0, confirmed 6 October 2026; replaced by 1.6.1 | Local Whisper (#99), two translation targets, original speech in overlay and exports, Pause/Resume, editable filler words. |
| 1.5.1 | [23 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.5.1) · [body](release-1.5.1.md) | Live as 1.5.1.0, confirmed 23 September 2026 | Batches 1–2 of the [22 September app review](app-review-2026-09-22.md) (#86): cleaner downsampled audio, release builds ignore `.env` and host overrides, a failing capture or provider thread ends only its source. |
| 1.5.0 | [22 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.5.0) · [body](release-1.5.0.md) | Not submitted | Searchable provider-scoped caption languages, favourites, F2 favourite swapping and RTL overlay direction (#78). |
| 1.4.2 | [21 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.4.2) | Not submitted | Start and Stop in a persistent action bar below the header. |
| 1.4.1 | [20 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.4.1) | Not submitted | The [18-point operator UI audit](ui-audit-implementation.md): tabbed Settings, profiles above setup, a session browser, localized tray. |
| 1.4.0 | [19 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.4.0) | Not submitted | Meeting profiles, 2–30 second caption persistence, appearance presets, history titles and search, operator shortcuts. |
| 1.3.0 | [19 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.3.0) | Not submitted | Transcript history (#81), Stable reading (#79), overlay filler cleanup (#80) and the German interface. |
| 1.2.4 | [14 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.2.4) | Live; acceptance date not recorded | Responsive captions: Fit window and optional Compact layout (#77). |
| 1.2.3 | [8 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.2.3) | No submission recorded | Native Save As with timed SRT/VTT export (#26); capture of a selected application (#27). |

### Release 1.12.0 handoff

**Live as 1.12.0.0**, reported by the maintainer on 10 November 2026; the submission and
certification dates were not recorded, and no `Get-AppxPackage` reading of 1.12.0.0 is recorded.
It was tagged and published on GitHub on 27 October 2026. It replaced 1.11.0.
- **What it shipped:** Captions in Zoom, one caption language posted to a Zoom meeting's own
  caption bar through the caption link (API token) the host copies, held in memory only, behind
  five new operator commands ([#189](https://github.com/fmadore/Live-translation/pull/189));
  a *Zoom captions* toolbar button with a generic captions mark, and *Show captions on this
  screen too* ([#190](https://github.com/fmadore/Live-translation/pull/190)); no flashes or
  layout shifts in setup and the transcript
  ([#188](https://github.com/fmadore/Live-translation/pull/188)); a pre-flight that asks for the
  application to capture. The privacy policy gained its Zoom sections, effective 27 October 2026.
- **Validation:** recorded on 27 October 2026 (ARM64): Vitest 866 passed, 1 skipped, in 84
  files; svelte-check 556 files, 0 errors, 0 warnings; style 143 passed; Rust 358 passed,
  5 ignored; fmt, Clippy, lint, knip, format and languages clean.
- **Tested:** Captions in Zoom passed in a real meeting on a free (Basic) account on 27 October
  2026, on the Local Test build of #189 ([live verification](release-checks.md#captions-in-zoom)).
  The maintainer's pass over the release merge is not recorded.
- **Tag:** `v1.12.0` (annotated) points to `ebff465`, the merge of
  [#191](https://github.com/fmadore/Live-translation/pull/191); no candidate.
- **Build:** all [installer/MSIX/bundle jobs](https://github.com/fmadore/Live-translation/actions/runs/40471938625)
  passed, and the release published itself with its body on 27 October 2026, about 19 minutes
  after the tag push.
- **Assets** (GitHub's digests):
  - Bundle: 12,106,535 bytes, SHA-256
    `2fbf5291d07853418c43110a86cbca0d58ce891d4b66a5565b6d2b4a4e12495a`.
  - ARM64 MSIX: 5,931,640 bytes, SHA-256
    `7498d1d9bca907d31cb58ed510f2af7cc87338325c3b51404bee4c4a0ab845f0`.
  - x64 MSIX: 6,172,884 bytes, SHA-256
    `91d694bc8c00f26d0618f8c3fed6056b467431358890d6fb0d96a7ef59ee47d3`.
- **Not recorded:** the Store fields checked in Partner Center, the package checks on the
  published assets, the sideload test, WACK, the screenshot decision, the privacy page check,
  the submission and certification dates, and a `Get-AppxPackage` reading. They carry over to
  the next release.

Still open from this handoff, never recorded as done:

- [ ] The maintainer's test of the release merge: Captions in Zoom again, with *Show captions on
  this screen too* (host setup, the start check against a meeting not yet started, one started
  and an expired link, *Send test caption*, captions from Whisper and from a cloud engine, Stop
  and Start while sharing, *Stop sharing*), with the Zoom client version, account type and date
  recorded in the [guide](release-checks.md#captions-in-zoom); the *Step-by-step setup guide*
  link; the button's label and states and the dialog in English, French and German, with
  Narrator; the pre-flight asking for an application; the setup and transcript no longer
  jumping.
- [ ] The Store fields checked in Partner Center.
- [ ] `Live.Translation_1.12.0.msixbundle` verified with the [1.8.0 checks](#release-180-handoff)
  at 1.12.0.0; the sideload test and the
  [accessibility release checklist](accessibility-checks.md#release-checklist-manual-on-windows); WACK.
- [ ] The screenshot decision for the *Zoom captions* button.
- [ ] The published privacy page showing the *Optional captions in Zoom* section.
- [x] Submission in Partner Center and certification: live as 1.12.0.0, reported by the
  maintainer on 10 November 2026; dates not recorded.
- [ ] `Get-AppxPackage` at 1.12.0.0 with `SignatureKind` `Store`.

### Release 1.11.0 handoff

**Accepted as 1.11.0.0**, reported by the maintainer on 26 October 2026, the day it was
tagged; the submission and certification dates were not recorded. A `Get-AppxPackage` reading
of 1.11.0.0 with `SignatureKind` `Store` is still to be recorded: when the acceptance was
reported, the maintainer's PC still had the Store's 1.10.0.0. It replaced 1.10.0.
- **What it shipped:** an optional *Support development* link to
  `https://buymeacoffee.com/fmadore` in Settings › App and at the foot of the start screen,
  which unlocks nothing and is never shown during a session, opened by the new
  `open_support_page` operator command; `.sr-only` text pinned to its containing block, so the
  operator window no longer scrolls as a whole and leaves an empty band
  ([#182](https://github.com/fmadore/Live-translation/pull/182)). Dependabot's #181.
- **Tested:** the side-by-side Local Test build of `7eb9f3d` (ARM64), "it works", reported by
  the maintainer on 26 October 2026 before the tag; the support link, its three languages,
  the operator window that no longer scrolls and the three themes are recorded as passed
  together.
- **Tag:** `v1.11.0` (annotated) points to `bb22137`, the citation-date commit on top of the
  merge of [#185](https://github.com/fmadore/Live-translation/pull/185); no candidate.
- **Build:** all [installer/MSIX/bundle jobs](https://github.com/fmadore/Live-translation/actions/runs/40289558151)
  passed, and the release published itself with its body on 26 October 2026, about 18 minutes
  after the tag push.
- **Assets** (GitHub's digests):
  - Bundle: 11,950,514 bytes, SHA-256
    `346cf1212847e27a0844bf299c694c560f24fc860c8554463796f2fcd8ba5444`.
  - ARM64 MSIX: 5,856,615 bytes, SHA-256
    `8b9e7a5918cd37279dc8c339ff6032dc5081376e292d9a51b884ff07033caca8`.
  - x64 MSIX: 6,091,888 bytes, SHA-256
    `e8931317d9add9349d7c3eff628eea5f400d0d802c87fd113d7e2b2e3fb6d202`.
- **Not recorded:** the package checks on the published assets, the sideload test, WACK and
  the manual checks below. They carry over to the next release.

Still open from this and earlier handoffs, never recorded as done, on x64 and ARM64 unless a line says
otherwise:

- [ ] From 1.10.0: system audio with local Whisper under load; overlay move mode (drag, edge
  resize, nudge, Snap to bottom on mixed DPI, Escape's undo, and Escape with a display
  removed); Alt+F4 on the overlay, then the toggle and the tray; a strip across two displays;
  a Gemini session of 20 minutes or more across a handover; Start then a fast second click;
  the application list appearing only in One application; Narrator on the recovery note,
  "Starting…" and an Arabic or Hebrew caption.
- [ ] OpenAI's and Mistral's `session_expired` in a live session; a WebView2 reload of the
  overlay (U5).
- [ ] From 1.9.0: Light, Dark and System while switching Windows' app mode; a contrast theme;
  a Mistral rehearsal; Narrator focus on Start and Stop.
- [ ] Mistral on real French and English speech: the glossary, line breaks at sentence and turn
  ends, Pause/Resume/Stop and a brief network drop.
- [ ] The Transcript tab in a long session, and Narrator on the Live and Transcript tabs.
- [ ] A short live session with Gemini Translate, Gemini Transcribe and OpenAI.
- [ ] System audio on x64; a 24-bit microphone; Whisper Small translating real speech.
- [ ] Overlay restore with a laptop at 150% and a projector at 100%; an x64 PC without AVX2.
- [ ] A model download behind a proxy; quitting with a large Whisper backlog.
- [ ] The error sentences in English, French and German; the icon in Start, Alt+Tab, the tray
  and on a light taskbar.

### Release 1.10.0 handoff

**Live as 1.10.0.0**, reported by the maintainer on 26 October 2026, the day it was tagged;
the submission and certification dates were not recorded. That morning the maintainer's PC
still had the Store's 1.9.0.0; later that day `Get-AppxPackage` showed 1.10.0.0 with
`SignatureKind` `Store`. It replaced 1.9.0 and was replaced the same day by 1.11.0.
- **What it shipped:** batches 4–6 of the [22 October review](app-review-2026-10-22.md)
  ([#171](https://github.com/fmadore/Live-translation/pull/171)): a Gemini handover that drains
  the old connection, setup failures retried, system loopback that keeps up under load, an
  overlay with fewer permissions, and operator-window fixes. No process handles outside One
  application capture ([#177](https://github.com/fmadore/Live-translation/pull/177)), and move
  mode left when Alt+F4 hides the overlay
  ([#179](https://github.com/fmadore/Live-translation/pull/179)). Dependabot's #172–#174.
- **Tag:** `v1.10.0` (annotated) points to `cfb427b`, the merge of
  [#179](https://github.com/fmadore/Live-translation/pull/179); no candidate.
- **Build:** all [installer/MSIX/bundle jobs](https://github.com/fmadore/Live-translation/actions/runs/40274338725)
  passed, and the release published itself with its body on 26 October 2026, about 15 minutes
  after the tag push.
- **Assets** (GitHub's digests):
  - Bundle: 11,942,706 bytes, SHA-256
    `38ccdb02d35894834699779fb46d2017529badefea0f2c1949fc7d4b6eaad984`.
  - ARM64 MSIX: 5,848,300 bytes, SHA-256
    `52cfa87ef6a234d1d9d69d6f0e107e628bbd78050b49b9f8d21052f11e565d45`.
  - x64 MSIX: 6,092,395 bytes, SHA-256
    `edebc78f2a725fa90502be177a80e7257463bb05399ac0593285fd68821f07ca`.
- **Not recorded:** the package checks on the published assets, the maintainer's test of the
  Local Test build, the sideload test, WACK and the manual checks. They carry over to
  [1.11.0](#release-1110-handoff), which did not record them either.

### Release 1.9.0 handoff

**Live as 1.9.0.0**: `Get-AppxPackage` reports `SignatureKind` `Store` on 25 October 2026;
the submission and certification dates were not recorded. It replaced 1.8.0.
- **What it shipped:** a light theme, System by default, following Windows' app mode
  ([#159](https://github.com/fmadore/Live-translation/pull/159)); batches 1–3 of the
  [22 October review](app-review-2026-10-22.md)
  ([#160](https://github.com/fmadore/Live-translation/pull/160),
  [#162](https://github.com/fmadore/Live-translation/pull/162)); Tauri 2.12.4
  ([#169](https://github.com/fmadore/Live-translation/pull/169)). The operator window gained
  `core:window:allow-set-theme`; the CSP gained `object-src`, `base-uri`, `form-action` and
  `frame-src 'none'`.
- **Tag:** `v1.9.0` (annotated) points to `756f874`, the merge of
  [#170](https://github.com/fmadore/Live-translation/pull/170); no candidate.
- **Build:** the first run of draft-first publishing: all
  [installer/MSIX/bundle jobs](https://github.com/fmadore/Live-translation/actions/runs/39801417265)
  passed and the release published itself with its body about 20 minutes after the tag push.
- **Package checks:** all 30 passed on the published assets on 23 October 2026 (the
  [1.8.0 checks](#release-180-handoff) at 1.9.0.0).
  - Bundle: 11,866,825 bytes, SHA-256
    `e738b2706795e7777e7d4369566e48d9b57234113956e3109d28f0630cd6b8c2`.
  - ARM64 MSIX: 5,811,541 bytes, SHA-256
    `35e74cdeba60346ce647842ae712e096c5b7cb813fe1cbdea391c4ab4088e000`.
  - x64 MSIX: 6,053,276 bytes, SHA-256
    `87b5bda1f7a5106a3502317c1cf25c345947a9b0cc81305c06d671647763b43f`.
- **Not recorded:** the maintainer's test of the Local Test build, the sideload test, WACK,
  the screenshot retake and the manual checks. They carried over to
  [1.10.0](#release-1100-handoff).

### Release 1.8.0 handoff

**Live as 1.8.0.0**, reported by the maintainer on 21 October 2026; `Get-AppxPackage` reports
`SignatureKind` `Store`. It replaced 1.7.1.
- **What it shipped:** the Live and Transcript tabs, with Copy
  ([#155](https://github.com/fmadore/Live-translation/pull/155)), and Mistral subtitles on
  Voxtral Mini Transcribe Realtime 3 (`voxtral-mini-transcribe-realtime-3-0`, $0.48 an hour,
  45 languages), with lines closed at the end of turn and a names-and-terms list sent as
  `context_bias` ([#156](https://github.com/fmadore/Live-translation/pull/156)).
- **Known risk:** Mistral lists Realtime 3 as a public preview, and release builds pin `-3-0`.
  If Mistral withdraws it, Mistral subtitles stop with Mistral's error until an update ships.
- **Tags:** `v1.8.0` (annotated) points to `502ba34`, the merge of
  [#157](https://github.com/fmadore/Live-translation/pull/157). A `v1.8.0-rc.1` tag was deleted
  before its build made a draft.
- **Build:** the [release-commit CI](https://github.com/fmadore/Live-translation/actions/runs/39581397954)
  and all four [installer/MSIX/bundle jobs](https://github.com/fmadore/Live-translation/actions/runs/39581877713)
  passed.
- **Package checks:** all 36 passed on the published assets:
  - GitHub's digests match;
  - the bundle holds exactly both packages, byte for byte, with no signature;
  - the assigned identity and publisher, at 1.8.0.0;
  - native PE machine types;
  - only `runFullTrust` and `microphone`;
  - the rehearsal WAVs and licence notices, and no weights;
  - the 46 `Assets/` files byte-identical to the repository, with a single `resources.pri`.
- **Bundle:** 11,855,153 bytes, SHA-256
  `a8eaa3bd42e21cc10f344cf99b950adbaf914256994d2da6b4e4740102591121`.
- **Not recorded:** the maintainer's test of the Local Test build, the sideload test, WACK,
  the screenshot retake and the manual checks. They carried over to [1.9.0](#release-190-handoff).

### Release 1.7.1 handoff

**Live as 1.7.1.0**, confirmed by the maintainer on 21 October 2026; the submission and
certification dates were not recorded.
- **What it shipped:** it replaced 1.6.1 in the Store, bringing 1.7.0's app code (1.7.0 itself
  was not submitted) and the unplated taskbar icon
  ([#152](https://github.com/fmadore/Live-translation/pull/152)).
- **Tags:** `v1.7.1` (annotated) and `v1.7.1-rc.1` both point to `2b52552`, the merge of #152.
- **Build:** release-commit CI and all four installer/MSIX/bundle jobs passed.
- **Package checks:** all 50 passed on the published assets. They are the 40 checks of 1.7.0
  at 1.7.1.0. In each package, the 46 `Assets/` files are byte-identical to the repository,
  and a single `resources.pri` (9,296 bytes) indexes the 14 unplated sizes.
- **Bundle:** 11,838,755 bytes, SHA-256
  `286ec7b988192e9df680477d6df33d3636c812cbb520fd4c9ea09cdf9b5f2ac9`.
- **Checked:** the taskbar icon, on ARM64 with a dark taskbar. The EN/FR/DE screenshots were
  recaptured from the 1.7.1 ARM64 MSIX on 21 October 2026
  ([#154](https://github.com/fmadore/Live-translation/pull/154)).
- **Not recorded:** the icon in Start, in Alt+Tab and on a light taskbar, and the 1.7.0 manual
  checks. They carry over to [1.8.0](#release-180-handoff).

### Release 1.7.0 handoff

**Published on GitHub on 20 October 2026 and not submitted;** 1.7.1 took its app code to the
Store.
- **Tags:** `v1.7.0` (annotated) points to `5ad2a0f`, the `chore(release): 1.7.0` commit.
  `v1.7.0-rc.1` points to `bffcd31`.
- **Build:** release-commit CI and all four installer/MSIX/bundle jobs passed.
- **Package checks:** all 40 passed. The bundle holds exactly both packages, byte for byte,
  with no signature. Manifests report 1.7.0.0 with the assigned identity, PE machine types are
  native, the package declares only `runFullTrust` and `microphone`, and it carries the
  rehearsal WAVs and licence notices but no weights.
- **Bundle:** 11,424,375 bytes, SHA-256
  `550765859b61c447b65f040b6fec54a47f457019b27194839489312ce5fd042b`.
- **Maintainer test:** the Local Test build of `f6a2448` on ARM64, on 20 October 2026,
  including system audio on wasapi 0.26. No x64 run is recorded. The other manual checks were
  not itemised and carry over to [1.8.0](#release-180-handoff).

### Release 1.6.1 handoff

Live as 1.6.1.0, confirmed by the maintainer on 20 October 2026: a Store-signed
`49346FMadore.LiveTranslationSubtitles_1.6.1.0_arm64` (`SignatureKind` `Store`) was installed on
the maintainer's PC on 6 October 2026. The submission and certification dates were not
recorded. It replaced 1.6.0 in the Store; 1.7.0 carries its open checks. Tag `v1.6.1` points to
`d206091`. Release-commit CI and all four installer/MSIX/bundle jobs passed, and all 37 package
checks passed on the published assets: GitHub digests, a bundle holding exactly both packages
byte for byte, 1.6.1.0 manifests with the assigned identity, native PE machine types, only
`runFullTrust` and `microphone`, rehearsal WAVs and licence notices, no weights or signature,
and the four new tile images. The bundle was 11,195,249 bytes, SHA-256
`86ef814f0e53baae6ff821db8cc263efa745982a7dfea945d8fda7d69a6ccea0`. The icon check on both
architectures, the smoke test of the new styles, screenshots and Windows App Certification Kit
were not recorded as done before submission.

### Release 1.6.0 handoff

Live as 1.6.0.0, confirmed by the maintainer on 6 October 2026; the submission, certification
and go-live dates were not recorded. Tag `v1.6.0` points to `41cee07`; release-commit CI and
all installer/MSIX/bundle jobs passed, and each downloaded asset's SHA-256 matched GitHub's
digest. Native x64/ARM64 hardware tests, cloud language acceptance (#78), keyboard/Narrator,
enlarged-text and mixed-DPI checks, final screenshots and Windows App Certification Kit were
not recorded as done before submission.

### Release 1.5.1 handoff

Live as 1.5.1.0, confirmed 23 September 2026; it replaced 1.2.4 in the Store. Tag `v1.5.1`
points to `e6a4e18`. Keeping panic unwinding (review item D10) grew the executable; net of
shipping only `.woff2` fonts, the bundle went from 7.96 MB to 9.22 MB. Installed-package
checks, the OpenAI target-code probe, live non-EN/FR speech (#78), screenshots and Windows App
Certification Kit were not recorded as done before submission.

### Release 1.5.0 handoff

Not submitted; superseded by 1.5.1, which carried its open checks. Tag `v1.5.0` points to
`d1ad615`.

## Sources

- [Open a developer account](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account?tabs=individual)
- [Publish app updates to Microsoft Store with GitHub Actions](https://learn.microsoft.com/en-us/windows/apps/publish/msstore-dev-cli/github-actions)
- [Microsoft Store Developer CLI commands](https://learn.microsoft.com/en-us/windows/apps/publish/msstore-dev-cli/commands)
- [Package version numbering](https://learn.microsoft.com/en-us/windows/uwp/publish/package-version-numbering)
- [App screenshots, images, and trailers](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/screenshots-and-images)
