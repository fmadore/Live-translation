# Live Translation & Subtitles 2.0.0

Cohere Transcribe 2 joins Whisper on your computer: offline captions that are more accurate and
faster in 14 languages, with no account, key or cost.

## Cohere Transcribe, on your computer

The local engine, now called **On this computer**, offers two new models beside Whisper's four:
**Cohere Nano** (503 MiB) and **Cohere 2B** (1,340 MiB), Cohere's open speech recognition
models under the Apache 2.0 licence. They transcribe English, French, German, Italian, Spanish,
Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic, offline once
downloaded ([Cohere notes](https://live-translation.frederickmadore.com/local-whisper.html#cohere-transcribe),
[#326](https://github.com/fmadore/Live-translation/pull/326)).

- **More accurate, and faster.** In the trial behind this release (177 clips of read speech in
  seven languages, on a 4-core processor), Cohere Nano made about as few errors as Whisper Large
  v3 Turbo and a third of Small's, while decoding each window about 25 times faster than Turbo.
  In a simulated noisy room, Nano made about a quarter of Small's errors, and Cohere 2B half of
  Nano's ([the trial](https://github.com/fmadore/Live-translation/tree/main/experiments/cohere-transcribe)).
- **What it leaves to Whisper.** Cohere only transcribes, so translation into English stays with
  Whisper's Tiny, Base and Small. It takes no names-and-terms list, and the setup says so. It runs
  on the processor only. With a Cohere model chosen, the spoken-language list shows its 14
  languages.
- **When a cloud engine stops,** the offer to carry on offline now prefers an installed Cohere
  model where it knows the spoken language, and its button names the engine that takes over.

## Under the surface

- Cohere runs in transcribe.cpp 0.6.0 (MIT), in a helper program, `transcribe-helper`, installed
  beside the app on every system: its copy of ggml cannot share a program with whisper.cpp's.
  It uses the Whisper Vulkan helper's messages and the same speech detection, so silence never
  reaches it. The App Store build signs it into the sandbox it inherits from the app.
- The release workflow builds it beside the Vulkan helper and checks that the Windows packages,
  the Mac disk image and the Linux packages carry it. CI runs the Cohere Nano model on the bundled
  recordings, and on silence, on Windows x64 and ARM64, macOS and Linux.
- No command, event, error id, capability or CSP change; the model list gains two ids. The
  [privacy policy](https://live-translation.frederickmadore.com/privacy.html) has a new date,
  9 December 2026: it names the helper and the model downloads from Hugging Face, and nothing
  else changes in what the app sends.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_2.0.0.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v2.0.0/Live.Translation_2.0.0.msixbundle),
  with native x64 and ARM64 packages at version **2.0.0.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_2.0.0_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.
- **Linux (beta), x64:** `Live.Translation_2.0.0_amd64.deb`,
  `Live.Translation_2.0.0_x86_64.rpm` or `Live.Translation_2.0.0_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-200-handoff)
records the package checks and the remaining Store steps.
