# Captioning an event

How to put live captions in front of an audience, at a talk, on a video call, or both at once. Allow an
hour the day before, and ten minutes in the room.

## What kind of event it is

| Event | Where the audio comes from | Where people read |
| --- | --- | --- |
| A talk in a room | **Room mic** | The overlay, on the projector |
| A call that you follow yourself | **System audio** | The overlay, on your own screen |
| A call where you caption for everyone | **System audio**, or **Both** if you speak too | [Zoom's own captions](zoom-captions.md), or your shared screen |
| A hybrid event | **Both** | The projector for the room, Zoom's captions for those far away |
| A film or a recorded talk shown in a room | **System audio** | The overlay, over the film |

**Subtitles** writes what is said in the language it is said in, and works offline. **Live
translation** writes it in another language, with a [cloud engine](cloud-engines.md), or in English
with [Whisper on your computer](local-whisper.md#translation-into-english). For an audience that shares
no language, choose a [second caption language](usability.md#two-caption-languages-and-original-speech).

## The day before

1. **Choose the engine and prepare it.** Download a model on your computer, or
   [get a key](cloud-engines.md#getting-a-key) and save it. If the event depends on a cloud engine,
   download a model too: it can
   [take over](local-whisper.md#when-a-cloud-engine-stops-continue-with-whisper) should the connection
   fail.
2. **Enter the names.** The speakers, their institutions and the terms of the subject go in
   [Names and terms](names-and-terms.md), the most important first.
3. **Click Rehearse.** A sample talk goes through the whole chain, from the engine to the overlay. With
   a cloud engine it is billed like speech, for as long as it runs.
4. **Try real voices.** Play a talk by the same speaker, or one in the same language, for ten minutes.
   Accents, numbers and names show what to expect. If it is not good enough, there is still time to try
   another engine.
5. **Save the setup.** **Save current setup…** makes a [profile](usability.md#meeting-profiles) that
   brings everything back at once.
6. **Tell people.** Say to the speakers that they will be captioned, and by which service, if there is
   one: their voice goes to it. Ask them before you keep a transcript.

## In the room

1. **Connect the projector first**, and set Windows or macOS to extend the desktop. Then load your
   profile.
2. **Choose the microphone.** The one that counts is close to the speaker's mouth. A lapel or table
   microphone, or a feed from the room's sound desk, makes more difference than the choice of engine. A
   laptop at the back of the room hears mostly the room.
3. **Click Test audio** and have somebody speak from the lectern. The level should move with the voice
   and rest when nobody speaks.
4. **Place the overlay.** Click **Move overlay**, drag it to the projector, and click **Snap to bottom**
   or leave it at the top, above the heads of the first row. Click **Done**; clicks now go through it.
   Save the place if you will use another one too.
5. **Walk to the last row** and read. The *Large room* preset, under **Settings → Captions**, is a good
   start; [Caption layout](caption-layout.md) has the rest. Look at the captions over the brightest
   slide.
6. **Start the slide show, then come back.** With a single screen, turn on
   [the keys that work while other apps are in front](usability.md#system-wide-pause-and-overlay-keys):
   they pause the captions and hide the overlay without leaving the slides.
7. **For the people on the call**, start [sharing with Zoom](zoom-captions.md), or share the whole screen
   and not one window, since the overlay is a window of its own.
8. **If the call comes out of loudspeakers** and you use **Both**, turn on
   [Leave out the call heard by the room mic](usability.md#both-sources-headphones-or-loudspeakers), or
   every remote speaker is captioned twice.
9. **Plug the computer in**, and turn off notifications if they would appear on the projector.

When every line of the checklist is ready, click **Start** a minute before the talk.

## While people speak

- **Watch the levels, not the words.** Captions are always a little behind, and correct themselves. What
  needs you is a source that has gone quiet or stopped, and the app says so.
- **Mark the talks.** **Add marker**, or Ctrl+Shift+M (⇧⌘M on a Mac), puts a title in the transcript
  where the next speaker or the questions begin.
- **Repeat questions from the floor** into the microphone, or pass one round. What it does not hear is
  not captioned.
- **If a source stops**, the message says which, and what to do. [Troubleshooting](troubleshooting.md)
  has each message.

## During a break

Click **Pause**. A cloud engine stops billing, and the clock and the transcript wait. **Show a notice
on the overlay…** puts a line such as *Back soon* where the captions were, and it goes by itself when
they come back. Hiding the overlay is not a pause: the engine goes on listening, and billing.

In case you forget, the [spending guard](usability.md#spending-guard-for-cloud-engines) can pause a
session in which nothing has been said for a while.

## Afterwards

1. Click **Stop captions**, and wait for *Finishing the transcript* if there is one: a model on your
   computer may be a few seconds behind.
2. **Save as…** writes [a document or subtitles](transcript-export.md). SRT or WebVTT goes with a
   video of the talk.
3. If you did not record the event but someone did, [transcribe that recording](recordings.md) instead:
   with time to spare, a more accurate model can be used.
4. Read it through before you send it. Automatic captions get names, numbers and negations wrong, and a
   transcript looks more certain than it is.

## When captions are not enough

These captions are made by a machine. They help many people to follow, and they make mistakes that are
hard to notice for somebody who relies on them. Where a person needs captions to take part, or where the
law or a contract asks for a given accuracy, engage a human captioner or interpreter, and ask that
person what works for them.
