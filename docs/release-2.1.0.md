# Live Translation & Subtitles 2.1.0

A names and terms list of up to 1,000 entries that you can paste, import and export, and Gemini
subtitles on Google's new Gemini Transcribe Live 1 model.

## Names and terms, up to 1,000

The list in step 03 of the setup, which asks the speech engine to favour your spellings of
speakers' names, institutions, acronyms and jargon, now holds **1,000 entries** instead of 100
([guide](https://live-translation.frederickmadore.com/names-and-terms.html)).

- **Many at once.** Paste several lines into the field and each becomes an entry; from a
  spreadsheet, each row's first cell. **Import from file…** reads a `.txt` file, one entry per
  line, or the first column of a `.csv` file, separated by commas or by the semicolons Excel uses
  on a French or German Windows, with its accents in whichever encoding Excel saved it. The app
  says how many it added, and how many it left out as duplicates, too long, or past 1,000.
- **Export…** saves the list as a text file that Import reads back: one list per conference, or
  the same list on another computer. **Clear all** empties it after asking once.
- **Long lists** get a search field from 30 entries, and scroll in their own box.
- **What each engine reads.** Gemini subtitles take the whole list, as Google documents up to
  1,000 terms. Mistral Voxtral, OpenAI subtitles and Qwen take the first 100, as before, until a
  longer list has been tried with each; Whisper as many as fit its short prompt. The setup says so
  once the list is longer than the selected engine reads: put the names that matter most at the
  top.

## Gemini subtitles on Gemini Transcribe Live 1

Gemini subtitles move from `gemini-3.5-transcribe-live` to **`gemini-transcribe-live-1`**, which
Google released as stable on 10 December 2026: a drop-in replacement with the same connection,
setup and languages. Google reports lower latency and better accuracy on noisy and telephone
audio, short replies and spelled-out codes. It is also cheaper: about **$0.23 to $0.38 an hour**
in provider charges, instead of $0.30 to $0.54
([Gemini notes](https://live-translation.frederickmadore.com/gemini-live-api.html)).

## Fix

- **Rehearse in the spoken language.** For subtitles, Rehearse now plays the bundled recording in
  the spoken language the engine is told to expect: French when that is French, English
  otherwise. It used to follow the caption language, which Subtitles mode no longer shows, so a
  French setup on the local engine rehearsed in English
  ([#329](https://github.com/fmadore/Live-translation/pull/329)).
- **Linux: the caption overlay no longer takes the keyboard at launch.** Some window managers
  made the empty overlay, not the main window, the active window when the app started.

## Under the surface

- No command, event, error id, capability or CSP change. A list file is read by the window's own
  file input and never leaves the computer; the export uses the transcript Save dialog. The core
  checks the 1,000-entry limit again at Start and sends each engine its share
  (`glossary::engine_limit`), and a contract test holds the interface to the same numbers.
- The [privacy policy](https://live-translation.frederickmadore.com/privacy.html) has a new date,
  11 December 2026: it says how many entries each provider receives and that imported and
  exported files stay on your computer. No new recipient.
- Not yet tried: a live session on the new Gemini model, a list of several hundred names in a real
  session, and the file import in the Mac App Store build's sandbox.

## Downloads

- **Windows:** for the Microsoft Store, upload
  [Live.Translation_2.1.0.msixbundle](https://github.com/fmadore/Live-translation/releases/download/v2.1.0/Live.Translation_2.1.0.msixbundle),
  with native x64 and ARM64 packages at version **2.1.0.0**; the Store signs accepted packages.
  The separate MSIX files are for per-architecture testing, and the EXE and MSI installers for
  installing outside the Store (they are unsigned).
- **macOS 15 or later, Apple silicon:** `Live.Translation_2.1.0_aarch64.dmg`, signed with the
  developer's Developer ID and notarised by Apple.
- **Linux (beta), x64:** `Live.Translation_2.1.0_amd64.deb`,
  `Live.Translation_2.1.0_x86_64.rpm` or `Live.Translation_2.1.0_amd64.AppImage` (unsigned);
  [installing](https://live-translation.frederickmadore.com/linux.html#installing).

The [release handoff](https://github.com/fmadore/Live-translation/blob/main/docs/store-updates.md#release-210-handoff)
records the package checks and the remaining Store steps.
