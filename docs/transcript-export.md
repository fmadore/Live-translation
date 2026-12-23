# Transcript export

Export your session transcript as a Word document, Markdown, plain text, SubRip (SRT) or WebVTT,
or copy recent minutes to the clipboard while a meeting is still under way.

Choose a format in the transcript toolbar and click **Save as…**. While captions run, the toolbar
keeps to **Add marker**, **Find** (on the Transcript tab) and **Copy**: **Export** opens the format,
**Include original speech**, **Include times**, **Save as…** and **Clear** in a row under it, and
Escape puts them away. The
chosen format carries across Start, Stop, restarts and the History view. Your system's native Save
As dialog opens, asks before overwriting an existing file, and adds the default file extension.
The app remembers the last successful export folder across restarts, falling back to Documents if
that folder no longer exists. The overlay window has no filesystem access.

Cancelling the dialog leaves the transcript, saved status and recovery copy untouched; cancelling
from the quit prompt keeps the app open. Saving from the quit prompt uses the toolbar's chosen
format, falling back to Markdown if WebVTT or SRT is selected on an older recovered transcript
with no cue timing. Each export writes a snapshot of finalised captions — anything arriving while
the dialog is open stays unsaved and eligible for recovery. Writes go to a flushed temporary file
in the target folder before replacing the destination, so a failed write never truncates an
existing file.

Word, Markdown and plain text preserve paragraph grouping and localised source labels: **Room** for
the microphone and **Remote** for system audio, the same words the window and the overlay use. The
Word document (`.docx`) has a title, the date and real heading and paragraph styles, so its look can
be changed in one place, and each text is marked with its language for Word's spelling check. WebVTT
uses voice tags, and SRT prefixes each cue with its localised source name. Both keep every finalised line,
order cues by start time, allow overlapping microphone and system cues, and support durations past
24 hours. Single-frame turns get a minimum 1 ms duration. A cue is one caption line. Lines end at a
pause, or after a few sentences when the speaker does not pause; Gemini Transcribe and Whisper end
them where their own segments end.

Cue timing comes from the app's monotonic session clock rather than wall-clock timestamps or an
audio recording. Cloud provider latency is included, so these are caption timings rather than
forced speech alignment. Whisper maps segment offsets back to capture timestamps so processing
delays do not drift cues; wait for Stop to finish Whisper's backlog before exporting a complete
transcript (discarding the backlog inserts an incomplete-transcript notice). Reconnects share the
session clock, and separate sessions kept in one transcript are appended after the previous last
cue without idle gaps. Older recovery files without timing remain exportable as Word, Markdown or
plain text, with timed formats disabled and explained rather than given guessed timestamps.

## Reading back and copying during a session

While a session runs, the stage offers two tabs: **Live** (current turns with the transcript
underneath) and **Transcript**, which gives the full log the entire stage. Your choice is
remembered. The transcript view displays turns still being spoken at the bottom, plus the original
speech under each paragraph when **Include original speech** is ticked, as Save and Copy write it.
Each paragraph has the time it began beside it, counted from the start of the session, to find a
passage again or to quote it; the times are left out of a selection. New lines never jump the scroll position while you are scrolled up or
selecting text; click **Jump to latest** to return to the bottom, and press Ctrl+A inside the log
to select only the transcript.

**Copy** puts plain text on the clipboard — matching a plain-text export, with speaker labels and no
header — ready to paste into chat or notes mid-meeting. Choose the last 5, 10 or 30 minutes or the
whole transcript, including turns still being spoken. Captions that began before the selected
window and extend into it are copied whole. A recovered transcript without timing can only be
copied whole. Copying does not mark the transcript as saved.

