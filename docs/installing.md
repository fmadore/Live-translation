# Installing and updating

Which copy to get for your computer, what the system asks the first time, how each copy is updated,
and what stays behind when you remove it. Every copy is free and has every feature.

| Your computer | Get the app from | Or |
| --- | --- | --- |
| **Windows 11**, Intel or AMD | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | The [installer](#the-installer-from-github) on GitHub |
| **Windows 11**, ARM (Snapdragon) | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | Nothing else: the installers on GitHub are for Intel and AMD |
| **macOS 15 or later**, Apple silicon | [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754) | [Homebrew or the disk image](#homebrew-and-the-disk-image) |
| **Linux**, x64 | A [`.deb`, `.rpm` or AppImage](#linux) on GitHub | |

To see which one you have: on Windows, **Settings → System → About**, under *System type*; on a Mac,
Apple menu → **About This Mac**, where the chip's name starts with *Apple*. Older Macs with an Intel
processor cannot run the app.

The store copies update themselves, so take one of those when you can. A new version reaches them
some days after GitHub, once Microsoft and Apple have approved it.

Speech models are not part of the app. It downloads the one you choose, 31 MB to 1.3 GB, when you ask
for it, and needs no connection after that. A cloud engine needs a connection and a key of your own.

## Windows

### Microsoft Store

Open the [Store page](https://apps.microsoft.com/detail/9PFB8LR3RR9X) and install the app from there,
or run `winget install 9PFB8LR3RR9X` in a terminal. It is signed, comes for Intel, AMD and ARM, and
needs no administrator.

### The installer from GitHub

On the [latest release](https://github.com/fmadore/Live-translation/releases/latest), under *Assets*:

- `Live.Translation_<version>_x64-setup.exe` is the one to take. It installs the app for you alone, and
  needs no administrator.
- `Live.Translation_<version>_x64_en-US.msi` installs it for everybody who uses the PC, and needs an
  administrator. It is meant for PCs that an organisation manages.
- The `.msixbundle` and `.msix` files are for the Microsoft Store, which signs them. Windows refuses
  to install them from here.

**Windows shows a warning first**, because the installers are not signed: *Windows protected your
PC*. Click **More info**, then **Run anyway**. The browser may hold the file back too, and ask whether
to keep it. Do this only for a file from the project's own release page. The page shows the SHA-256 of
each file; in PowerShell, `Get-FileHash` and the file's name print the one of your copy, and the two
must be the same.

The app draws its windows with the Microsoft Edge WebView2 Runtime, which comes with Windows 11. If
it was removed from yours, the app says so as it starts and gives the address to
[install it from](https://developer.microsoft.com/microsoft-edge/webview2/).

## macOS

### Mac App Store

Install it from [its page](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754).
If you had the disk image before, the App Store copy takes over its models, its history and its
recovery copy the first time it starts. Your settings and profiles are not taken over, so set them
again; [export](names-and-terms.md) a long list of names and terms before you change copies.

### Homebrew and the disk image

Run `brew install --cask fmadore/tap/live-translation`, or download
`Live.Translation_<version>_aarch64.dmg` from the
[latest release](https://github.com/fmadore/Live-translation/releases/latest), open it and drag
**Live Translation** to *Applications*. Both are the same app, signed and notarised by Apple.

### What macOS asks

macOS asks the first time a session needs something:

- **Microphone**, the first time you caption the room.
- **System audio**, the first time you caption the sound of the computer or of one application. The
  app never records your screen, although macOS keeps the permission under *Screen & System Audio
  Recording*.

After **Don't Allow**, macOS gives the app silence instead of an error. While something is playing,
the app notices and names the setting to change:

1. Open **System Settings → Privacy & Security**.
2. Choose **Microphone**, or **Screen & System Audio Recording**, and turn on **Live Translation**.
3. Start the session again.

## Linux

Each [release](https://github.com/fmadore/Live-translation/releases/latest) has three packages for
x64 computers:

- **Debian, Ubuntu and their relatives:** `sudo apt install ./Live.Translation_<version>_amd64.deb`
- **Fedora:** `sudo dnf install ./Live.Translation_<version>_x86_64.rpm`
- **openSUSE:** `sudo zypper install --allow-unsigned-rpm ./Live.Translation_<version>_x86_64.rpm`, from
  2.7.0. Up to 2.6.0, take the AppImage.
- **Any other distribution with glibc 2.35 or later** (Ubuntu 22.04 or later, for instance): the
  AppImage. Make it executable with `chmod +x`, then run it.

Sound comes from PulseAudio or PipeWire, which every current desktop has, and the system asks for no
permission. API keys are kept in the desktop's keyring, so one has to be installed and unlocked: GNOME
Keyring or KWallet. On Wayland the app runs under XWayland, which the desktops bring with them, so that
the captions stay in front of slides in full screen: by itself from the version after 2.7.0, and up to
2.7.0 [when you ask for it](troubleshooting.md#the-overlay-stays-behind-other-windows).
[Capturing one application](application-capture.md) works from the version after 2.7.0.

## The first start

1. The window opens on **Subtitles** with Whisper, which runs on your computer. Click **Download Base
   (57 MB)** to use it. For a cloud engine, choose it under **Engine** and paste your key. To look
   around first, choose **Built-in demo**, which needs neither.
2. Choose where the sound comes from, and click **Test audio**.
3. Click **Move overlay** to put the captions where people will look, then **Done**.
4. Start. The words beside a greyed-out Start say
   [what it is waiting for](troubleshooting.md#start-is-greyed-out).

The first time you use a cloud engine, the app asks whether it may send your audio there. The
[meeting controls](usability.md) have the rest.

From its second start, a copy from GitHub asks once whether to look for new versions, by asking GitHub
once a day. **Settings → App → Updates** changes the answer. Store copies never ask.

## Updating

Setups, profiles, keys, models and history are kept in every case.

| Your copy | How it is updated |
| --- | --- |
| Microsoft Store, Mac App Store | By itself |
| Homebrew | `brew upgrade --cask live-translation` |
| Windows installer (`.exe`) | Download the new one and run it. When it says that an older version is installed, keep the choice it proposes. |
| Windows installer (`.msi`) | Run the new one: it replaces the old one |
| Disk image | Drag the new app to *Applications* and replace the old one |
| `.deb`, `.rpm` | Install the new file with the same command |
| AppImage | Put the new file in the place of the old one |

The app never downloads a new version of itself: it only says that there is one.

## Uninstalling

Two things to do first, inside the app:

- **Remove your keys.** They are in the system's own store, and no uninstaller deletes them. Choose each
  cloud engine you used and click **Remove** beside its key.
- **Save the transcripts you want to keep**, from **Settings → Transcript history** if you had it on.
  Files you have saved yourself stay where they are.

| Your copy | How to remove it | What stays |
| --- | --- | --- |
| Microsoft Store | **Settings → Apps → Installed apps** | Nothing: Windows deletes the app's folder too |
| Windows installer (`.exe`) | The same | Settings, models and history, unless you tick **Delete the application data** |
| Windows installer (`.msi`) | The same | Settings, models and history |
| Mac App Store, disk image | Move the app to the Bin | Settings, models and history |
| Homebrew | `brew uninstall --cask --zap live-translation` | Nothing. Without `--zap`, settings, models and history |
| `.deb` | `sudo apt remove live-translation` | Settings, models and history |
| `.rpm` | `sudo dnf remove live-translation`, or `sudo zypper remove live-translation` | Settings, models and history |
| AppImage | Delete the file | Settings, models and history |

What stays is in these folders, which you can delete:

- **Windows:** `%LOCALAPPDATA%\io.github.fmadore.live-translation`
- **Mac App Store:** `~/Library/Containers/io.github.fmadore.live-translation`
- **Disk image and Homebrew:** `~/Library/Application Support/io.github.fmadore.live-translation` for the
  models and the history, `~/Library/WebKit/io.github.fmadore.live-translation` for the settings
- **Linux:** `~/.local/share/io.github.fmadore.live-translation`

If the app is gone and a key is still there, look for `io.github.fmadore.live-translation` in
Credential Manager (under *Windows Credentials*), in Keychain Access, or in your desktop's password
manager. The [privacy policy](privacy.md) says what each file holds.
