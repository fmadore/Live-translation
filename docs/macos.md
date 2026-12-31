# Live Translation on macOS

Tracking issue: [#195](https://github.com/fmadore/Live-translation/issues/195). This page
records what the macOS port does, why, how to get a test build, and the checklist for a first run
on a real Mac (a rented Scaleway Mac mini). The Mac App Store's own steps are in
[mac-app-store.md](mac-app-store.md).

## Status (30 December 2026)

**First run on a real Mac done; its bugs fixed.** CI compiles, lints and tests the Rust core on
Apple silicon, runs the multilingual Whisper smoke test there, builds the app and starts it on
the runner, in and out of the App Sandbox. On 10–11 November the app was built from source and
driven on an M2 Mac mini (macOS 26.7.3, speakers and an HDMI display, no microphone), both the
direct build and the sandboxed one, through the accessibility interface; see
[First run](#first-run-1011-november-2026). On 7 December the notarised 1.18.0 disk image was
run on an M1 Mac mini; see [Second run](#second-run-7-december-2026). On 21 December the 2.4.0
sandboxed build and TestFlight build 33 were run on a Mac Studio; see
[Third run](#third-run-21-december-2026-240-sandboxed). On 29–30 December the 2.8.0 disk image
and TestFlight 2.7.0 (build 47.3) were run on an M5 Max Mac Studio; see
[Fourth run](#fourth-run-2930-december-2026-280-dmg-and-270-testflight). *Tested* below means
those runs, not a real meeting.

| Area | macOS implementation | State |
| --- | --- | --- |
| Microphone | cpal (Core Audio), as on Windows | error paths tested (no microphone); capture to test |
| System audio | Core Audio process tap on the chosen output (`audio/tap.rs`) | tested, direct and sandboxed |
| Application capture | a tap of the application's process and its helpers | tested (direct, notarised and sandboxed) |
| Device changes | Core Audio notifications, as Windows' endpoint notifications | tested |
| Caption overlay | screen-saver window level, every Space, beside full-screen apps; not key while click-through | level, transparency, move mode, click-through, full screen tested; Spaces to test; Dock overlap & move-mode focus tracked in [#441](https://github.com/fmadore/Live-translation/issues/441) |
| Transcript export | native Save panel (`NSSavePanel`, through rfd); atomic write | tested, direct and sandboxed (`.md`, `.docx`, `.txt`, `.srt`, `.vtt`) |
| External links | `NSWorkspace` opens the support page, the Zoom guide, the privacy policy and the page where a provider's keys are made | support page and guide tested (notarised); the others not |
| API keys | login Keychain (keyring's Apple backend) | tested, direct and sandboxed |
| Local Whisper | Metal on the graphics processor (switch in the setup), CPU fallback with ARMv8.2 dot-product and FP16, and Accelerate's BLAS | tested (Metal & CPU, Base model; 15× faster on M5 Max Metal) |
| Cohere Transcribe | `transcribe-helper` in `Contents/MacOS`, on the processor; signed by the bundler, and into the inherited sandbox (`macos/Helper.plist`) in the store build | tested on Apple silicon (direct and sandboxed, Cohere Nano) |
| Quit and Dock | ⌘Q runs the tray's Quit (stop, finalise, ask); Dock icon reopens the window | tested |
| Interface | macOS's words in EN/FR/DE (`i18n/mac.ts`); ⌘ shortcuts written ⇧⌘P; application menu follows interface language | tested (EN/FR/DE menus verified in 2.8.0) |
| Packaging | `.app` and `.dmg`, ad hoc in CI; signed and notarised in each release | notarised 2.8.0 `.app` tested; outer `.dmg` notarisation/stapling tracked in [#440](https://github.com/fmadore/Live-translation/issues/440) |
| Mac App Store | free; sandboxed build, signing and upload workflow; optional StoreKit 2 tip jar (no external support link) | live since 21 December 2026 ([App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754), [which version](release-notes.md#published-releases)); tip jar verified on TestFlight builds 33 (`$`) and 47.3 (`€`, macOS 27.2) |

## Decisions

- **Apple silicon only, macOS 15 and later for now.** The Core Audio tap API exists from macOS
  14.2 and cpal documents its loopback from 14.6; 15 is the issue's provisional baseline and the
  oldest release likely to be tested soon. Lower it to 14.6 once it has run there.
  `src-tauri/tauri.macos.conf.json` sets it, which also sets the deployment target the native
  Whisper build compiles for.
- **System audio through a Core Audio tap, not ScreenCaptureKit.** The issue proposed
  prototyping ScreenCaptureKit first, and taps if that made audio-only capture awkward. A tap is
  audio only by design, needs no screen-recording permission, and its process list gives
  application capture directly. `src-tauri/src/audio/tap.rs` creates a private process tap and
  a private aggregate device holding only that tap, reads it from Core Audio's I/O callback, and
  destroys both when the source stops. macOS asks once for *System Audio Recording*, with the
  text of `NSAudioCaptureUsageDescription`. The tap's float buffers go to the same
  `CaptureState` as the microphone's: downmix, resampling, chunks and meter.
  - cpal 0.18 can also record an output through a tap, and the first version used it, but it
    opens a device's *input* when the device has one: a USB headset or speakerphone would have
    captioned its microphone while the operator believed it was the computer's sound. Our own
    tap names the output by its UID, so every output works the same.
  - **The output mode** taps every process playing to the chosen output. The stream stays on
    that output: it never follows a new default. An output that disappears for more than about
    six seconds, or a saved one that is missing at Start, ends the source with the error that
    names a disconnected output; one that comes back sooner is tapped again, as on Windows. So
    is one whose format changes, checked every second: a headset taken to its call profile
    changes its sample rate, and the tap would go on at the wrong speed. Neither has been tried
    on a Mac.
    Windows has followed a new default since 2.3.0, when no output was chosen, and Linux does too;
    doing the same here is [#386](https://github.com/fmadore/Live-translation/issues/386).
  - **The application mode** taps a stereo mix of the selected application's own process and
    its helpers, the processes whose bundle identifier extends the application's
    (`com.google.Chrome.helper` for `com.google.Chrome`), which is where browsers and Electron
    apps play. The list is checked every second, so a helper that starts playing later joins;
    a check that fails is made again, and only the third in a row ends the source.
    The application is identified by PID and start time (`proc_pidinfo`), so a recycled PID
    never stands in for it, and its exit ends the source with an error: it never widens to the
    whole output. Safari plays through a WebKit process macOS shares with other apps, so it is
    captured with the output mode; the interface says so. This is not Windows' process tree,
    and browser tabs are not isolated.
  - **A refused permission looks like silence.** macOS feeds the tap exact zeros when System
    Audio Recording is refused, whether by "Don't Allow" or later in System Settings (which
    also ends the running app). While something plays and only zeros arrive, the interface
    names the setting to open, so a refusal never passes for a working session (tested in both
    runs; see the first run's notes).
- **Device changes** are reported by Core Audio property listeners (devices, default input,
  default output), which wake the capture threads' presence checks and refresh the interface's
  lists, as Windows' endpoint notifications do.
- **The overlay floats by window level, not a raising timer.** On Windows the overlay is raised
  every 500 ms because topmost windows compete within one band. On macOS it is set once to the
  screen-saver level, joins every Space, is allowed beside full-screen windows (Keynote,
  PowerPoint, a browser in full screen), and stays when the app is hidden with ⌘H. The timer
  does not run on macOS. While click-through it cannot become the key window (tao's
  `focusable`), the counterpart of Windows' `WS_EX_NOACTIVATE`; move mode makes it focusable
  again. Public AppKit only (`NSWindow` level, collection behaviour, `orderFrontRegardless`).
  Tauri 2.12's `macOSPrivateApi` is a no-op and is not set; transparency is Tauri's own.
- **Export keeps its atomic write.** The Save panel replaces Windows' Save As through the same
  crate (rfd). Inside the App Sandbox the panel grants the chosen file and nothing beside it, so
  the staging file cannot be made in that folder; only then is the file written in place
  (`export::write_export`). The sandboxed app cannot see the folder of the last export or the
  user's Documents either, so there the panel opens where macOS remembers it (**not tried on a Mac
  yet**). Outside the sandbox nothing changes.
- **⌘Q is the app's own Quit.** The application menu (`app_menu.rs`) is Tauri's default one,
  kept for its Edit shortcuts (⌘V to paste a key), with Quit replaced by one that runs the
  tray's Quit: the system's would end the process at once, without stopping the session cleanly
  or asking about an unsaved transcript. Its labels follow the interface language (not yet seen
  on a Mac). Closing the operator window behaves as on Windows (the app quits, or hides to the
  menu bar if the operator asked for that); the Dock icon brings a hidden window back.
- **Quit in the Dock and a log-out ask too.** These, and a restart or a shutdown, skip the
  menu: AppKit asks the application delegate `applicationShouldTerminate:`, which tao does not
  implement, so the app ended at once and an unsaved transcript went with it.
  `lifecycle::guard_termination` adds the method to tao's delegate. With nothing to lose, or once
  the operator has answered, the app ends straight away. With a live session, or lines that are
  neither saved nor in the history, the request is refused and the tray's Quit runs instead: the
  window comes to the front and asks.
  For a **log-out, restart or shutdown** that means macOS stops it and says that Live Translation
  interrupted it, as it does for any application with an unsaved document; once the question is
  answered the app quits by itself, and the log-out has to be asked for again. A window that has
  stopped answering is given up on after three seconds and the app quits, so it can hold up one
  log-out and not the next; Force Quit always works. The answer is refused rather than deferred
  (`NSTerminateLater`) because a deferred one holds the run loop that the question's page needs.
  **Not tried on a Mac yet**: only type-checked and covered by tests of the decision itself.
- **The interface speaks macOS where it differs.** `src/lib/platform.ts` is the interface's one
  test of the system. `src/lib/i18n/mac.ts` replaces, in all three languages, every message that
  names a Windows place: the Keychain for Credential Manager, the menu bar for the notification
  area, System Settings paths for `ms-settings:` ones, "this Mac" for "this PC". Components are
  unchanged. Shortcuts use Command, are announced as Meta and written as macOS writes them
  (⇧⌘P); Control is left alone, as Windows leaves the Windows key.
- **Per-feature `cfg`, as before.** The Windows code already keeps each system's implementation
  beside the shared logic of its feature (`loopback.rs`, `overlay.rs`, `export.rs`,
  `support.rs`); macOS follows the same pattern rather than a new `platform/` layer.
- **Distribution.** Each GitHub release attaches an Apple silicon disk image signed with the
  Developer ID, notarised and started once (`release.yml`, job `macos`, on what `macos-build` made),
  and is published only once it is there; its `homebrew` job then points the `live-translation` cask in
  [`fmadore/homebrew-tap`](https://github.com/fmadore/homebrew-tap) at that image
  ([Homebrew](#homebrew)). The Mac App Store version is free, like Windows; the trial and unlock proposed in #195
  were dropped on 4 November 2026. It is the only sandboxed build, which the core recognises by
  `APP_SANDBOX_CONTAINER_ID`, and shows no support link (App Review Guideline 3.1.1). See
  [mac-app-store.md](mac-app-store.md).
- **Two signed variants of one build for testing** (`.github/workflows/macos.yml`):
  - the direct app, in a disk image, with the hardened runtime and one entitlement, the
    microphone (`src-tauri/macos/Entitlements.plist`), as a Developer ID build will be;
  - the sandbox spike, the same app re-signed ad hoc inside the App Sandbox
    (`src-tauri/macos/Sandbox.plist`: network client, microphone, user-selected files), to learn
    early what a Mac App Store build breaks. No App ID: that needs a provisioning profile.

## Building from source

With Xcode Command Line Tools, rustup, Node and CMake installed, build the Cohere helper, then the
app with the configuration that bundles it:

```bash
npm ci
node scripts/build-transcribe-helper.mjs aarch64-apple-darwin
npm run tauri build -- --bundles app --config src-tauri/tauri.cohere.conf.json
```

The app is `src-tauri/target/release/bundle/macos/Live Translation.app`, signed ad hoc. Without the
helper and its `--config`, the build succeeds and the app starts, but Cohere Transcribe is missing
from it: `Contents/MacOS` should hold both `live-translation` and `transcribe-helper`.

## Getting a test build

1. GitHub → **Actions → macOS test build**. Every change to the app on `main` builds one, and
   **Run workflow** any other branch. For a signed and notarised build as well, **Run workflow** on
   the branch with *sign* ticked (needs the secrets below).
2. Download the artifact `live-translation-macos-<commit>` (kept 14 days). It holds:
   - `Live Translation_<version>_aarch64.dmg`, the direct app;
   - `Live-Translation-sandbox.zip`, the sandboxed app;
   - `commit.txt`, the commit it was built from.

   With *sign* ticked, `live-translation-macos-signed-<commit>` holds the disk image of the same
   build signed with the Developer ID and notarised, made the way a release makes its own: the way
   to try a change to the signing without a release.
3. Copy it to the Mac. From Windows: `scp live-translation-macos-*.zip user@<address>:~/`.
   A file copied this way is not quarantined, so Gatekeeper does not ask; downloaded in Safari,
   an ad-hoc build is refused as "damaged" until it is cleared:
   `xattr -dr com.apple.quarantine "/Applications/Live Translation.app"`. A notarised build
   only asks the usual question.

### Developer ID secrets

Needed by every release (the disk image) and optional for a test build. The Developer ID
certificate made for Kalamu belongs to the team (`3HMSG8WB7K`), not to one app, so the same six
repository secrets work here (Settings → Secrets and variables → Actions):
`APPLE_CERTIFICATE` (the `.p12`, base64), `APPLE_CERTIFICATE_PASSWORD`,
`APPLE_SIGNING_IDENTITY` (`Developer ID Application: Frédérick Madore (3HMSG8WB7K)`),
`APPLE_ID`, `APPLE_PASSWORD` (an app-specific password) and `APPLE_TEAM_ID`. The test-build workflow
reads them only when run by hand with *sign* ticked, never on a push, and both it and the
release stop if one is missing rather than silently sign ad hoc. Each signs in a job of its own
([`mac-disk-image`](https://github.com/fmadore/Live-translation/blob/main/.github/actions/mac-disk-image/action.yml)), on what another built: npm and Cargo
packages run their own code while they build, and could read the secrets of their job. A signed build keeps its microphone and System Audio
Recording permissions and its Keychain access across rebuilds; an ad-hoc build may be asked
again after each one.

### Homebrew

A cask installs the same signed and notarised disk image into `/Applications` and follows releases
with `brew upgrade`:

```bash
brew install --cask fmadore/tap/live-translation
```

Until the repository meets
[Homebrew's acceptance policy](https://docs.brew.sh/Package-Acceptance-Policy) for self-submitted
casks, the cask lives in the maintainer's own tap,
[`fmadore/homebrew-tap`](https://github.com/fmadore/homebrew-tap) (`Casks/live-translation.rb`).
`brew uninstall --cask --zap live-translation` removes the app and its local data folder, caches
and preferences (API keys stay in the Keychain until removed in Settings).

Once a final release is published (or a published release is rebuilt with a new disk image),
`release.yml`'s `homebrew` job computes the disk image's SHA-256 and updates the cask's `version`
and `sha256` through GitHub's contents API, leaving a newer cask alone. The tap's own *Tests*
workflow then runs `brew style`, `brew audit --cask --new` and an install and `--zap` uninstall on
a Mac.

The job reads the repository secret `HOMEBREW_TAP_TOKEN`, a fine-grained personal access token
(GitHub → Settings → Developer settings → Fine-grained tokens) with *Repository access* set to
`fmadore/homebrew-tap` alone and *Contents: Read and write* (the same token scope Kalamu uses).
Without it the job warns without holding the release, and the cask can be updated by hand;
`brew livecheck --cask fmadore/tap/live-translation` reports when it is behind.

## Test checklist: a day on a Scaleway Mac

A Scaleway Mac mini has speakers but **no microphone**, and VNC carries neither direction of
sound. So system audio is tested by playing files on the Mac itself (`afplay`), and the
microphone only for its permission and error paths, unless a virtual input such as BlackHole
is installed for the day. Tick each box and note failures in [Results](#results): what you did,
what you expected, what happened, with a screenshot or the log.

**Before:** a cloud provider test key with a low spending cap (Gemini, OpenAI or Mistral), the
artifact on the Mac, and macOS's version noted (`sw_vers`). To keep the app's log, start it
from Terminal:

```bash
RUST_LOG=live_translation_lib=debug,warn "/Applications/Live Translation.app/Contents/MacOS/live-translation" 2>&1 | tee ~/lt-direct.log
```

The speech samples ship inside the app:
`/Applications/Live Translation.app/Contents/Resources/fixtures/rehearsal-en.wav` and
`rehearsal-fr.wav`. Play one, in a second Terminal, with `afplay <file>`.

### Part A: the direct app (disk image)

- [ ] Open the disk image, drag the app to Applications, open it. Both windows appear: the
      operator window, and the transparent caption overlay with no frame or shadow.
- [ ] **Keyless demonstration:** the engine *Built-in demo* plays captions with no key, no
      network and no audio captured.
- [ ] **Whisper offline:** download the Tiny or Base model; start a session with *System audio*
      as the source and the Mac mini's speakers as the output; `afplay rehearsal-en.wav`.
      macOS asks for *System Audio Recording*, naming Live Translation with the description
      text. Allow: captions appear in the overlay and the transcript; the level meter moves.
- [ ] **Whisper on Metal:** the log says `Whisper model loaded device=metal`; time the same
      recording with *Use the graphics processor* on and off (`device=cpu`), and try Large v3
      Turbo. A silent stretch produces no captions (speech detection).
- [ ] **French and translation:** the same with `rehearsal-fr.wav`, spoken language French, and
      translation into English.
- [ ] **Cohere:** download Cohere Nano; caption `rehearsal-fr.wav` with it; the log says
      `cpu: cohere helper`. Note how long each window takes next to Whisper Small's.
- [ ] **Refusal:** System Settings → Privacy & Security → *Screen & System Audio Recording*
      (*System Audio Recording Only* section): turn Live Translation off, restart the app, start
      again. Note exactly what happens: an error, or a session that runs silent. A silent
      session counts as a failure to fix.
- [ ] **Output list:** the system-audio picker lists the speakers and any other output. If a
      USB headset is at hand, it is listed and its output is captured, not its microphone.
- [ ] **One application:** open a YouTube video in Chrome (or Firefox, or play a file in
      QuickTime Player); in system capture choose *One application* and that app. Captions
      follow it; `afplay` in Terminal at the same time is not captioned. Quit the app: the source
      stops with an error and nothing else is captured. Try Safari too and note what happens
      (expected: silence, as the interface warns).
- [ ] **Device change:** with a session running on the speakers, plug or unplug an output
      (or create one in Audio MIDI Setup). The device lists refresh without pressing Refresh.
- [ ] **Rate change:** with a session on the speakers, change their format in Audio MIDI Setup:
      the log says the tap's format changed, and the captions go on. The same with AirPods as
      the output when a call opens their microphone.
- [ ] **Microphone path:** with no input device, starting a microphone session fails with an
      error rather than running silent. With BlackHole installed, macOS asks for the
      microphone once with the description text, and captions follow what is played into it.
- [ ] **Cloud provider:** paste the test key (⌘V works in the field), start a cloud session on
      system audio, play a sample. Quit and reopen: the key is still there (Keychain). Note any
      Keychain password prompt.
- [ ] **Overlay:** move mode lets you drag and resize it; locking makes it click-through again
      (clicks reach the window behind). Typing in another app while captions run: the overlay
      never takes the keyboard.
- [ ] **Full screen:** open a file in Keynote or a video in Safari full screen; the overlay
      stays above it. Switch Spaces (Control-→): it follows. ⌘H on Live Translation: the
      overlay stays.
- [ ] **Second display:** with **Captions on a second display** on, each display has an overlay above
      a full-screen app. Unplug that display: its overlay goes, and comes back with it. Turn the
      setting off: the second overlay closes and the app carries on.
- [ ] **Export:** save the transcript as TXT, Markdown, WebVTT and SRT: the Save panel opens,
      remembers the folder, asks before replacing an existing file, and writes a folder and file
      name with accents (`~/Documents/Données Frédérick/transcription.md`).
- [ ] **Links:** the support link and the Zoom guide open in Safari.
- [ ] **Quit:** with unsaved lines and History off, ⌘Q asks about them; with a live session, it
      stops it first.
      With *Keep running in the menu bar when I close this window* on, the red button hides the
      window; the menu-bar icon and the Dock icon bring it back.
- [ ] **Quit from outside the app:** Quit in the Dock icon's menu, `osascript -e 'quit app "Live
      Translation"'` and Apple menu → Log Out, each with nothing to lose (the app ends at once; with
      History on, unsaved lines count as nothing to lose), with unsaved lines and History off, and
      with a live session (the window comes forward and asks; macOS says
      the log-out was interrupted). After Save or Discard the app quits, and the log-out then
      goes through. Cancel keeps the app and its transcript.
- [ ] **Sleep:** with a session running, sleep the Mac (Apple menu → Sleep) and wake it over
      VNC. Note what the source does.
- [ ] **WebKit:** make the operator window narrow and then full screen; nothing scrolls
      sideways or overlaps. Switch the interface to French and German.
- [ ] **Mac wording:** Settings and the API key panel say Keychain and menu bar, never
      Credential Manager, the notification area or "this PC", in all three languages; the
      keyboard help writes ⇧⌘Space, and ⇧⌘Space starts and stops a session.

### Part B: the sandboxed app

Quit the direct app first. Unzip `Live-Translation-sandbox.zip` (Finder or `ditto -x -k`) and
start `Live Translation (sandbox).app` from Terminal the same way, logging to
`~/lt-sandbox.log`.

- [ ] It starts; its data is in `~/Library/Containers/io.github.fmadore.live-translation/`.
- [ ] Whisper: the model downloads into the container and captions system audio
      (`afplay`). **The main question of the spike: does the tap work inside the sandbox?**
- [ ] Cohere: the helper starts inside the sandbox it inherits and captions the same recording.
- [ ] Cloud provider over the network; the key saved and read back from the Keychain.
- [ ] Export to `~/Documents` and to a new folder; replacing an existing file works. Note
      whether the log says the write fell back to writing in place. The next export, and the one
      after a restart, opens in the folder of the last one, never in the app's container.
- [ ] Links open in Safari; the support link (Buy Me a Coffee) is absent from Settings and the
      start screen, as in the store build.
- [ ] One application, as in Part A: does the tap work for a single app inside the sandbox?

### Results

Copy into the issue, one line per failure; keep "CI passed", "native automated test passed"
and "real meeting passed" apart.

| Part | Step | Build (commit, signing) | macOS, Mac | What happened |
| --- | --- | --- | --- | --- |
| | | | | |

## First run (10–11 November 2026)

An M2 Mac mini, macOS 26.7.3, no microphone; built from `main` at `f42ae86` with
`npm run tauri build` (ad hoc signature, not notarised), then retested with the fixes below.
The windows were driven through the macOS accessibility interface rather than by hand, so
everything here is "native automated test passed", not "real meeting passed".

**Worked as designed:** the README's checks (921 Vitest tests, 430 Rust tests, Clippy, the
Whisper smoke test on Metal); the bundle (hardened runtime, microphone entitlement, both usage
descriptions, macOS 15 minimum, arm64 only, no non-system library); both windows, the overlay
at the screen-saver level and fully transparent; the keyless demo; the Base model downloaded,
verified and run on Metal (Rehearse); System Audio Recording asked for with the app's own text,
and captions from `afplay` once allowed, without restarting the session; one application
(QuickTime Player) captured while `afplay` was left out, and its quitting ending the source
instead of widening to the output; device lists refreshed on an output appearing and going, and
a removed output ending the source; the Save panel (accented name, Replace, no staging file left
behind); a key saved to the login Keychain, kept across a restart with no prompt, and removed;
⇧⌘Space, ⇧⌘P and ⇧⌘O; ⌘Q stopping a live session and asking about unsaved lines; hiding to the
menu bar and back through the Dock; overlay move mode (arrows nudge, Enter locks, no longer
focusable afterwards); the Mac wording in all three languages. **In the App Sandbox:** the tap
captures system audio (the spike's question), the model downloads into the container, export
writes in place and truncates a longer file it replaces, and the support link is absent.

**Found and fixed on this branch:**

- *Stop hung on "Stopping…"* when a system-audio session was stopped while the System Audio
  Recording question was still on screen. Until it is answered, `coreaudiod` makes every I/O
  call of the app wait (stopping or destroying an I/O proc, creating the next one), and the
  capture thread waiting there still held the session's audio channel, which a local Whisper
  source reads until it closes. Stop already gave up on such a thread after three seconds; now
  the source stops waiting for its input too (`ActiveSession::abandoned`), and the tap lets go
  of its capture state first and is taken down on a thread of its own (`audio/tap.rs`). Retested:
  Stop takes four seconds with the question unanswered.
- *A refused permission looked like a quiet room*: after "Don't Allow" the tap runs and delivers
  exact zeros, with no error. While another process plays into what is tapped and only zeros
  arrive for three seconds, the meter events are marked `silenced` and the interface names the
  setting to open (`SilenceWatch` in `audio/loopback/macos_impl.rs`). Retested: the hint appeared three
  seconds into `afplay` on a refused build and went once it stopped. There is no public API to
  ask for the permission itself; a stream that really plays digital silence (a call joined
  while everyone is muted, with its output open) shows the same hint until the first real
  sound. That sound proves the permission was granted, so the hint then stays away for the
  rest of the capture, through any later pause in the call (#232; not yet tried in a real call
  on a Mac). While the question is still on screen nothing is shown: Core Audio answers nothing until then, and
  the question is in front of the operator anyway.
- *No microphone* was reported as a blocked privacy setting (`'!obj'` from a default input
  device that does not exist) and the picker still offered "System default"; it now says no
  microphone is connected, in both places.
- *A closed application or a disconnected output* is worded in full (`error.applicationClosed`,
  `error.outputDisconnected`) instead of an English detail, and a local Whisper source reports a
  capture failure as the capture's, not as "Local transcription could not finish".
- *The single-instance plugin failed in the sandbox* (its socket is in `/tmp`) and logged an
  error at every start; it is not installed there, where Launch Services keeps one instance.
- *RAUMMIKROFON broke as RAUMMIKROFO/N* in WebKit, whose text is a little wider than WebView2's,
  and the hidden date input of History overflowed its box by 2px; the tray logged a warning on
  every ⌘Q for the application menu's event.

**Found while taking the App Store screenshots, and fixed:**

- *The overlay vanished over full-screen applications* (Preview in full screen and its slideshow;
  the same holds for Keynote, PowerPoint or a browser in full screen). For an application with a
  Dock icon, macOS lets a window into another application's full-screen Space only if it is a
  non-activating panel, whatever its level and collection behaviour; tried in a prototype, a
  plain window with the panel's style bit stays out and a panel stays in. The overlay's class is
  now switched to an `NSPanel` subclass that keeps tao's `focusable` ivar and focus methods
  (`overlay.rs`), checked to have the same layout first. Retested: on the desktop, over a
  full-screen window and over a slideshow; move mode, the arrow keys and Enter still work.
- *The audio test said "WASAPI loopback"* on a Mac, in all three languages; `i18n/mac.ts` now says
  "system audio".
- *The audio check's tick went away when the test stopped.* The tap's private aggregate device is
  invisible to other applications but not to this one, which saw it as an input that appeared and
  vanished with each capture, as if a device had been plugged in. Every device list now leaves
  the app's own devices out (`audio::is_own_device`).

**Found in the code, fixed, not yet retried on a Mac:** a history entry's duration could run past
the session (one recorded "17:08" for a talk of under a minute that was stopped after three
minutes), as if the entry stayed open after Stop until the next action. Three ways to it were
found by reading the code; the 17:08 case itself was not reproduced, so which one it was is not
known.

- *A run whose every source ended by itself* (a provider failure, a capture that died) had no
  Stop to close its record, which stayed open until the next Start or quit. The last source to
  end now closes it.
- *A line committed after the record had closed moved its duration.* A turn still in flight is
  committed by whatever comes next, and a caption that waited past the stop was committed by the
  next Start, into the closed record, with the duration measured to that moment: seventeen
  minutes later is exactly 17:08. Such a line is still kept, but an ended record's duration no
  longer moves (`history.ts`).
- *The whole-session Idle only committed the turns in flight*, leaving the record to Stop, which
  closes it once the core has answered and not at all when that call fails; the core also ends a
  session with no Stop behind it, when a preflight test needs the devices. The Idle now closes the
  record as well, keeping an end time Stop already set and ignoring the previous run's late Idle
  (`sessionStatus.ts`).

**Cloud provider, after the fixes:** Gemini live translation (English sample to French) through
Rehearse, in the direct and the sandboxed build: the WebSocket connects through the system's
TLS (Security.framework, where Windows uses SChannel) and is set up in under half a second,
the captions arrive in French, Gemini's planned session handovers (about every nine minutes)
reconnect without a gap, Stop drains and ends cleanly, and the sandbox's network entitlement
covers the WebSocket. The key there was copied into the app's entry with `security
add-generic-password`, so macOS asked for the login password at the first two reads in each
build (one to check a key exists, one at Start); a key pasted into the app's own field asks
nothing. While that question waits, Start only says "Starting…". Not tried: OpenAI, Mistral,
and a cloud session on system audio rather than the bundled sample.

**Not done in that run:** microphone capture (no input device), click-through, Spaces and full
screen, sleep, the support and Zoom links, SRT/WebVTT export, and turning System Audio Recording off in System Settings after allowing it (the refusal was
tested by answering "Don't Allow"). Also seen: the first session after a restart
waits about 7 s on "Starting…" while Metal compiles Whisper's shaders, and the application menu
stays in English when the interface is French or German.

**Building locally:** `npm run tauri build` makes the disk image by asking Finder, through
AppleScript, to lay out its window; from a terminal without the Automation permission that
waits for an answer and then fails. `CI=true npm run tauri build` skips the layout, as CI does.

## Second run (7 December 2026)

An M1 Mac mini (Macmini9,1), macOS 26.7.3, speakers and an HDMI display, no microphone; the
notarised 1.18.0 disk image from the release, started with `open` so that the app, not a
terminal, owns its privacy permissions. Driven through the accessibility interface, so again
"native automated test passed", not "real meeting passed".

**Passed:** the System Audio Recording question at the first system-audio Start, with captions
once it was answered and no restart; Whisper Base on Metal; the silence hint; **turning System
Audio Recording off in System Settings** (macOS ends the running app at once, losing an unsaved
transcript; after a relaunch nothing is asked, the tap delivers zeros and the hint names the
setting within three seconds, so a refusal never passes for a working session); SRT and WebVTT
export as well as TXT and Markdown, into a folder with accents, Replace asked; the support link
and the Zoom guide open Safari; clicks on the overlay reach the window behind; ⌘Q asks about a
live session, then about unsaved lines.

**Found and fixed: the overlay left full-screen applications again from 1.17.0.** Every start
logged `overlay stays a window: tao's window and the panel differ in layout`, and the window
server showed the overlay on screen over the desktop and off screen over a full-screen
TextEdit. `make_panel` looked for tao's ivar by its name, `focusable`; tao 0.37.3 (in 1.17.0)
declares `TaoWindow` with objc2's `define_class!`, which keeps its state in one ivar named
`ivars` and a `drop_flag`, so the check failed and the panel was skipped. The panel class now
copies the layout of whatever tao class it finds (each ivar at its offset, with its encoding)
and tao's own `canBecomeKeyWindow` and `canBecomeMainWindow`, and the swap still happens only
when every offset matches. The *macOS test build* workflow now fails when that warning appears in either variant's startup log, so a tao update cannot skip the panel silently again.

**Also seen:** the overlay, not yet placed, sat in the middle of a 1920×1080 display, and at
its level over the operator window's own dialogs (the quit questions); it now starts along the
bottom of the primary display (`placement::place_new_overlay`). The last caption stays after
Stop only for its hold time, as during a session, then fades. SRT and WebVTT times count from
Start, as the session clock does, so a session that waited on the permission question begins
minutes in; left so, since every other timing in the transcript uses that clock. The exports
called the system-audio speaker "System" where the interface says "Remote"; they now use the
interface's words, Room and Remote.

**Later the same day, passed:** *one application* (QuickTime Player, one process): its speech
was captioned while a sentence `afplay` played at the same time was left out; quitting QuickTime
ended the session with "The application being captioned has closed…" and kept the transcript,
never widening to the whole output; with the permission refused, the silence hint appears in this
mode too. **Sleep**: the Mac slept for five minutes in the middle of a session (all output audio)
and, once woken, the next sentence was captioned in the same session with no restart. **The
operator features of 1.15.0 to 1.17.0**: ⌘⇧M marker, ⌘F find, the overlay notice (gone at Stop),
⌃⌥⇧P and ⌃⌥⇧O with another application in front, Text size (130%), and several saved sessions
saved to a folder (a second save named the copies "(2)", nothing overwritten) and deleted with one
question.

**Found and fixed:** after a Rehearse, the pre-flight row read "System audio was receiving
sound" with a tick although System Audio Recording was refused and every real session received
only zeros: the sample's levels arrive as the system source and latched the check
(`preflightController.svelte.ts`, `noteLevel`; Windows too). A rehearsal no longer ticks it. The
application menu had no Settings… (⌘,) item; it now has one, after About. The application
chosen for *one application* is not kept across a relaunch, as
[application-capture.md](application-capture.md) decides: a process id means nothing after a
restart.

**Not done in that run:** Spaces (one desktop), cloud engines and the spending guard, the
microphone, the sandboxed build.

## Third run (21 December 2026, 2.4.0 sandboxed)

An Apple silicon Mac Studio, macOS 27.2, Mac Studio Speakers and a 1920 × 1080 display, no
microphone; the **2.4.0 sandboxed build** (`Live Translation (sandbox).app`, ad hoc signed with
`Sandbox.plist` and `Helper.plist`), driven through the accessibility interface while refreshing
the 10 Mac App Store screenshots ([store-screenshots/mac](store-screenshots/README.md#mac-app-store)).

**Passed inside the App Sandbox:** startup in `~/Library/Containers/io.github.fmadore.live-translation/`
with `overlay is a non-activating panel`, `Settings…` in the application menu, Light theme, Mac
wording across all views and no support link or update checks; Whisper Base downloaded into the
container, loaded on Metal (`device=metal`), reused from the 3-minute cache and captioned
`rehearsal-en.wav`; **Cohere Transcribe 2 (`transcribe-helper`)** downloaded Cohere Nano (503 MiB)
into the container, launched inside the inherited sandbox (`Cohere model loaded in its helper`),
and captioned both `rehearsal-en.wav` and live system audio (`afplay`); **one-application capture
inside the sandbox** listed QuickTime Player via `proc_pidinfo`, captioned it live with Cohere
Nano, and quitting QuickTime stopped the source cleanly with the application-closed error and
recovery banner without widening to all audio; `.csv` Names and terms import via the native Open
panel; Markdown export via the native Save panel (`no access beside the export (App Sandbox);
writing it in place`, speaker label `Remote`); `Dictate` no-microphone error path; full-screen
overlay floating above both full-screen Safari and full-screen Preview Slideshow; Gemini first-use
consent dialog (`Send audio to Google Gemini?`), Keychain storage surviving restart with no prompt,
live bilingual translation (`English + German` from French speech) with actual billed usage
reporting, saved overlay positions, transcript search, timestamped markers, break-notice form,
Captions in Zoom dialog and titled transcript history.

**Observed / fixed:**

- *System Audio Recording consent prompt did not appear automatically* on macOS 27.2 (with another
  user also logged in and an ad-hoc sandboxed build), leaving `AudioDeviceStart` waiting in
  `coreaudiod` until Stop abandoned it after three seconds (and teardown logged a 90 s wait).
  Once `Live Translation (sandbox).app` was added under *System Settings → Privacy & Security →
  Screen & System Audio Recording → System Audio Recording Only*, both all-output and
  one-application taps worked immediately. Fixed in `audio/loopback/macos_impl.rs`
  (`start_tap_with_stall_hint`): if `Tap::start` is still waiting after five seconds, a watchdog emits `silenced` meter events so
  the interface immediately names the System Settings pane instead of sitting on "Listening…".
- *Compact export-format dropdown styling on WebKit*: `ExportFormatSelect` (`compact`) used a raw
  `<select>` without `appearance: none`, so WebKit drew a smaller native macOS Aqua popup pill
  beside the custom-styled `Last 10 minutes` `<Select>` and buttons in `TranscriptActions`. Fixed
  by using `<Select compact>` so both dropdowns share `.ui-select.compact`.

**TestFlight build 33 (21 December 2026, `app-store.yml` run `50811677430`):** installed from
TestFlight to `/Applications/Live Translation.app` on the same Mac Studio (macOS 27.2). Verified
live: StoreKit 2 loaded all three consumable tip products from Apple's servers (`Small tip $1.99`,
`Medium tip $4.99`, `Large tip $9.99`), the idle start-screen footer showed `Leave a tip…` (no Buy
Me a Coffee link), clicked through to *Settings → App → Support development*, hid while a session
ran, and completed a Sandbox purchase; the compact `ExportFormatSelect` dropdown matched
`Last 10 minutes` and the toolbar buttons in both running and idle transcript views.

## Fourth run (29–30 December 2026, 2.8.0 DMG and 2.7.0 TestFlight)

An Apple silicon Mac Studio (`Mac17,14`, Apple M5 Max, 128 GB RAM), macOS 27.2 (build 26B118),
Mac Studio Speakers and a 1920 × 1080 display, no microphone; driven through the accessibility
interface on both the **2.8.0 release disk image** (`Live.Translation_2.8.0_aarch64.dmg`, SHA-256
verified against GitHub and matching `fmadore/homebrew-tap`) and the installed **TestFlight 2.7.0
build (47.3)** inside the App Sandbox.

**Passed in the 2.8.0 disk image (direct build):**

- **Bundle & signing:** `Live Translation.app` (`2.8.0`, `arm64`, `LSMinimumSystemVersion 15.0`)
  passes `codesign --verify --deep --strict`, `spctl -a -vv` (`Notarized Developer ID`) and
  `xcrun stapler validate`, with hardened runtime on both `live-translation` and
  `transcribe-helper` and only system frameworks/libraries linked (`otool -L`).
- **Overlay & controls:** starts as `LiveTranslationOverlayPanel` (`layer=1000`), transparent
  with no frame or shadow; Built-in demo captions in both windows; Move mode → *Lock into place*
  immediately restores click-through; Pause/Resume, Add marker, Hide/Show overlay, break notice,
  ⌘H keeping the overlay visible while hiding the operator window, and floating above full-screen
  Safari.
- **Local engines & benchmark (`Test this computer`):** Whisper Base (57 MB) downloaded in 1 s,
  loaded on Metal (`device=metal`, 6.8 s first shader compile), reused instantly from the 180 s
  cache, released cleanly after 3 min idle, showed streaming interim words within 5 s, and ran on
  CPU (`device=cpu`) when switched off; offline FR→EN translation ran on `rehearsal-fr.wav`.
  Cohere Nano (503 MB) downloaded in 6 s and ran cleanly in `transcribe-helper` (~546 MB RSS),
  exiting with zero orphan processes on Quit. **Test this computer** measured Whisper Base on
  M5 Max Metal as **15× faster than the processor** (1 min/hr vs 15 min/hr; keeps up with two
  sources) and Cohere Nano at **7 min/hr** (two sources; recommended *Best for live captions here:
  Cohere Nano*).
- **Transcribe a recording & v2.8.0 silence fix ([#415](https://github.com/fmadore/Live-translation/issues/415)):**
  transcribed a 28.78 s WAV (4 s noise + `rehearsal-en.wav` + 4 s silence) with explicit
  *Spoken language = English* in **0.22 s** (~130× real-time) with zero hallucinated words over
  noise or silence; *Copy* with *Include times* produced timestamped text (`0:00:03`).
- **Audio & exports:** `Dictate` no-mic recovery banner with *Open system settings*; `System audio`
  listed `Mac Studio Speakers (default)` and `QuickTime Player`; Core Audio tap (`48000 Hz`, 2 ch)
  triggered the 5-second `stall_after=5s` hint cleanly, stopped without hanging, and reset the
  `REMOTE` meter to `0`; Word (`.docx`) and SubRip (`.srt`) saved via `NSSavePanel` (`SAVED`).
- **Localisation, menu bar & quit:** switching `EN → FR → DE → EN` translated the native macOS
  application menu bar live (`Fichier`/`Ablage`, `Réglages…`/`Einstellungen…`,
  `Quitter`/`Beenden`) and kept Mac wording in all three languages; Light theme rendered cleanly;
  *Hide to the menu bar* and reopen worked; ⌘Q while live ran the two-step safe quit flow; second
  launch showed the opt-in *Check for new versions?* prompt.

**Passed in TestFlight 2.7.0 (build 47.3, App Sandbox):**

- Launched cleanly inside `~/Library/Containers/io.github.fmadore.live-translation/` with
  `Captions` at `layer=1000`; **Buy me a coffee** and **Updates / Check for new versions** absent;
  **StoreKit 2 tip jar** showed *Leave a tip…* when idle, hid while live, and loaded all three
  products in EUR (`Small tip 1,99 €`, `Medium tip 5,99 €`, `Large tip 9,99 €`,
  [#203](https://github.com/fmadore/Live-translation/issues/203)); Whisper Base downloaded into
  the container and captioned `rehearsal-en.wav` on Metal; `Test audio` triggered the 5-second
  stall hint and stopped cleanly; Markdown export wrote via `openAndSavePanelService` (`SAVED`);
  ⌘Q exited cleanly.
- *Mac App Store* workflow run `52771209928` on tag `v2.8.0` passed *Sandboxed build starts (Apple
  silicon)* (verifying container creation and disk-image data migration); *Sign and upload to App
  Store Connect* was cancelled twice at 15 m waiting on GitHub `macos-26` ARM64 runner capacity.

**Found and filed:**

- **Outer `.dmg` not notarised or stapled** ([#440](https://github.com/fmadore/Live-translation/issues/440)):
  `Live Translation.app` inside `Live.Translation_2.8.0_aarch64.dmg` is notarised and stapled,
  but `spctl -a -vv -t open --context context:primary-signature` rejects the outer `.dmg` as
  `Unnotarized Developer ID` and `xcrun stapler validate` reports no stapled ticket.
- **Overlay Dock overlap, Move mode focus, and minor macOS polish**
  ([#441](https://github.com/fmadore/Live-translation/issues/441)): default bottom placement
  `(48, 880, 1824×160)` extends past the `1920×960 at 0,30` work area onto the Dock; clicking
  *Move overlay* leaves keyboard focus on the operator window's *Done* button rather than the
  overlay panel; *Use the graphics processor* mentions `Hexagon NPU` on macOS; Cohere Nano with
  auto-detect logs `whisper_lang_str: unknown language id -1` per window.
- Running the ad-hoc CI sandbox build (`Live-Translation-sandbox.zip`, `signer:none`) alongside an
  installed TestFlight build (`3HMSG8WB7K`) triggers a `secinitd` container-ACL prompt that is
  suppressed under macOS 27.2 multi-user sessions, blocking sandbox startup until cleared.

## Not done yet

1. **The rest of the first-run checklist** (above): microphone capture on a Mac with an input
   device, Spaces switching, and testing the oldest macOS supported (14.6 if it runs there).
2. **Mac App Store**: re-run `app-store.yml` run `52771209928` (`--failed`) to upload `v2.8.0` to
   App Store Connect once `macos-26` runners are available, then submit ([mac-app-store.md](mac-app-store.md)).
3. **Follow-up fixes from the fourth run**: outer `.dmg` notarisation/stapling
   ([#440](https://github.com/fmadore/Live-translation/issues/440)) and overlay/polish items
   ([#441](https://github.com/fmadore/Live-translation/issues/441)).
