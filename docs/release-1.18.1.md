# Live Translation & Subtitles 1.18.1

The fixes from a day of testing the Mac app on a real Mac: the overlay stays over full-screen
apps again, the pre-flight check no longer passes on a rehearsal, the overlay starts along the
bottom of the screen, and saved transcripts name their speakers as the window does. And a first
Linux beta, as `.deb`, `.rpm` and AppImage packages.

## Fixes

- **The Mac overlay disappeared over full-screen apps again** from 1.17.0, over full-screen
  slides, video or a browser. The library update in 1.17.0 changed how its window is built, so
  the app's check refused to turn the overlay into the floating panel macOS shows above
  full-screen apps, and left it an ordinary window. The panel now follows that window's layout
  whatever it is, and the Mac test build fails if the overlay ever stays a window again
  ([#317](https://github.com/fmadore/Live-translation/pull/317)).
- **A rehearsal no longer ticks the audio check.** The bundled sample plays as system audio, so
  after a Rehearse the pre-flight checklist said *System audio was receiving sound* even when
  the app could not record the computer's sound: on a Mac, with System Audio Recording turned
  off. The meters still follow the sample; only the check waits for real audio, on Windows and
  on a Mac ([#318](https://github.com/fmadore/Live-translation/pull/318)).
- **The overlay starts along the bottom of the screen.** Until it is placed, the caption
  overlay now opens as a strip along the bottom of the main display, as **Snap to bottom**
  makes it, where the checklist already said captions would sit. It used to open in the middle
  of the screen, over the slides and, on a Mac, over the app's own questions. A placement you
  have made is kept as before.
- **Saved transcripts say Room and Remote,** as the window and the overlay do, instead of
  *Microphone* and *System* (*Salle* and *Distant* in French, *Raum* and *Remote* in German), in
  text, Markdown, SRT and WebVTT.
- **Settings… (⌘,) on a Mac.** The application menu has it after *About*, where every Mac app
  does; the gear in the window still opens the same settings.

## Linux, in beta

The first release with Linux packages, for x64 computers: a `.deb` for Debian and Ubuntu, an
`.rpm` for Fedora and openSUSE, and an AppImage for other distributions with glibc 2.35 or later.
They record the microphone or the sound of an output through PulseAudio or PipeWire, keep API
keys in the desktop's keyring, and run local Whisper on the graphics processor through Vulkan
when there is one. It is a beta, tried on Ubuntu 24.04 with GNOME in a virtual machine but not
yet on real hardware; the overlay works best on an X11 session, and capturing a single
application is not offered yet
([Linux notes](https://live-translation.frederickmadore.com/linux.html)).

- **Hearing of new versions.** No package manager updates these packages, so, as the Windows
  installer and the Mac disk image do, the app can check GitHub once a day for a newer release
  if you turn it on, and says so with a link to the release page
  ([#322](https://github.com/fmadore/Live-translation/pull/322)).
- **Fixes from the first run on a desktop.** The overlay showed nothing on a desktop without a
  graphics processor, and the window opened larger than a small screen, with its title bar out
  of reach. The app now starts with WebKit's accelerated compositing off, and fits its window
  to the screen at launch ([#321](https://github.com/fmadore/Live-translation/pull/321)).

## Under the surface

- Tauri 2.13 and `wasapi` 0.28, the library behind Windows audio capture.
- `serde_json` 1.0.157, for two advisories published on 7 December 2026 (RUSTSEC-2026-0649,
  RUSTSEC-2026-0650).

No command, event, error id, capability or CSP change beyond one new tray command for the Mac's
Settings…. Nothing new is sent anywhere on Windows or macOS. The
[privacy policy](https://live-translation.frederickmadore.com/privacy.html) now covers the Linux
packages (effective 7 December 2026): their keyring, their data folder and the optional version
check.

Everything in [1.18.0](https://github.com/fmadore/Live-translation/releases/tag/v1.18.0) is
included: Qwen LiveTranslate as a fifth translation engine.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_1.18.1.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v1.18.1/Live.Translation_1.18.1.msixbundle),
  with native x64 and ARM64 packages at version **1.18.1.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_1.18.1_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.
- **Linux (beta), x64:** `Live.Translation_1.18.1_amd64.deb`,
  `Live.Translation_1.18.1_x86_64.rpm` or `Live.Translation_1.18.1_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-1181-handoff)
records the package checks and the remaining Store steps.
