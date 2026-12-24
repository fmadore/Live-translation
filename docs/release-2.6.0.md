# Live Translation & Subtitles 2.6.0

A clearer window, steadier sessions and dictation, and Mistral subtitles on **Voxtral Realtime
3.1**. Most of it comes from a
[review of the whole app](https://github.com/fmadore/Live-translation/blob/main/docs/app-review-2026-12-21.md)
on 21 December 2026. Saved setups, profiles and transcripts carry over unchanged.

## Download

| Your computer | Recommended | Or a file from this page |
| --- | --- | --- |
| **Windows 11**, Intel or AMD | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | [Installer](https://github.com/fmadore/Live-translation/releases/download/v2.6.0/Live.Translation_2.6.0_x64-setup.exe), or the [MSI](https://github.com/fmadore/Live-translation/releases/download/v2.6.0/Live.Translation_2.6.0_x64_en-US.msi) for a PC you manage |
| **Windows 11**, ARM (Snapdragon) | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | None: both installers are made for Intel and AMD |
| **macOS 15 or later**, Apple silicon | [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754), or `brew install --cask fmadore/tap/live-translation` | [Disk image](https://github.com/fmadore/Live-translation/releases/download/v2.6.0/Live.Translation_2.6.0_aarch64.dmg), signed and notarised |
| **Linux**, x64 | | [.deb](https://github.com/fmadore/Live-translation/releases/download/v2.6.0/Live.Translation_2.6.0_amd64.deb) for Debian and Ubuntu, [.rpm](https://github.com/fmadore/Live-translation/releases/download/v2.6.0/Live.Translation_2.6.0_x86_64.rpm) for Fedora, or for any other distribution, openSUSE included, the [AppImage](https://github.com/fmadore/Live-translation/releases/download/v2.6.0/Live.Translation_2.6.0_amd64.AppImage) |

The two stores offer a new version once they have approved it, some days after this page. The Windows
installers and the Linux packages are not signed, so Windows shows a warning first:
[installing, step by step](https://live-translation.frederickmadore.com/installing.html).

The `.msixbundle` and `.msix` files listed under *Assets* are for the Microsoft Store, which signs
them. They are not for installing: Windows refuses them.

## A clearer window

- **Start says what it waits for.** While Start is greyed out, a short reason sits beside it, such
  as *Download a model to start*. Only the checks marked *Required* are amber; the others are
  optional ([#410](https://github.com/fmadore/Live-translation/pull/410)).
- **A shorter setup.** Engines take one line each, with their price, until you choose one.
- **A quieter live view.** Saving, the file format and clearing the transcript are under one
  **Export** menu during a session, and each audio source has one row with its state and its level.
- **Captions first in a narrow window.** When the window is stacked, or its text enlarged, a
  running session shows the captions above the setup
  ([#409](https://github.com/fmadore/Live-translation/pull/409)).
- **Two people, two caption languages.** The overlay names each speaker once and keeps their two
  languages together ([#411](https://github.com/fmadore/Live-translation/pull/411)).
- **Bright and dark samples side by side.** Settings › Captions shows both without scrolling, and
  the transcript history has more room for the text.
- **Faster in long sessions.** The transcript redraws only the lines that changed, and history
  reads a saved session once.

## Dictation

- **Stop and retry** after a lost microphone carries on the dictation, where it used to start a
  session whose captions went nowhere.
- The last words spoken before **Stop & copy** reach the clipboard.
- Quitting asks first when dictated text would be lost.

## Sessions and engines

- **Mistral subtitles use Voxtral Realtime 3.1**, released on 21 December 2026, at the same $0.48
  an hour ([#409](https://github.com/fmadore/Live-translation/pull/409)).
- **A lost connection is announced at once, with its reason**, instead of showing *Running* for up
  to 16 seconds.
- **OpenAI subtitles** close each sentence while the speaker goes on, so sentences no longer merge.
- **Gemini translation** keeps what follows the first finished sentence when you stop, and stops
  sooner when nothing is left.
- **Qwen** retries when Alibaba Cloud limits the rate, instead of ending the source. **DeepL** sends
  the audio still waiting when you pause or stop.
- **System audio on macOS and Linux** is reopened after a short interruption, as on Windows. On
  macOS it also follows an output that changes its sample rate, as AirPods do when a call opens
  their microphone.
- **Whisper** says why the graphics processor failed.

## macOS and Linux

- **macOS:** Quit in the Dock, a log-out and a restart ask about unsaved lines, as Quit in the menu
  did. The application menu follows the interface language.
- **Mac App Store tips:** a tip that finishes at launch is thanked for, and screen readers hear it.
- **Linux:** the list of devices keeps up when the sound server restarts, and dictated text stays
  on the clipboard after the app quits (X11).
- **All systems:** a locked keychain or credential store says so, instead of asking for the key
  again.

## Under the surface

- New Store screenshots in English, French and German for both Stores, taken by a script
  ([#412](https://github.com/fmadore/Live-translation/pull/412)).
- One recovery supervisor for every audio capture, one frame builder for the cloud engines, and one
  serve loop for the two local helpers. Pull requests that change nothing Rust reads skip the Rust
  builds.
- No new permission, network recipient, price, MSIX capability or App Sandbox entitlement. The
  [privacy policy](https://live-translation.frederickmadore.com/privacy.html), effective 22 December
  2026, describes two existing behaviours it had left out: Gemini subtitles receive your chosen
  spoken language, and Dictate writes to the clipboard.
- Not tried before release: a live session with Voxtral 3.1 (tested against recorded messages); on a
  Mac, the Dock and log-out question, the translated menu, the new screens and an output that
  changes during a session; on Windows, a Bluetooth headset connected during a session; and the
  two-speaker overlay on a projector.
