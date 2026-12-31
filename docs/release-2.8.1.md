# Live Translation & Subtitles 2.8.1

A maintenance release following hands-on testing of 2.8.0 on macOS and Linux: the macOS disk image
itself is now notarised and stapled, the default caption strip stays clear of the Dock and taskbar,
**Move overlay** moves keyboard focus straight to the overlay, and the Linux AppImage no longer
passes its bundled libraries to external tools. Saved setups, profiles and transcripts carry over
unchanged.

## Download

| Your computer | Recommended | Or a file from this page |
| --- | --- | --- |
| **Windows 11**, Intel or AMD | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | [Installer](https://github.com/fmadore/Live-translation/releases/download/v2.8.1/Live.Translation_2.8.1_x64-setup.exe), or the [MSI](https://github.com/fmadore/Live-translation/releases/download/v2.8.1/Live.Translation_2.8.1_x64_en-US.msi) for a PC you manage |
| **Windows 11**, ARM (Snapdragon) | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | None: both installers are made for Intel and AMD |
| **macOS 15 or later**, Apple silicon | [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754), or `brew install --cask fmadore/tap/live-translation` | [Disk image](https://github.com/fmadore/Live-translation/releases/download/v2.8.1/Live.Translation_2.8.1_aarch64.dmg), signed and notarised |
| **Linux**, x64 | | [.deb](https://github.com/fmadore/Live-translation/releases/download/v2.8.1/Live.Translation_2.8.1_amd64.deb) for Debian and Ubuntu, [.rpm](https://github.com/fmadore/Live-translation/releases/download/v2.8.1/Live.Translation_2.8.1_x86_64.rpm) for Fedora and openSUSE, or the [AppImage](https://github.com/fmadore/Live-translation/releases/download/v2.8.1/Live.Translation_2.8.1_amd64.AppImage) |

The two stores offer a new version once they have approved it, some days after this page. The Windows
installers and the Linux packages are not signed, so Windows shows a warning first:
[installing, step by step](https://live-translation.frederickmadore.com/installing.html).

The `.msixbundle` and `.msix` files listed under *Assets* are for the Microsoft Store, which signs
them. They are not for installing: Windows refuses them.

## Overlay and macOS

- **Notarised and stapled macOS disk image.** The outer `.dmg` itself is now submitted to Apple's
  notary service, stapled and verified with Gatekeeper alongside `Live Translation.app` inside it
  ([#440](https://github.com/fmadore/Live-translation/issues/440)).
- **Default overlay placement clears the Dock and taskbar.** On first launch (or without a saved
  position), the caption strip now anchors to the primary display's usable work area rather than
  full display bounds, keeping the bottom caption line above the macOS Dock and Windows taskbar
  ([#441](https://github.com/fmadore/Live-translation/issues/441)). **Snap to bottom** keeps using
  the full display for full-screen slides on a projector.
- **Move overlay focuses the overlay immediately.** Clicking **Move overlay** now transfers
  keyboard focus to the overlay panel so Arrow keys, Enter, Escape and `+`/`-` work right away;
  locking or cancelling from the overlay returns focus to the main window
  ([#441](https://github.com/fmadore/Live-translation/issues/441)).
- **Cleaner macOS/Linux wording and logs.** The *Use the graphics processor* note no longer
  mentions the Windows ARM64-only Hexagon NPU on macOS or Linux, and running Cohere Transcribe with
  automatic language detection no longer logs `whisper_lang_str: unknown language id -1` on every
  window ([#441](https://github.com/fmadore/Live-translation/issues/441)).

## Linux and security updates

- **AppImage external tools and CLI shortcuts.** The Linux AppImage now strips its mount
  environment before spawning `xdg-open` and `systemd-inhibit` so host browsers and system tools do
  not load the AppImage's bundled libraries, and skips display re-execution when launched only for
  `--toggle-pause` or `--toggle-overlay`.
- **Dependency security updates.** Updated `zbus` to 5.19.2 and `zvariant` to 5.15.2 on Linux
  ([RUSTSEC-2026-0740](https://rustsec.org/advisories/RUSTSEC-2026-0740.html),
  [RUSTSEC-2026-0741](https://rustsec.org/advisories/RUSTSEC-2026-0741.html)) and `minimatch` to
  11.0.31 in development tools
  ([#439](https://github.com/fmadore/Live-translation/pull/439)).
- What the app sends and keeps has not changed: the
  [29 December 2026 privacy policy](https://live-translation.frederickmadore.com/privacy.html)
  stands.
