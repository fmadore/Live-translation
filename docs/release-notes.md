# Releases

Every version, what it brought and where it is. This table is the only place that says which version
each store has: other pages link here instead of saying it again.
[Releasing a version](store-updates.md#what-to-write-and-where) says when to write in it.

## Published releases

The version leads to its notes, and the date to its page on GitHub, with the files. For the two
stores, the date is the first on which the version was seen live there. A dash means that it never
was: its changes came with the next one that was.

| Version | GitHub | Microsoft Store | Mac App Store | What it brought |
| --- | --- | --- | --- | --- |
| [2.7.0](release-2.7.0.md) | Not yet | Not yet | Not yet | Recordings turned into transcripts on the computer, Word export, captions on a second display, times in the transcript, DeepL glossaries and six more languages, and the fixes of the 23 December review: rows, keyboard and contrast on the overlay, system audio on Linux, the cost of Gemini. |
| [2.6.0](release-2.6.0.md) | [22 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.6.0) | Not yet | Not yet | A clearer window (what Start waits for, one-line engines, one Export menu, one row per source), dictation and reconnection that keep their words, Mistral subtitles on Voxtral Realtime 3.1, the overlay's two languages grouped by speaker, quit questions from the macOS Dock and log-out, and the other fixes of the 21 December review. |
| [2.5.0](release-2.5.0.md) | [21 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.5.0) | — | — | Optional StoreKit 2 tip jar for the Mac App Store (#203), consistent compact transcript export-format dropdown, five-second macOS System Audio Recording stall hint, and refreshed 10-image Mac App Store screenshots and EN/FR/DE listings. |
| [2.4.0](release-2.4.0.md) | [21 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.4.0) | 22 December 2026 | 22 December 2026 | Quick dictation to clipboard (`Ctrl+Shift+D` / `⇧⌘D`) with any local or cloud engine, automatic Homebrew cask updates on release, and live Mac App Store listing and badge. |
| [2.3.2](release-2.3.2.md) | [18 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.3.2) | — | — | Device-loss recovery banners and unified missing-output errors, reconnecting status cleared on recovery, Zoom echo suppression, billed-audio metering for OpenAI subtitles, frozen history durations, quiet `whisper.cpp` logging, shared `helper-common` crate and Node 26 support. |
| [2.3.1](release-2.3.1.md) | [15 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.3.1) | — | — | Audit fixes: Linux helpers no longer killed mid-session, last words and caption times kept around pauses, one local model per source, device recovery that stops looping, overlay styles changed together, running cost kept for unreported time, and right-to-left layout for Pashto and Yiddish. |
| [2.3.0](release-2.3.0.md) | [14 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.3.0) | 15 December 2026 | — | Resumable model downloads with free-space check, multi-stretch Silero VAD, session keep-awake, 180 s idle local model cache and clean helper shutdown; mid-session Bluetooth and default-device recovery fixing `RPC_E_CHANGED_MODE`; Mistral spoken-language hint, real Gemini/Mistral usage metering, Gemini detected-language chip with RTL support, and `Retry-After` rate-limit backoff. |
| [2.2.0](release-2.2.0.md) | [11 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.2.0) | Not recorded | — | Intuitive operator UI overhaul with one-click saved overlay positions and profile updates; Names and terms and clean sentence-end turn finalisation on Gemini 4 Live Translate; local Silero Hybrid VAD pause detection on Gemini Transcribe Live 1; 10-screenshot Store and guide refresh. |
| [2.1.1](release-2.1.1.md) | [11 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.1.1) | — | — | Cloud-session hardening for quiet system audio and long sessions across Gemini, OpenAI, Qwen, Mistral and DeepL; streaming helper-model hashing, Cohere helper reset, echo-filter punctuation, Names and terms import fixes and OpenAI spoken-language preservation. |
| [2.1.0](release-2.1.0.md) | [11 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.1.0) | 11 December 2026 | — | Names and terms up to 1,000 entries, pasted, imported from a `.txt` or `.csv` file and exported; Gemini subtitles on Gemini Transcribe Live 1, cheaper; Rehearse in the spoken language for subtitles. |
| [2.0.0](release-2.0.0.md) | [9 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.0.0) | 10 December 2026 | — | Cohere Transcribe 2 on your computer: Cohere Nano and 2B beside Whisper's models, more accurate and faster offline captions in 14 languages; the local engine renamed *On this computer*; the Cohere helper in every package. |
| [1.18.2](release-1.18.2.md) | [8 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.18.2) | 9 December 2026 | — | A first Linux beta (`.deb`, `.rpm`, AppImage) with the opt-in new-version notice; the Linux overlay without a graphics processor; the operator window fitted to small screens on every system. |
| [1.18.1](release-1.18.1.md) | [7 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.18.1) | Not recorded | — | The fixes from a day on a real Mac: the overlay over full-screen apps again, no audio tick from a rehearsal, the overlay starting along the bottom, Room and Remote in saved transcripts, Settings… (⌘,) on a Mac. |
| [1.18.0](release-1.18.0.md) | [4 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.18.0) | 7 December 2026 | — | Qwen LiveTranslate (Alibaba Cloud Model Studio, Singapore) as a fifth translation engine: 60 caption languages with the user's own key, about $0.30–0.51 an hour, names and terms supported. |
| [1.17.1](release-1.17.1.md) | [2 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.17.1) | 4 December 2026 | — | Gemini translation on Gemini 4 Live Translate (`gemini-4-live-translate`); a confirmation before Remove deletes a saved API key; the privacy policy and Zoom guide links open the new documentation site. |
| [1.17.0](release-1.17.0.md) | [30 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.17.0) | — | — | A text size of its own for the operator window (Windows and Mac); a Loudspeakers? reminder in the pre-flight checklist under Both sources. |
| [1.16.1](release-1.16.1.md) | [24 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.16.1) | 30 November 2026 | — | Gemini subtitles on VERBATIM, a second or two after a pause, as 1.16.0 announced; words that a final transcript drops are kept. |
| [1.16.0](release-1.16.0.md) | [23 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.16.0) | 24 November 2026 | 21 December 2026 | OpenAI subtitles through gpt-live-transcribe; continue a cloud source with offline Whisper in the same session when its engine stops; Gemini subtitles that no longer repeat earlier speech; the first words after Start kept; the fixes of the 20 November audit. |
| [1.15.0](release-1.15.0.md) | [17 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.15.0) | 23 November 2026 | — | For operators: a spending guard for cloud engines, markers and Find in the transcript, a notice on the overlay for breaks, opt-in system-wide Pause and overlay keys; a new-version notice for copies installed from GitHub; the fixes of the 16 November review. |
| [1.14.0](release-1.14.0.md) | [13 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.14.0) | 17 November 2026 | — | DeepL as an experimental fourth cloud translation engine (paid DeepL API plan only, 42 caption languages); Mistral subtitles reconnect after a transcription timeout; every overlay row shows a line when both sources share a shallow strip. |
| [1.13.1](release-1.13.1.md) | [11 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.13.1) | 13 November 2026 | — | The fixes from the Mac app's first run on a real Mac: the overlay over full-screen apps, Stop while System Audio Recording is unanswered, a refused permission flagged, plainer capture messages on both systems. |
| [1.13.0](release-1.13.0.md) | [10 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.13.0) | — | — | The Mac app for Apple silicon; Whisper on the graphics processor, speech detection, loop and credit filters and Large v3 Turbo; names and terms for Gemini Transcribe and Whisper; a question before audio first goes to a cloud provider; the Both-sources echo switch; the fixes of the 10 November review. |
| [1.12.0](release-1.12.0.md) | [27 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.12.0) | 10 November 2026 | — | Captions in Zoom: one caption language in a Zoom meeting's own caption bar, through the host's caption API token; no flashes or layout shifts in setup and the transcript; Start says why it waits for an application. |
| [1.11.0](release-1.11.0.md) | [26 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.11.0) | 26 October 2026 | — | An optional Buy Me a Coffee link in Settings › App and on the start screen, which unlocks nothing; no empty band at the bottom of the operator window. |
| [1.10.0](release-1.10.0.md) | [26 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.10.0) | 26 October 2026 | — | Cloud sessions that keep their words through a Gemini handover and retry a failed setup, system audio that keeps up under load, no process handles outside One application capture, and an overlay with fewer permissions. |
| [1.9.0](release-1.9.0.md) | [22 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.9.0) | 25 October 2026 | — | A light theme that follows Windows' app mode by default, and the fixes of the 22 October review: an overlay that survives Alt+F4, keys that fail once, causes that reach the operator. |
| [1.8.0](release-1.8.0.md) | [21 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.8.0) | 21 October 2026 | — | Read and copy the transcript during a session; Mistral subtitles on Voxtral Realtime 3, with lines that end at the speaker's turn and a names-and-terms list. |
| [1.7.1](release-1.7.1.md) | [20 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.7.1) | 21 October 2026 | — | 1.7.0 with the taskbar and Start icon shown without an accent-coloured plate. |
| [1.7.0](release-1.7.0.md) | [20 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.7.0) | — | — | Offline Whisper translation into English, an overlay that reopens where it was placed and survives a display being unplugged, and cloud sessions that reconnect instead of ending. |
| [1.6.1](release-1.6.1.md) | [6 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.6.1) | 20 October 2026 | — | The wave-to-words icon and the October design review; no new features. |
| [1.6.0](release-1.6.0.md) | [4 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.6.0) | 6 October 2026 | — | Local Whisper, two caption languages, bilingual output, Pause and editable filler words. |
| [1.5.1](release-1.5.1.md) | [23 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.5.1) | 23 September 2026 | — | Audio, safety and history fixes from the September app review. |
| [1.5.0](release-1.5.0.md) | [22 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.5.0) | — | — | Searchable caption languages and persistent favourites. |
| 1.4.2 | [21 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.4.2) | — | — | Start and Stop in a persistent bar below the header. |
| 1.4.1 | [20 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.4.1) | — | — | A clearer operator interface: tabbed Settings, profiles above setup, a session browser. |
| 1.4.0 | [19 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.4.0) | — | — | Meeting profiles, reading controls, history search and operator shortcuts. |
| 1.3.0 | [19 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.3.0) | — | — | Transcript history, Stable reading, filler-word cleanup and the German interface. |
| 1.2.4 | [14 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.2.4) | Date not recorded | — | Captions that adapt to the overlay window (#77). |
| 1.2.3 | [8 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.2.3) | — | — | Native Save As with SRT/VTT export (#26) and single-application capture (#27). |
| 1.2.2 | [8 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.2.2) | Not recorded | — | Bilingual interface, caption appearance controls, and audio capture and recovery fixes. |

1.2.0 and 1.2.1 were prepared but never tagged: 1.2.2 is the first release that carries their changes.
Older ones are on [GitHub](https://github.com/fmadore/Live-translation/releases) alone, as are the
notes of the versions without a link here, whose drafts are in this file's
[history](https://github.com/fmadore/Live-translation/commits/main/docs/release-notes.md).

## Writing the notes

The body of a **GitHub release** is for a different audience from the Store listing, and wants a
different register. Store copy is written for someone deciding whether to install; a release body is
read by someone who already has the app, or who is looking at the source. It can name versions, link
issues and say what changed under the surface. It should still not be a commit log: the commit log is
one click away and nobody wants it twice.

Each body is written before tagging, in its own `release-X.Y.Z.md` file, and committed with the
version bump. The [`Release installers`](https://github.com/fmadore/Live-translation/blob/main/.github/workflows/release.yml) workflow publishes
the release with that file, from the tagged commit, as its body once every asset is attached,
and refuses a plain tag without it. To correct a published body, edit the file and run
`gh release edit vX.Y.Z --notes-file docs/release-X.Y.Z.md`.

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