Session titles, history search, reading pace, hold duration and the local filler filter never
alter exported text or the date-based filename. Raw export text is what the provider returned:
Gemini Transcribe returns it word for word, fillers and false starts included. See
[history titles and search](transcript-history.md#titles-and-search) and
[reading controls](caption-layout.md#reading-pace-and-preview).

## Times

**Include times** writes when each paragraph began beside its speaker, as `Room · 0:42:10` in Word
and plain text and `**Room** · 0:42:10` in Markdown: the times the Transcript tab and History show. It
applies to Copy, Save, History and the quit prompt, and is off by default. WebVTT and SRT always
time every line, so it changes nothing there. A recovered transcript without timing has none to
write, and the choice is hidden.

## Bilingual and two-language exports

Translation keeps what was said before translating it. Whenever a transcript includes original
speech, **Include original speech** appears beside the format selector (and in History), and the
quit prompt follows the same choice. Word sets the original and the translation side by side in a
table. Plain text adds `Original: …` beneath each paragraph, Markdown uses a `> *Original:* …`
blockquote, and WebVTT and SRT put the original on an italic second line (`<i>…</i>`). Subtitles
have no separate original, so the toggle is hidden. It is off by default.

A Word export of a two-language session sets the two languages side by side too, to compare them or
check one against the other, with the original as a third column on a landscape page when it is
included. The two engines end their sentences at different moments, so each line of the second
language stands beside the paragraph of the first it was said with, by its time. Speech that only
one language has, as when the speaker already used the other, keeps a row with one empty cell.

The other formats group paragraphs by language rather than alternating line by line: plain text and
Markdown export one headed section per language, while WebVTT and SRT interleave cues by start time
with source and language labels so subtitle players stack them cleanly. Original speech, when
included, appears once under the first language. Single-language transcripts export as usual.

## Markers

Transcript markers (**Add marker**, see
[meeting controls](usability.md#markers-and-find-in-the-transcript)) store an optional label and
the exact session timestamp at which you added them. Because they sit beside the caption lines
rather than inside them, timed exports, the overlay and Zoom sharing never mistake a marker for
speech, and each marker cleanly ends the paragraph before it.

![The Transcript tab during a session: Add marker, Find, the time range, Copy and Export, whose row holds Include original speech, the export format, Save as and Clear, then two caption lines, a marker, Q&A — Questions from the room, at 0:01:54, and a line still being spoken.](assets/guides/transcript-marker.png)

- **Word:** a heading, listed in Word's navigation pane. A table ends before it and starts again
  after it.
- **Plain text:** a divider line between paragraphs, `--- Talk 2 starts · 0:42:10 ---`.
- **Markdown:** a heading, `## Talk 2 starts · 0:42:10` (or `###` under each language heading in
  a two-language export).
- **WebVTT:** a `NOTE 0:42:10 Talk 2 starts` comment block before the first cue at or after that
  moment (a marker-only document contains just these comments). Players ignore comments, cue
  numbering is unaffected, and any `-->` inside the label is escaped to `->`.
- **SubRip:** omitted, because SRT has no comment syntax and a marker cue would appear as a
  subtitle.

Blank markers are numbered automatically in the interface language (**Section 2**,
**Abschnitt 2**). Copy includes markers inside its time window, and History Copy and Save format
markers identically.

## Verification

Automated tests cover cancelled saves and quits, captions arriving while the dialog is open,
atomic replacement and failed-write clean-up, format persistence, untimed recovery, overlapping
sources, session restarts, escaping and durations past 24 hours. For Word they cover the pairing of
two languages, right-to-left text, characters the file format does not allow, and the package's
parts. On 23 December 2026 sample documents in one, two and three columns also passed a check
against the Word schema and opened correctly in LibreOffice; they have not been opened in Word.

Native manual checks (issue #26, introduced in 1.2.3) remain part of release verification for
development, NSIS and Store MSIX builds:

- Save each format to a chosen folder, including paths with accents and spaces.
- Reopen Save As and restart the app; confirm the last successful folder is remembered.
- Pick an existing filename, decline overwriting, then overwrite on a second attempt.
- Cancel from both the toolbar and the quit prompt; confirm nothing is written and the app stays
  open.
- Try an unwritable destination; confirm the previous file and unsaved indicator survive.
- Open exported SRT and WebVTT files in a subtitle player and check two-source captions.
