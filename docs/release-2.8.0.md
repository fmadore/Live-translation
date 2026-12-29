# Live Translation & Subtitles 2.8.0

Mostly for Linux: on a Wayland desktop the captions now stay in front and let clicks through, the two
global keys work, and one application can be captioned by itself. On every system, Whisper invents fewer
words when you have chosen the spoken language. Saved setups, profiles and transcripts carry over
unchanged.

## Download

| Your computer | Recommended | Or a file from this page |
| --- | --- | --- |
| **Windows 11**, Intel or AMD | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | [Installer](https://github.com/fmadore/Live-translation/releases/download/v2.8.0/Live.Translation_2.8.0_x64-setup.exe), or the [MSI](https://github.com/fmadore/Live-translation/releases/download/v2.8.0/Live.Translation_2.8.0_x64_en-US.msi) for a PC you manage |
| **Windows 11**, ARM (Snapdragon) | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | None: both installers are made for Intel and AMD |
| **macOS 15 or later**, Apple silicon | [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754), or `brew install --cask fmadore/tap/live-translation` | [Disk image](https://github.com/fmadore/Live-translation/releases/download/v2.8.0/Live.Translation_2.8.0_aarch64.dmg), signed and notarised |
| **Linux**, x64 | | [.deb](https://github.com/fmadore/Live-translation/releases/download/v2.8.0/Live.Translation_2.8.0_amd64.deb) for Debian and Ubuntu, [.rpm](https://github.com/fmadore/Live-translation/releases/download/v2.8.0/Live.Translation_2.8.0_x86_64.rpm) for Fedora and openSUSE, or the [AppImage](https://github.com/fmadore/Live-translation/releases/download/v2.8.0/Live.Translation_2.8.0_amd64.AppImage) |

The two stores offer a new version once they have approved it, some days after this page. The Windows
installers and the Linux packages are not signed, so Windows shows a warning first:
[installing, step by step](https://live-translation.frederickmadore.com/installing.html).

The `.msixbundle` and `.msix` files listed under *Assets* are for the Microsoft Store, which signs
them. They are not for installing: Windows refuses them.

## Linux

- **Captions on a Wayland desktop** stay in front of slides in full screen, and clicks go through them
  to what is underneath. For this the app now runs under XWayland there by itself. One case is left: on
  KDE Plasma 5 the captions can still catch clicks, unless you sign in to *Plasma (X11)*
  ([guide](https://live-translation.frederickmadore.com/troubleshooting.html#clicks-do-not-go-through-it),
  [#314](https://github.com/fmadore/Live-translation/issues/314)).
- **The keys for Pause and Show/hide overlay work under Wayland too** while another app is in front, on KDE
  Plasma 6 and on GNOME 48 or later, once you have said yes to the desktop's question. On other
  desktops, and often with the AppImage, Settings shows two commands to give keys to:
  `live-translation --toggle-pause` and `live-translation --toggle-overlay`. They also suit a foot pedal,
  on any desktop
  ([guide](https://live-translation.frederickmadore.com/usability.html#the-two-keys-on-linux-with-wayland)).
- **Caption one application** in place of everything the computer plays, as on Windows and macOS
  ([guide](https://live-translation.frederickmadore.com/application-capture.html),
  [#392](https://github.com/fmadore/Live-translation/issues/392)).
- **The packages ask for every library the app needs.** The `.deb` of 2.7.0 installs on Ubuntu 26.10,
  where the app then cannot start without OpenSSL 3.
- On KDE Plasma with X11 and an enlarged display, the window is as large as what it holds.

## Offline captions

- **With a chosen spoken language, Whisper Tiny, Base and Small write fewer words that nobody said.**
  Over noise and voices in the background they could add "Thank you." or "you", because their check for
  silence worked only while the app detected the language. In tests, noise no longer becomes text,
  several people talking at once still do about half of the time, and no word that was really said is
  lost ([#415](https://github.com/fmadore/Live-translation/issues/415)). Large v3 Turbo has no such check.
- Such a stretch takes less work too: Whisper used to read it up to six times.

## Also

- The level meters empty when a sound test ends.
- The Linux app is built with `zbus` 5.19.1, which fixes
  [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html).
- The [privacy policy](https://live-translation.frederickmadore.com/privacy.html), effective 29 December
  2026, covers the two additions on Linux. What the app sends and keeps has not changed, and there is no
  new permission or price.
