# Caption layout

Where the captions sit, how their lines are set, how long they stay, and which words are left out.

They have a window of their own, the *overlay*, in front of every other program. Once it is locked, it shows
text and nothing else, and clicks go through it to what is underneath.

## Placing the overlay

1. Click **Move overlay**. Handles and a few buttons take the place of the captions.
2. Drag it to where people will look, and pull its edges. A wider overlay fits more words on a line, and a
   taller one keeps more of what was just said. **Snap to bottom** makes it a strip along the bottom of the
   screen, high enough for two lines of each source.
3. Click **Lock into place** on the overlay, or **Done** in the window.

The app remembers the place for each arrangement of displays, up to eight of them: on the projector when it
is plugged in, on the laptop when it is not. If the projector is unplugged during a session, the overlay
moves to a display that is left, and goes back when the projector does, without a break in the captions. With
displays that it has not seen, it opens at its last place, and the very first time along the bottom of
the main display. Another scale for a display in Windows makes it another arrangement.

**Save position…**, with the overlay controls and in **Settings → Captions**, keeps up to six places under a
name, such as *Projector bottom* and *Laptop top*. One click moves the overlay there, during a session too.
Saving under the same name again replaces the place.

![Saved overlay positions (Projector bottom, Laptop top), Save position, and the Notice on the overlay controls in the running rail.](assets/guides/overlay-positions-notice.webp)

## Three layouts

**Settings → Reading → Caption layout** shows them side by side, each drawn as it sets its lines. The size,
the font and the colours stay the same when you change from one to another.

### Fit window

The layout the app starts with. The text takes the whole width of the overlay and sits at its bottom, at
the size you chose. When space is short, older words go first: the newest always have room.

### Compact

Short lines, however wide the overlay is. **Line width** goes from 20 to 60 characters, and is 30 at first. A
narrow overlay shortens them further.

### Stable reading

For those who read every word, like a teleprompter. The text starts at the top left, and new words follow the
last ones. When the overlay is full, it moves up by one whole line. Nothing is centred again and nothing
changes colour while the speaker goes on, so the eye keeps its place. The backing is even over the whole
area, so that the text can be read on a white slide too.

