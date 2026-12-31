# Releases

Every version, what it brought and where it is. This table is the only place that says which version
each store has: other pages link here instead of saying it again.
[Releasing a version](store-updates.md#what-to-write-and-where) says when to write in it.

## Published releases

The version leads to its notes, and the date to its page on GitHub, with the files. For the two
stores, the date is the first on which the version was seen live there. A dash means that it never
was: its changes came with the next one that was. The last column is also the public site's
[What is new](https://live-translation.frederickmadore.com/changelog.html), so it is written for those
who use the app; what changed under the surface is in the notes.

| Version | GitHub | Microsoft Store | Mac App Store | What it brought |
| --- | --- | --- | --- | --- |
| [2.8.1](release-2.8.1.md) | [31 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.8.1) | Not yet | Not yet | The macOS disk image itself is notarised and stapled; the default caption strip stays clear of the Dock and taskbar; **Move overlay** moves keyboard focus straight to the overlay so Arrow keys, Enter and Escape work immediately; the Linux AppImage opens links and keeps the screen awake cleanly without passing its bundled libraries to host tools. |
| [2.8.0](release-2.8.0.md) | [29 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.8.0) | Not yet | Not yet | On Linux, captions that stay in front of slides and let clicks through on a Wayland desktop, the two global keys there, and captions from one application; the packages bring every library they need. On every system, Whisper Tiny, Base and Small write fewer words that nobody said, such as "Thank you.", when you have chosen the spoken language. |
| [2.7.0](release-2.7.0.md) | [28 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.7.0) | Not yet | Not yet | Transcripts of audio and video files on your computer; export to Word; captions on a second display; offline words shown as they are spoken with Whisper and Cohere; Whisper Tiny, Base and Small on Snapdragon's Hexagon NPU (Windows ARM64 Store package); **Test this computer**; times in the transcript; DeepL glossaries and six more DeepL languages. Captions stay readable over a white slide, system audio no longer stops on Linux, and Gemini's running cost follows its published price. |
| [2.6.0](release-2.6.0.md) | [22 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.6.0) | Not yet | 23 December 2026 | A clearer window: Start says what it waits for, each engine takes one line, and saving, copying and clearing the transcript are under one **Export** menu. The overlay names each speaker once and keeps their two languages together. Mistral subtitles use Voxtral Realtime 3.1. Dictation carries on after a lost microphone, a lost connection is announced at once, and quitting from the Mac's Dock asks about unsaved captions. |
| [2.5.0](release-2.5.0.md) | [21 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.5.0) | — | — | An optional tip jar in the Mac App Store version, which unlocks nothing. On a Mac, the app says which system setting to open when macOS holds back the sound of the computer. |
| [2.4.0](release-2.4.0.md) | [21 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.4.0) | 22 December 2026 | 22 December 2026 | **Dictate** (`Ctrl+Shift+D` / `⇧⌘D`): speak, and the text is on the clipboard, with any engine and translated if you wish. Homebrew follows each release by itself. |
| [2.3.2](release-2.3.2.md) | [18 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.3.2) | — | — | A banner for every microphone, output or application lost during a session, with a way to go on. Captions shared with Zoom no longer repeat what loudspeakers play into the microphone, and the cost of OpenAI subtitles counts the time that is billed. |
| [2.3.1](release-2.3.1.md) | [15 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.3.1) | — | — | Offline captions no longer stop on Linux, short last words before a pause are kept, and exported subtitles follow the speech. The app recovers a lost device without trying for ever, and Pashto and Yiddish are set from right to left. |
| [2.3.0](release-2.3.0.md) | [14 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.3.0) | 15 December 2026 | — | An interrupted model download goes on where it stopped. A Bluetooth headset or a new default device can come and go during a session on Windows, and the computer stays awake while captions run. Mistral takes a hint of the spoken language, Gemini subtitles show the language they hear, and the running cost of both follows the use they report. |
| [2.2.0](release-2.2.0.md) | [11 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.2.0) | Not recorded | — | A setup in four steps from top to bottom, saved places for the overlay, and profiles that load in one click. Gemini translation follows your names and terms, and Gemini captions end with the sentence. |
| [2.1.1](release-2.1.1.md) | [11 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.1.1) | — | — | Cloud engines that hold through silence and long meetings, a better filter for the echo of loudspeakers, and fixes to the import of names and terms. |
| [2.1.0](release-2.1.0.md) | [11 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.1.0) | 11 December 2026 | — | Names and terms up to 1,000 entries, pasted, imported from a `.txt` or `.csv` file and exported; Gemini subtitles on a cheaper model, Gemini Transcribe Live 1; Rehearse in the spoken language for subtitles. |
| [2.0.0](release-2.0.0.md) | [9 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v2.0.0) | 10 December 2026 | — | Cohere Transcribe 2 on your computer: two models beside Whisper's, Cohere Nano and 2B, for more accurate and faster offline captions in 14 languages. |
| [1.18.2](release-1.18.2.md) | [8 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.18.2) | 9 December 2026 | — | A first Linux beta, as `.deb`, `.rpm` and AppImage, with an optional notice of new versions; a window that fits small screens on every system. |
| [1.18.1](release-1.18.1.md) | [7 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.18.1) | Not recorded | — | Fixes from a day on a real Mac: the overlay stays over full-screen apps and starts along the bottom, saved transcripts say Room and Remote, and `⌘,` opens Settings. |
| [1.18.0](release-1.18.0.md) | [4 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.18.0) | 7 December 2026 | — | Qwen LiveTranslate as a fifth translation engine: 60 caption languages with your own key from Alibaba Cloud, for about $0.30–0.51 an hour, names and terms included. |
| [1.17.1](release-1.17.1.md) | [2 December 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.17.1) | 4 December 2026 | — | Gemini translation on Gemini 4 Live Translate; a question before a saved key is deleted; a website for the guides and the privacy policy. |
| [1.17.0](release-1.17.0.md) | [30 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.17.0) | — | — | A text size of its own for the window you work in, on Windows and Mac; a reminder about loudspeakers in the checklist when the room and the computer are both captioned. |
| [1.16.1](release-1.16.1.md) | [24 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.16.1) | 30 November 2026 | — | Gemini subtitles that arrive a second or two after a pause, and keep the words that a final transcript drops. |
| [1.16.0](release-1.16.0.md) | [23 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.16.0) | 24 November 2026 | 21 December 2026 | OpenAI subtitles; going on with offline Whisper in the same session when a cloud engine stops; Gemini subtitles that no longer repeat earlier speech; the first words after Start kept. |
| [1.15.0](release-1.15.0.md) | [17 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.15.0) | 23 November 2026 | — | For whoever runs the event: a limit on cloud spending, markers and Find in the transcript, a notice on the overlay for breaks, and Pause and overlay keys that work in any program. Copies installed from GitHub can say when a new version is out. |
| [1.14.0](release-1.14.0.md) | [13 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.14.0) | 17 November 2026 | — | DeepL as an experimental fourth cloud translation engine, with 42 caption languages and a paid DeepL API plan; Mistral subtitles that reconnect; every row of a shallow overlay shows a line when both sources share it. |
| [1.13.1](release-1.13.1.md) | [11 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.13.1) | 13 November 2026 | — | Fixes from the Mac app's first run on a real Mac: the overlay over full-screen apps, a refused permission pointed out, and plainer messages about the sound on both systems. |
| [1.13.0](release-1.13.0.md) | [10 November 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.13.0) | — | — | The Mac app, for Apple silicon. Whisper on the graphics processor, with Large v3 Turbo, and with fewer of the phrases it invents over silence. Names and terms for Gemini subtitles and Whisper, a question before sound first goes to a cloud service, and a switch that leaves out the call heard by the microphone. |
| [1.12.0](release-1.12.0.md) | [27 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.12.0) | 10 November 2026 | — | Captions in Zoom: one caption language in the meeting's own caption bar, with the host's caption API token. |
| [1.11.0](release-1.11.0.md) | [26 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.11.0) | 26 October 2026 | — | An optional Buy Me a Coffee link in the app, which unlocks nothing. |
| [1.10.0](release-1.10.0.md) | [26 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.10.0) | 26 October 2026 | — | Cloud sessions that keep their words while Gemini changes connection, and system audio that keeps up when the computer is busy. |
| [1.9.0](release-1.9.0.md) | [22 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.9.0) | 25 October 2026 | — | A light theme, which follows Windows by default; an overlay that Alt+F4 no longer closes; error messages that say what failed. |
| [1.8.0](release-1.8.0.md) | [21 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.8.0) | 21 October 2026 | — | Read and copy the transcript during a session; Mistral subtitles on Voxtral Realtime 3, with lines that end at the speaker's turn and a names-and-terms list. |
| [1.7.1](release-1.7.1.md) | [20 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.7.1) | 21 October 2026 | — | 1.7.0 with a cleaner icon in the taskbar and in Start. |
| [1.7.0](release-1.7.0.md) | [20 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.7.0) | — | — | Offline Whisper translation into English, an overlay that reopens where it was placed and survives a display being unplugged, and cloud sessions that reconnect instead of ending. |
| [1.6.1](release-1.6.1.md) | [6 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.6.1) | 20 October 2026 | — | A new icon and a review of the design; no new features. |
| [1.6.0](release-1.6.0.md) | [4 October 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.6.0) | 6 October 2026 | — | Whisper on your computer, two caption languages at once, Pause, and a list of filler words to leave out. |
| [1.5.1](release-1.5.1.md) | [23 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.5.1) | 23 September 2026 | — | Fixes to the sound, the saved history and the questions before something is lost. |
| [1.5.0](release-1.5.0.md) | [22 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.5.0) | — | — | Caption languages that you can search and mark as favourites. |
| 1.4.2 | [21 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.4.2) | — | — | Start and Stop in a bar that stays at the top of the window. |
| 1.4.1 | [20 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.4.1) | — | — | A clearer window: Settings in tabs, profiles above the setup, and a list of saved sessions. |
| 1.4.0 | [19 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.4.0) | — | — | Profiles, reading controls, search in the history, and keyboard shortcuts. |
| 1.3.0 | [19 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.3.0) | — | — | Transcript history, the *Stable reading* layout, filler words left out, and the interface in German. |
| 1.2.4 | [14 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.2.4) | Date not recorded | — | Captions that adapt to the size of the overlay. |
| 1.2.3 | [8 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.2.3) | — | — | Saving as SRT or WebVTT, and captioning a single application. |
| 1.2.2 | [8 September 2026](https://github.com/fmadore/Live-translation/releases/tag/v1.2.2) | Not recorded | — | The interface in English and French, control over how the captions look, and fixes to the capture of sound. |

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
