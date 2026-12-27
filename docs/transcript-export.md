# Transcript export

Save what was captioned as a Word document, Markdown, plain text, or subtitles in SRT or WebVTT, or copy the
last minutes while the session is still running.

*Word and **Include times** come with 2.7.0.*

Choose a format above the transcript and click **Save as…**. While captions run, **Export** opens these
choices in a row, and Escape closes it. The app remembers the format and the last folder, and asks before
it replaces a file.

The file holds the captions that were finished when you clicked. What arrives while the dialog is open is
not in it, and stays marked as unsaved. If a save fails, an older file of the same name is left as it was.

## Formats

| Format | Made for |
| --- | --- |
| **Word** (`.docx`) | A document to edit, print or send; it sets two languages side by side |
| **Plain text** (`.txt`) | Reading, or pasting into another document |
| **Markdown** (`.md`) | Notes: a note-taking app or an editor shows its headings and quotes |
| **SRT** (`.srt`) | Subtitles for a video: almost every player and video editor reads it |
| **WebVTT** (`.vtt`) | Subtitles for a video on a web page; it also keeps the markers |

**Word, Markdown and plain text** keep the paragraphs, and name the source of each as the window does:
**Room** for the microphone, **Remote** for the sound of the computer. The Word document has a title, the
date, and real headings and styles, so that you can change its look in one place. Each text is marked with
its language for Word's spelling check. For subtitles that is the spoken language, when you chose it or the
engine reported it. The transcript of [a recording](recordings.md) has the name of its file in the title.

**SRT and WebVTT** give each caption line its times and its source. Lines of the two sources may overlap. A
line ends at a pause, or after a few sentences when the speaker does not pause.

The lines of the built-in demo say **Demo**, and those of [a recording](recordings.md) name nobody.

## Times

**Include times** writes beside the speaker when each paragraph began: `Room · 0:42:10` in Word and plain
text, `**Room** · 0:42:10` in Markdown. It applies to Copy, Save, the history and the question before you
quit, and is off by default. SRT and WebVTT always have the time of every line.

Times count from the start of the session, or of [the recording](recordings.md), and not from the clock on
the wall. With a cloud engine they are those at which the captions arrived, a moment after the voice.
Whisper and Cohere take them from the sound itself. Several sessions kept in one transcript are put one
after the other. A transcript recovered from an old version may have no times: it can be saved as Word,
Markdown or plain text, but not as subtitles, and copied only as a whole.

## Reading back and copying during a session

While a session runs, **Live** shows what is being said, with the transcript underneath, and **Transcript**
gives the transcript the whole space. There, each paragraph has the time at which it began beside it, and
what is being spoken now is at the end. The text stays still while you read further up or select something:
**Jump to latest** goes back to the end. Ctrl+A in the text selects the transcript alone, without the times.

**Copy** puts the last 5, 10 or 30 minutes, or everything, on the clipboard as plain text, for a chat or for
your notes. It includes what is still being said. A caption that began earlier and reaches into
those minutes is copied whole. Copying does not count as saving.

The text is always what the engine returned. Titles given in the history, the reading pace and
[hidden filler words](caption-layout.md#hide-filler-words) change nothing in it. Gemini subtitles are word
for word, with their fillers and false starts.

## The original beside the translation

A translation keeps what was said before it was translated. **Include original speech**, beside the format,
adds it. It is off by default, and is not there for subtitles, which have no other original.

- **Word** sets the original and the translation side by side in a table.
- **Plain text** adds `Original: …` under each paragraph, and **Markdown** a quote, `> *Original:* …`.
- **SRT and WebVTT** put it on a second line, in italics.

## Two caption languages

**Word** sets the two languages side by side, to compare them or to check one against the other. With the
original, it is a third column on a page turned sideways. The two translations end their sentences at different
moments, so each line of the second language stands beside the paragraph of the first that was said at the
same time. What only one of them has keeps a row with an empty cell.

**Plain text and Markdown** give each language a section of its own. **SRT and WebVTT** put the lines of both
in the order of their times, each with its language, and a player shows them together. The original, if you
include it, appears once, under the first language.

## Markers

A marker (**Add marker**, see [meeting controls](usability.md#markers-and-find-in-the-transcript)) keeps a
moment of the session, with a label if you give it one. It is never taken for speech: not on the overlay,
not in Zoom, not in the subtitles. The paragraph before it ends there.

![The Transcript tab during a session: Add marker, Find, the time range, Copy and Export, whose row holds Include original speech, Include times, the export format, Save as and Clear, then a paragraph with the time it began, a marker, Q&A — Questions from the room, at 0:01:54, a question, and an answer still being spoken.](assets/guides/transcript-marker.webp)

| Format | What a marker becomes |
| --- | --- |
| **Word** | A heading, also in Word's navigation pane |
| **Plain text** | A line between two paragraphs, `--- Talk 2 starts · 0:42:10 ---` |
| **Markdown** | A heading, `## Talk 2 starts · 0:42:10` |
| **WebVTT** | A comment, `NOTE 0:42:10 Talk 2 starts`, which players do not show |
| **SRT** | Nothing: the format has no comments, and the marker would show as a subtitle |

*From 2.7.0*, the app says so when you choose SRT for a transcript with markers, and again if you save it
as you quit. To keep them, choose another format.

A marker without a label gets a number, such as **Section 2**. Copy takes the markers of the minutes you
chose, and the history writes them in the same way.
