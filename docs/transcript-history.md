# Transcript history

Keep what was captioned on your own computer, to name, search, read, copy and export past sessions
later. It is off until you turn it on: **Settings → Transcript history → Automatically save sessions
locally**.

## What is kept

Each Start begins a new session, and each finished line is added to it within five seconds. Pause goes
on in the same session. If you turn the history on in the middle of a session, it keeps what is said
from then on, not what came before. A session in which nothing was said is not kept.

After a crash, everything up to the last few seconds is still there. On your computer, Whisper goes on
writing finished lines after **Stop**; wait until it is done before you export.

Sessions are ordinary files, unencrypted, and stay until you delete them. They hold text only: no sound,
no API key, and no name of a device or an application. They are never sent anywhere. The
[privacy policy](privacy.md#optional-transcript-history) says what each holds. They are in:

- **Windows:** `%LOCALAPPDATA%\io.github.fmadore.live-translation\history`, or
  [a folder of its own](privacy.md#windows) for the Microsoft Store copy
- **macOS:** `~/Library/Application Support/io.github.fmadore.live-translation/history`
- **Linux:** `~/.local/share/io.github.fmadore.live-translation/history`

The history and the recovery copy, which brings back one transcript after a crash, are two separate
choices.

## Reading a session again

The list gives the date, the duration and the languages of each session, both of them when there were
two, such as `→ FR + DE`. [A recording](recordings.md) is listed under the name of its file. Click a
session to read it in paragraphs, each with its time, its speaker and, under a translation, the original
speech.

From there you can copy it or save it as Word, Markdown, plain text, WebVTT or SRT, with the
[same choices](transcript-export.md) as in the main window. Nothing you do in the history changes the
transcript on screen.

## Several sessions at once

Tick the sessions you want, or click **Select all shown** for every one that matches your search and
filters.

- **Save selected to a folder…** writes each in the format you chose. A file that already exists is kept,
  and the new one gets ` (2)` after its name.
- **Delete selected** removes them after asking once.

If something fails, the others still go through, and the app says which failed and why.

## Deleting

**Delete**, then **Delete permanently**, removes a session. Clearing the transcript, quitting or turning
the history off deletes nothing. If you delete the session that is running, the rest of it is not kept
either.

## Quitting with a transcript that you have not saved

*From 2.7.0.* With the history on, the app closes without asking, because the transcript is already
there. It still asks when a part is missing: lines from before you turned the history on, a transcript
restored after a crash, or a session that you deleted. **Unsaved**, beside the transcript, is about a
file of your own, and stays until you save one. Up to 2.6.0, the app always asks.

## Titles and search

Saved sessions can be renamed (up to 120 characters; clearing the title restores the date label),
even while a session is still live. Renaming never modifies caption text.

![Settings, Transcript history tab: three saved sessions with search, date and language filters, Community gardens — Annual seminar selected with its title field, Copy transcript, export format, Save as, Delete, and its text with the time each paragraph began.](assets/guides/transcript-history.webp)

Search matches session titles, caption text, markers and available source text. The language
filter checks the translation target (either target in a two-language session) or, for subtitles,
the spoken language you chose, if it is one of those in the list; a language left to be detected
stays marked unknown rather than guessed. Up to 2.6.0 the choice was not kept, so subtitles from
before are all under **Auto-detected / unknown**. Filters never delete sessions or alter exports.

Enter date bounds in year-month-day order or use the calendar button (**YYYY-MM-DD** in English,
**AAAA-MM-JJ** in French, **JJJJ-MM-TT** in German; e.g. `2026-09-20`). Invalid dates display a
localised error without replacing the last valid filter. Both bounds include the full local day.
Clear a field to remove one bound, or click **Clear filters** to reset search, dates and language.
The native calendar popup follows your system's regional format.
