# Live Translation & Subtitles 1.18.2

A first Linux beta, as `.deb`, `.rpm` and AppImage packages, and an operator window that fits
small screens on every system.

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
- **The overlay shows its captions** on a desktop without a graphics processor, where it showed
  nothing: the app starts with WebKit's accelerated compositing off
  ([#321](https://github.com/fmadore/Live-translation/pull/321)).

## Fixes

- **The operator window fits small screens.** It opened at 1200×820 with a 980×660 minimum, so
  on a 1366×768 laptop, at 125 % scaling on a 1080p one, or on a 1024×768 projector, its title
  bar and controls could be out of reach, with no way to bring them back. At launch the window
  now shrinks to the screen's free area and centres there when it does not fit; a window that
  fits is left where it was ([#321](https://github.com/fmadore/Live-translation/pull/321)).

## Under the surface

- The release workflow builds, checks and attaches the Linux packages, and publishes a release
  only with all nine files.

No command, event, error id, capability or CSP change. Nothing new is sent anywhere on Windows or
macOS. The [privacy policy](https://live-translation.frederickmadore.com/privacy.html) has a new
date, 7 December 2026, for the Linux packages alone: their keyring, their data folder and the
optional version check.

Everything in [1.18.1](https://github.com/fmadore/Live-translation/releases/tag/v1.18.1) is
included: the Mac overlay over full-screen apps again, no audio tick from a rehearsal, the
overlay starting along the bottom, and Room and Remote in saved transcripts.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_1.18.2.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v1.18.2/Live.Translation_1.18.2.msixbundle),
  with native x64 and ARM64 packages at version **1.18.2.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_1.18.2_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.
- **Linux (beta), x64:** `Live.Translation_1.18.2_amd64.deb`,
  `Live.Translation_1.18.2_x86_64.rpm` or `Live.Translation_1.18.2_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-1182-handoff)
records the package checks and the remaining Store steps.
