# Transcribing a recording

Turn an interview, a lecture or a video on your computer into a transcript with times, and save it as
a Word document, text or subtitles. The file is read on your computer by Whisper or Cohere
Transcribe: it needs no account or API key, costs nothing and sends nothing.

*From 2.7.0.*

## Using it

1. Under **Where the audio comes from**, click **Transcribe a recording…** and choose an audio or
   video file. The engine chosen for live captions does not matter and stays as it is.
2. Choose the **model**. The one you use for live captions is proposed, or else the most accurate
   you have downloaded; one you do not have yet can be downloaded from here. Nobody is waiting to
   read along, so a slower and more accurate model than live captions allow is often worth it
   ([the models](local-whisper.md#which-model)).
   ![Transcribe a recording: the chosen file and its length, the model, the spoken language left to be detected, Translate into English, and the Transcribe button.](assets/guides/recording.webp)

3. Choose the **spoken language**, or leave **Detect automatically**, which can also follow a
   recording that changes language, where there is a pause of about a second between the two.
   Naming the language is safer, and often faster, when there is only one.
4. Tick **Translate into English** to have the transcript in English instead. Tiny, Base and Small
   can translate; the choice is not shown for the other models.
5. Click **Transcribe**. The text appears as it is made, with how far it has got and about how long
   the rest will take. **Pause** and **Stop** work as in a session, and Stop keeps what is there.
6. **Save as…** writes it in any of the [export formats](transcript-export.md): Word, Markdown and
   text, or SRT and WebVTT to caption the video. Word and Markdown name the file in the title. With
   the spoken language chosen in step 3, Word checks the spelling in it.

![A recording being transcribed: how far it has got, 17:45 of 45:10, about 4 minutes left, with the text so far below.](assets/guides/recording-progress.webp)

A new transcript takes the place of the one on screen. If that one has not been saved, the dialog
says so and offers to save it first.

The times are the recording's own: a line at 0:12:40 is what is said 12 minutes and 40 seconds in.
**Include times** writes them in Word, Markdown and text too. No speaker is named, since the app
cannot tell the voices in one file apart.

[Names and terms](names-and-terms.md) from your setup help Whisper to spell what it hears, as they
do live. With [Transcript history](transcript-history.md) on, the transcript is kept there under the
name of the file.

While a recording is transcribed, nothing in the room is captured, and nothing is shown on the
overlay or sent to Zoom.

## How long it takes

That depends on the model and the processor, and on how much of the recording is speech, since
silence is skipped. On a computer that keeps up with live captions with a model, transcribing takes
less time than the recording lasts with the same one. Whisper uses your
[graphics processor](local-whisper.md#graphics-processor) as it does live.

The computer stays awake until the end, and you can go on using it meanwhile.

## Which files

The sound in a file decides, not its name.

| Sound | In |
| --- | --- |
| MP3 | `.mp3` |
| AAC, including HE-AAC | `.m4a`, `.mp4`, `.mov`, `.aac`, `.mkv`, `.3gp` |
| Opus | `.opus`, `.ogg`, `.webm`, `.mkv`, `.mp4` |
| Vorbis | `.ogg`, `.webm`, `.mkv` |
| FLAC, Apple Lossless | `.flac`, `.m4a` |
| Uncompressed | `.wav`, `.aiff`, `.caf`, `.mov` |

Of a file with several sound tracks, the main one is read. Voice memos, phone recordings and the
recordings of Zoom, Teams and OBS are normally among these.

These cannot be read: Windows Media (`.wma`, `.wmv`), AC-3 and other surround sound, AMR from older
phones, copy-protected files, and WAV files over 4 GB. A free tool such as
[VLC](https://www.videolan.org/vlc/) or [Audacity](https://www.audacityteam.org/) can save them as
MP3 first.

A file that is damaged in places is read past them. One that breaks off, as when a recorder ran out of
power, is transcribed as far as it goes.
