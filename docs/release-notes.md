# Release notes

Paste-ready text for the **GitHub release** body, which is a different audience from the Store
listing and wants a different register.

Store copy is written for someone deciding whether to install; a release body is read by
someone who already has the app, or who is looking at the source. It can name versions, link
issues and say what changed under the surface. It should still not be a commit log — the
commit log is one click away and nobody wants it twice.

Each body is written before tagging, in its own `release-X.Y.Z.md` file, and committed with the
version bump. The [`Release installers`](https://github.com/fmadore/Live-translation/blob/main/.github/workflows/release.yml) workflow publishes
the release with that file, from the tagged commit, as its body once every asset is attached,
and refuses a plain tag without it. To correct a published body, edit the file and run
`gh release edit vX.Y.Z --notes-file docs/release-X.Y.Z.md`. Store status for each version is in
the [Store release history](store-updates.md#release-history).

## The download section

Right after the first sentences, before what changed: many readers come for a file, and GitHub lists
the nine of a release without saying which is for whom. Copy this with the version in place of
`X.Y.Z`. `npm test` fails when a link does not lead to one of the files the release workflow makes,
or leads to one made for the Microsoft Store (`src/lib/releaseNotes.test.ts`).

```markdown
## Download

| Your computer | Recommended | Or a file from this page |
| --- | --- | --- |
| **Windows 11**, Intel or AMD | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | [Installer](https://github.com/fmadore/Live-translation/releases/download/vX.Y.Z/Live.Translation_X.Y.Z_x64-setup.exe), or the [MSI](https://github.com/fmadore/Live-translation/releases/download/vX.Y.Z/Live.Translation_X.Y.Z_x64_en-US.msi) for a PC you manage |
| **Windows 11**, ARM (Snapdragon) | [Microsoft Store](https://apps.microsoft.com/detail/9PFB8LR3RR9X) | None: both installers are made for Intel and AMD |
| **macOS 15 or later**, Apple silicon | [Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754), or `brew install --cask fmadore/tap/live-translation` | [Disk image](https://github.com/fmadore/Live-translation/releases/download/vX.Y.Z/Live.Translation_X.Y.Z_aarch64.dmg), signed and notarised |
| **Linux**, x64 | | [.deb](https://github.com/fmadore/Live-translation/releases/download/vX.Y.Z/Live.Translation_X.Y.Z_amd64.deb) for Debian and Ubuntu, [.rpm](https://github.com/fmadore/Live-translation/releases/download/vX.Y.Z/Live.Translation_X.Y.Z_x86_64.rpm) for Fedora and openSUSE, or the [AppImage](https://github.com/fmadore/Live-translation/releases/download/vX.Y.Z/Live.Translation_X.Y.Z_amd64.AppImage) |

The two stores offer a new version once they have approved it, some days after this page. The Windows
installers and the Linux packages are not signed, so Windows shows a warning first:
[installing, step by step](https://live-translation.frederickmadore.com/installing.html).

The `.msixbundle` and `.msix` files listed under *Assets* are for the Microsoft Store, which signs
them. They are not for installing: Windows refuses them.
```

## Published releases

Bodies before 1.5.0 were kept in this file and are published on their release pages; the
drafts are in its [commit history](https://github.com/fmadore/Live-translation/commits/main/docs/release-notes.md).
Releases without prepared text keep an empty body.

| Release | Date | Body | Summary |
| --- | --- | --- | --- |
| [v2.6.0](https://github.com/fmadore/Live-translation/releases/tag/v2.6.0) | 22 December 2026 | [release-2.6.0.md](release-2.6.0.md) | A clearer window (what Start waits for, one-line engines, one Export menu, one row per source), dictation and reconnection that keep their words, Mistral subtitles on Voxtral Realtime 3.1, the overlay's two languages grouped by speaker, quit questions from the macOS Dock and log-out, and the other fixes of the 21 December review. |
| [v2.5.0](https://github.com/fmadore/Live-translation/releases/tag/v2.5.0) | 21 December 2026 | [release-2.5.0.md](release-2.5.0.md) | Optional StoreKit 2 tip jar for the Mac App Store (#203), consistent compact transcript export-format dropdown, five-second macOS System Audio Recording stall hint, and refreshed 10-image Mac App Store screenshots and EN/FR/DE listings. |
| [v2.4.0](https://github.com/fmadore/Live-translation/releases/tag/v2.4.0) | 21 December 2026 | [release-2.4.0.md](release-2.4.0.md) | Quick dictation to clipboard (`Ctrl+Shift+D` / `⇧⌘D`) with any local or cloud engine, automatic Homebrew cask updates on release, and live Mac App Store listing and badge. |
| [v2.3.2](https://github.com/fmadore/Live-translation/releases/tag/v2.3.2) | 18 December 2026 | [release-2.3.2.md](release-2.3.2.md) | Device-loss recovery banners and unified missing-output errors, reconnecting status cleared on recovery, Zoom echo suppression, billed-audio metering for OpenAI subtitles, frozen history durations, quiet `whisper.cpp` logging, shared `helper-common` crate and Node 26 support. |
| [v2.3.1](https://github.com/fmadore/Live-translation/releases/tag/v2.3.1) | 15 December 2026 | [release-2.3.1.md](release-2.3.1.md) | Audit fixes: Linux helpers no longer killed mid-session, last words and caption times kept around pauses, one local model per source, device recovery that stops looping, overlay styles changed together, running cost kept for unreported time, and right-to-left layout for Pashto and Yiddish. |
| [v2.3.0](https://github.com/fmadore/Live-translation/releases/tag/v2.3.0) | 14 December 2026 | [release-2.3.0.md](release-2.3.0.md) | Resumable model downloads with free-space check, multi-stretch Silero VAD, session keep-awake, 180 s idle local model cache and clean helper shutdown; mid-session Bluetooth and default-device recovery fixing `RPC_E_CHANGED_MODE`; Mistral spoken-language hint, real Gemini/Mistral usage metering, Gemini detected-language chip with RTL support, and `Retry-After` rate-limit backoff. |
| [v2.2.0](https://github.com/fmadore/Live-translation/releases/tag/v2.2.0) | 11 December 2026 | [release-2.2.0.md](release-2.2.0.md) | Intuitive operator UI overhaul with one-click saved overlay positions and profile updates; Names and terms and clean sentence-end turn finalisation on Gemini 4 Live Translate; local Silero Hybrid VAD pause detection on Gemini Transcribe Live 1; 10-screenshot Store and guide refresh. |
| [v2.1.1](https://github.com/fmadore/Live-translation/releases/tag/v2.1.1) | 11 December 2026 | [release-2.1.1.md](release-2.1.1.md) | Cloud-session hardening for quiet system audio and long sessions across Gemini, OpenAI, Qwen, Mistral and DeepL; streaming helper-model hashing, Cohere helper reset, echo-filter punctuation, Names and terms import fixes and OpenAI spoken-language preservation. |
| [v2.1.0](https://github.com/fmadore/Live-translation/releases/tag/v2.1.0) | 11 December 2026 | [release-2.1.0.md](release-2.1.0.md) | Names and terms up to 1,000 entries, pasted, imported from a `.txt` or `.csv` file and exported; Gemini subtitles on Gemini Transcribe Live 1, cheaper; Rehearse in the spoken language for subtitles. |
| [v2.0.0](https://github.com/fmadore/Live-translation/releases/tag/v2.0.0) | 9 December 2026 | [release-2.0.0.md](release-2.0.0.md) | Cohere Transcribe 2 on your computer: Cohere Nano and 2B beside Whisper's models, more accurate and faster offline captions in 14 languages; the local engine renamed *On this computer*; the Cohere helper in every package. |
| [v1.18.2](https://github.com/fmadore/Live-translation/releases/tag/v1.18.2) | 8 December 2026 | [release-1.18.2.md](release-1.18.2.md) | A first Linux beta (`.deb`, `.rpm`, AppImage) with the opt-in new-version notice; the Linux overlay without a graphics processor; the operator window fitted to small screens on every system. |
| [v1.18.1](https://github.com/fmadore/Live-translation/releases/tag/v1.18.1) | 7 December 2026 | [release-1.18.1.md](release-1.18.1.md) | The fixes from a day on a real Mac: the overlay over full-screen apps again, no audio tick from a rehearsal, the overlay starting along the bottom, Room and Remote in saved transcripts, Settings… (⌘,) on a Mac. |
| [v1.18.0](https://github.com/fmadore/Live-translation/releases/tag/v1.18.0) | 4 December 2026 | [release-1.18.0.md](release-1.18.0.md) | Qwen LiveTranslate (Alibaba Cloud Model Studio, Singapore) as a fifth translation engine: 60 caption languages with the user's own key, about $0.30–0.51 an hour, names and terms supported. |
| [v1.17.1](https://github.com/fmadore/Live-translation/releases/tag/v1.17.1) | 2 December 2026 | [release-1.17.1.md](release-1.17.1.md) | Gemini translation on Gemini 4 Live Translate (`gemini-4-live-translate`); a confirmation before Remove deletes a saved API key; the privacy policy and Zoom guide links open the new documentation site. |
| [v1.17.0](https://github.com/fmadore/Live-translation/releases/tag/v1.17.0) | 30 November 2026 | [release-1.17.0.md](release-1.17.0.md) | A text size of its own for the operator window (Windows and Mac); a Loudspeakers? reminder in the pre-flight checklist under Both sources. |
| [v1.16.1](https://github.com/fmadore/Live-translation/releases/tag/v1.16.1) | 24 November 2026 | [release-1.16.1.md](release-1.16.1.md) | Gemini subtitles on VERBATIM, a second or two after a pause, as 1.16.0 announced; words a final drops kept
| [v1.16.0](https://github.com/fmadore/Live-translation/releases/tag/v1.16.0) | 23 November 2026 | [release-1.16.0.md](release-1.16.0.md) | OpenAI subtitles through gpt-live-transcribe; continue a cloud source with offline Whisper in the same session when its engine stops; Gemini subtitles that no longer repeat earlier speech; the first words after Start kept; the fixes of the 20 November audit. |
| [v1.15.0](https://github.com/fmadore/Live-translation/releases/tag/v1.15.0) | 17 November 2026 | [release-1.15.0.md](release-1.15.0.md) | For operators: a spending guard for cloud engines, markers and Find in the transcript, a notice on the overlay for breaks, opt-in system-wide Pause and overlay keys; a new-version notice for copies installed from GitHub; the fixes of the 16 November review. |
| [v1.14.0](https://github.com/fmadore/Live-translation/releases/tag/v1.14.0) | 13 November 2026 | [release-1.14.0.md](release-1.14.0.md) | DeepL as an experimental fourth cloud translation engine (paid DeepL API plan only, 42 caption languages); Mistral subtitles reconnect after a transcription timeout; every overlay row shows a line when both sources share a shallow strip. |
| [v1.13.1](https://github.com/fmadore/Live-translation/releases/tag/v1.13.1) | 11 November 2026 | [release-1.13.1.md](release-1.13.1.md) | The fixes from the Mac app's first run on a real Mac: the overlay over full-screen apps, Stop while System Audio Recording is unanswered, a refused permission flagged, plainer capture messages on both systems. |
| [v1.13.0](https://github.com/fmadore/Live-translation/releases/tag/v1.13.0) | 10 November 2026 | [release-1.13.0.md](release-1.13.0.md) | The Mac app for Apple silicon; Whisper on the graphics processor, speech detection, loop and credit filters and Large v3 Turbo; names and terms for Gemini Transcribe and Whisper; a question before audio first goes to a cloud provider; the Both-sources echo switch; the fixes of the 10 November review. |
| [v1.12.0](https://github.com/fmadore/Live-translation/releases/tag/v1.12.0) | 27 October 2026 | [release-1.12.0.md](release-1.12.0.md) | Captions in Zoom: one caption language in a Zoom meeting's own caption bar, through the host's caption API token; no flashes or layout shifts in setup and the transcript; Start says why it waits for an application. |
| [v1.11.0](https://github.com/fmadore/Live-translation/releases/tag/v1.11.0) | 26 October 2026 | [release-1.11.0.md](release-1.11.0.md) | An optional Buy Me a Coffee link in Settings › App and on the start screen, which unlocks nothing; no empty band at the bottom of the operator window. |
| [v1.10.0](https://github.com/fmadore/Live-translation/releases/tag/v1.10.0) | 26 October 2026 | [release-1.10.0.md](release-1.10.0.md) | Cloud sessions that keep their words through a Gemini handover and retry a failed setup, system audio that keeps up under load, no process handles outside One application capture, and an overlay with fewer permissions. |
| [v1.9.0](https://github.com/fmadore/Live-translation/releases/tag/v1.9.0) | 22 October 2026 | [release-1.9.0.md](release-1.9.0.md) | A light theme that follows Windows' app mode by default, and the fixes of the 22 October review: an overlay that survives Alt+F4, keys that fail once, causes that reach the operator. |
| [v1.8.0](https://github.com/fmadore/Live-translation/releases/tag/v1.8.0) | 21 October 2026 | [release-1.8.0.md](release-1.8.0.md) | Read and copy the transcript during a session; Mistral subtitles on Voxtral Realtime 3, with lines that end at the speaker's turn and a names-and-terms list. |
| [v1.7.1](https://github.com/fmadore/Live-translation/releases/tag/v1.7.1) | 20 October 2026 | [release-1.7.1.md](release-1.7.1.md) | 1.7.0 with the taskbar and Start icon shown without an accent-coloured plate. |
| [v1.7.0](https://github.com/fmadore/Live-translation/releases/tag/v1.7.0) | 20 October 2026 | [release-1.7.0.md](release-1.7.0.md) | Offline Whisper translation into English, an overlay that reopens where it was placed and survives a display being unplugged, and cloud sessions that reconnect instead of ending. |
| [v1.6.1](https://github.com/fmadore/Live-translation/releases/tag/v1.6.1) | 6 October 2026 | [release-1.6.1.md](release-1.6.1.md) | The wave-to-words icon and the October design review; no new features. |
| [v1.6.0](https://github.com/fmadore/Live-translation/releases/tag/v1.6.0) | 4 October 2026 | [release-1.6.0.md](release-1.6.0.md) | Local Whisper, two caption languages, bilingual output, Pause and editable filler words. |
| [v1.5.1](https://github.com/fmadore/Live-translation/releases/tag/v1.5.1) | 23 September 2026 | [release-1.5.1.md](release-1.5.1.md) | Audio, safety and history fixes from the September app review. |
| [v1.5.0](https://github.com/fmadore/Live-translation/releases/tag/v1.5.0) | 22 September 2026 | [release-1.5.0.md](release-1.5.0.md) | Searchable caption languages and persistent favourites. |
| [v1.4.2](https://github.com/fmadore/Live-translation/releases/tag/v1.4.2) | 21 September 2026 | Release page | Start and Stop in a persistent bar below the header. |
| [v1.4.1](https://github.com/fmadore/Live-translation/releases/tag/v1.4.1) | 20 September 2026 | Release page | A clearer operator interface: tabbed Settings, profiles above setup, a session browser. |
| [v1.4.0](https://github.com/fmadore/Live-translation/releases/tag/v1.4.0) | 19 September 2026 | Release page | Meeting profiles, reading controls, history search and operator shortcuts. |
| [v1.3.0](https://github.com/fmadore/Live-translation/releases/tag/v1.3.0) | 19 September 2026 | Release page | Transcript history, Stable reading, filler-word cleanup and the German interface. |
| [v1.2.4](https://github.com/fmadore/Live-translation/releases/tag/v1.2.4) | 14 September 2026 | Release page | Captions that adapt to the overlay window (#77). |
| [v1.2.3](https://github.com/fmadore/Live-translation/releases/tag/v1.2.3) | 8 September 2026 | Release page | Native Save As with SRT/VTT export (#26) and single-application capture (#27). |
| [v1.2.2](https://github.com/fmadore/Live-translation/releases/tag/v1.2.2) | 8 September 2026 | Release page | Bilingual interface, caption appearance controls, and audio capture and recovery fixes. |

1.2.0 and 1.2.1 were prepared here but never tagged; v1.2.2 is the first release that carries
their changes.