The text stays through a pause. When the session ends, its last lines clear after the
[reading pause](#reading-pace-and-preview). Another size, another font, a second source or a correction by the
engine can still move the lines.

![Stable reading on the overlay over a light slide: three lines of English captions, aligned on the left, on an even dark backing.](assets/guides/stable-reading-overlay.webp)

### When both sources speak

The sound of the computer is above and the microphone below, each with its name, and they share the height. A
source that is alone has the whole overlay, without a name.

If the overlay is too shallow for a line of each, the app brings the rows closer, makes the text
smaller, and hides the original speech, rather than leave out a row. A note under **Caption size** then says at
what size the captions are drawn. Click **Move overlay**, then **Snap to bottom**, to give them room.

## Reading pace and preview

**Settings → Reading** has two choices about time:

- **Keep finished captions**, from 2 to 30 seconds, and 4 at first. This is how long the last words of a
  speaker stay when nothing follows. New speech never waits for it. Words that the engine leaves unfinished go
  after 3 seconds. In Stable reading, it counts only at the end of the session.
  With a model on your computer it is at least 12 seconds, since captions then come about every 10.
- **Caption updates**, *Immediate* or *Steadier*. Engines often correct a word or two while a sentence is
  under way. *Steadier* shows such changes together, about twice a second, so that the text flickers less. A
  finished sentence appears at once in both.

**Settings → Captions** shows a sample at the size you chose, over a light slide and a dark one. The presets
**Standard**, **Large room** and **High contrast** set the size, the font, the layout and the colours
together. **Reset** brings back the first look, layout and pace, and leaves the overlay where it is. The
real overlay may be wider or narrower than the sample, so finish on the display that people will read.

## Hide filler words

Takes "um", "uh" and the like off the overlay, with the comma that came with them. It is off by default, in
**Settings → Reading**. The transcript, the history and the exports keep everything that was said.

The words come from a list, which starts with *um*, *uh*, *erm*, *hmm*, *euh* and *heu*. Add your own and
remove any of them, during a session too. **Reset to defaults** brings the first list back.

![Settings, Reading tab: the three caption layouts, each with a drawing and a sentence, Stable reading chosen, then Hide filler words on, with its word list (um, uh, erm, hmm, euh, heu) and an Add a word field.](assets/guides/reading-settings.webp)

- **It compares words and does not know what they mean.** A word on the list goes wherever it stands alone.
  Do not add one that people also use for something else, such as "like", "well" or "so".
- **Whole words only**, in capitals or not: `eh` leaves `ehé` alone. Abbreviations in capitals and words in
  quotation marks stay.
- **One word at a time**, with its hyphen or apostrophe (`mm-hmm`, `y'know`), and no phrases. The list holds
  100 words of up to 40 characters.
- **In Chinese, Japanese and Thai**, which have no spaces between words, a word goes only when it stands
  between spaces or punctuation.

The list is for all your sessions: profiles do not have one of their own. **Reset** in the appearance settings
turns the option off and keeps the list.

Gemini subtitles are word for word, so they have the most of these. Other engines may leave some out by
themselves.

## Original speech under translations

**Settings → Reading → Show the original speech under translations** adds a smaller, dimmer line under each
translated caption, for those who follow the speaker's own language. It takes two lines when there is room, and
one otherwise. It is off by default. Stable reading does without it: two languages moving at their
own pace would be too much to read.

## Two caption languages

With a **Second caption language**, each source has a row for each language, the first above the second, with
the code of the language beside it (`FR`, `EN`). When both sources are on screen, the name of each speaker
stands once beside their two rows, and the space between the speakers is wider than the space
between their languages. The original speech goes under the first language only.

![The overlay with two speakers, each captioned in French and English: the names Remote and Room each stand once beside a rule, with the two languages of that speaker next to it.](assets/guides/two-languages-overlay.webp)

**Snap to bottom** makes room for up to four rows. With a second display, each language can have
[one of its own](#captions-on-a-second-display).

## Captions on a second display

*From 2.7.0.*

For a projector and a second screen, or one screen for each language, turn on **Settings → Captions
→ Captions on a second display**. A second overlay opens along the bottom of a display the first one
is not on. It shows the same captions in the same look and size, and notices, **Hide overlay** and
**Show overlay** apply to both. It is off by default, and switching it off removes it.

- **Languages.** With [two caption languages](#two-caption-languages), **Caption language on each
  display** shows both languages on both displays, or one on each: the first language on the first
  overlay and the second on the other, or the other way round. A display with one language shows no
  language codes. While a source is [continued with
  Whisper](local-whisper.md#when-a-cloud-engine-stops-continue-with-whisper), which writes one
  language, both displays show all there is.
- **Placement.** **Move second overlay**, in Settings and beside the controls of a session, moves and
  resizes it as **Move overlay** does the first. Its place is remembered for each arrangement of displays
  too. The app never puts both on one display; you can, by dragging the second one there. Saved positions
  and meeting profiles are for the first overlay only.
- **A display that goes away.** The second overlay goes with its display and comes back with it. It
  also makes way when the first overlay has to move to the only display left. While no other display
  is free, the settings and the controls say so, and the first overlay shows both languages.

## A notice instead of the captions

During a break, one line of your own can take the place of the captions, such as *Back soon*
([how to show it](usability.md#notice-on-the-overlay)). It is centred, and shrinks until the whole line fits.

## Recent context and the transcript

The overlay is for reading now, not for looking back. It keeps a little of what was said, dimmed, and a taller
overlay shows more of it. That is cleared after the reading pause, and none of it is written to the disk.
The transcript in the window and the files you save have everything, whatever the overlay shows.

*The layouts and the filler words come from suggestions by
[@valentinrabot](https://github.com/valentinrabot) on GitHub
([#77](https://github.com/fmadore/Live-translation/issues/77),
[#79](https://github.com/fmadore/Live-translation/issues/79),
[#80](https://github.com/fmadore/Live-translation/issues/80)).*
