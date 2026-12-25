# Security policy

## Supported versions

Only the latest tagged release receives fixes. Installers are published per tag on the
[releases page](https://github.com/fmadore/Live-translation/releases).

## Reporting a vulnerability

Report privately through
[GitHub's private vulnerability reporting](https://github.com/fmadore/Live-translation/security/advisories/new)
rather than opening a public issue. Expect an acknowledgement within a week.

## How this app handles credentials

- Provider API keys (Gemini, OpenAI, DeepL, Mistral, Qwen) are stored in the OS credential store —
  Windows Credential Manager, the macOS Keychain or, on Linux, the desktop's keyring (Secret
  Service) — and are read only by the Rust core. They are never written to
  frontend storage, application settings, transcript files or logs.
- The webview runs under a restrictive CSP. Its `connect-src` allows the app's own files and Tauri's
  channel to the Rust core (`ipc:` on macOS and Linux, `http://ipc.localhost` on Windows, which the
  app answers itself), and no address on the internet; all provider WebSocket traffic originates
  from Rust, not the frontend.
- `.env` is git-ignored and intended for development only. `.env.example` contains variable
  names, never values. Only debug builds load `.env` or honour the `*_WS_HOST` host
  overrides, so a stray `.env` cannot redirect a provider key in a release build. Nor does a
  release build use a key set in the environment for another tool.

## What leaves the machine

Cloud modes stream captured audio directly to the selected provider under that provider's
terms. Local Whisper and Cohere Transcribe keep audio on the computer, with pending speech in a
delete-on-close temporary file. An audio or video file chosen for transcription is read on the
computer by the same two engines and sent to nobody. User-requested model downloads contact
Hugging Face; size and SHA-256 are verified
before installation and again before loading. Models remain cached until removed. The built-in
demo captures no audio and uses no network. A copy installed from GitHub (not a Store build)
can ask GitHub once a day for the latest release, only after the user turns that on; the
request carries the app's name and version and nothing else, and the release page it offers
is built by the core from the version number. The developer receives no audio, keys or transcripts.

Save as writes text, Markdown, Word, SRT or VTT to the folder the user selects in the native
Windows, macOS or Linux desktop-portal dialog. The optional local recovery copy is off by default and stores finalised
caption text on the same computer. Saved transcripts and recovery data are not uploaded.
Optional session history is also off by default. It stores unencrypted finalised text
locally until the user deletes it; disabling history stops new saves but retains existing
sessions. Meeting profiles store setup preferences and device identifiers, never API keys
or transcript contents. The installed Windows app keeps a small log of its own warnings and errors
on the computer: never captions, transcripts, audio, keys or Zoom caption links, and never sent.
Responsive-caption history is held only in memory; trimming the overlay does not delete
the operator transcript. See the [privacy policy](docs/privacy.md) and
[transcript export](docs/transcript-export.md) for details.

## Installer signing

**Install from the Microsoft Store if you can.** Store packages are signed by Microsoft, so
they carry no SmartScreen warning and update themselves:
[apps.microsoft.com/detail/9PFB8LR3RR9X](https://apps.microsoft.com/detail/9PFB8LR3RR9X).

The NSIS installers on GitHub Releases remain **unsigned**, so Windows SmartScreen may warn on
first launch ("Windows protected your PC" — choose **More info → Run anyway**). If you use
them, verify the download came from the official releases page linked above. See
[`docs/microsoft-store.md`](docs/microsoft-store.md).

The macOS disk image on GitHub Releases is signed with the developer's Apple Developer ID and
notarised by Apple, with the hardened runtime, so Gatekeeper only asks the usual question about
an app downloaded from the internet. The release workflow refuses to attach an ad-hoc-signed
image. The app is built in one job and signed in another, so that no package's build code runs
where the signing certificates are. Test builds from the *macOS test build* workflow are signed
ad hoc and are not for general use. The Mac App Store version is signed by Apple. See
[`docs/macos.md`](docs/macos.md).
