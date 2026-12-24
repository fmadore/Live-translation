# Caption layout

Control how captions fit your screen, where the overlay opens across monitors, how fast lines
update and which filler words are hidden on screen.

*Inspired by [issue #77](https://github.com/fmadore/Live-translation/issues/77), with thanks to
@valentinrabot for the responsive-layout suggestion.*

**Settings → Reading → Caption layout** shows the three layouts side by side, each drawn as it
sets its lines.

## Fit window

**Fit window** is the default layout, and Settings stays
accessible while a session runs. Making the overlay wider fits more words per line; making it
taller reveals more recent context. Font size stays fixed, captions stay bottom-aligned with
margins, and the newest words always take priority when space tightens.

Click **Move overlay** to reposition or resize the strip, then **Lock into place** to return to
the audience view; move mode displays positioning handles instead of live captions, and the locked
overlay stays click-through. **Snap to bottom** resets the strip to roughly two
lines per visible source (160 logical pixels high at the default font size). Drag the edges taller
for extra reading context — resizing reveals stored history rather than inventing new text.

At launch, the overlay reopens where you last placed it, remembered separately for up to eight
display arrangements (for instance, on the projector whenever it is plugged in, and on the laptop
screen when it is not). The same applies mid-session: unplugging a projector moves an overlay that
was on it back onto a connected display (resizing if needed), and reconnecting the projector
returns it to its remembered spot — all without interrupting captioning. Unseen display setups open
with your most recent placement constrained to the active work area, and first launch puts the
overlay in a strip along the bottom of the primary display, as **Snap to bottom** would. A Windows display-scaling change counts as a distinct arrangement.

For operators who switch between displays or room layouts mid-event (for instance, projector bottom
and laptop top), **Save position…** under the overlay controls in the live rail and **Settings →
Captions** stores up to six named placements. Clicking any saved position moves the overlay
immediately without entering move mode or reloading a meeting profile; saving again under the same
name updates it.

![Saved overlay positions (Projector bottom, Laptop top), Save position, and the Notice on the overlay controls in the running rail.](assets/guides/overlay-positions-notice.webp)

When both sources have visible captions, system audio sits above the microphone with origin labels
and shares the available height; a single visible source uses the full strip without a label. If
the strip is too shallow for one line per row at your chosen font size (for example, four rows in
a 160 px strip), the overlay tightens row spacing (from 18 px to 6 px between single rows), shrinks rows down to 20 px,
hides the original-speech line if needed to protect the translation, and finally scales down to
12 px rather than dropping a row. When this happens, a notice under **Caption size** in the live
rail tells you the actual drawn size and points to **Move overlay** and **Snap to bottom**.

## Compact

Choose **Compact** to keep the line width limited. **Line width** appears only in this mode.
The default is 30 characters (`30ch`), adjustable from 20 to 60 characters (`20ch` to `60ch`);
the character budget remains proportional to this width. A smaller window can further
limit the text that fits.

Switching layouts keeps the chosen font, colours and compact width. The layout preference
is kept after a relaunch and is shared by the settings panel and live rail. **Reset**, in the
appearance settings, restores Fit window and the other appearance defaults; it does not move the
overlay.

## Stable reading

Choose **Stable reading** for a teleprompter-style display ([issue #79](https://github.com/fmadore/Live-translation/issues/79)).
Text is left-aligned and anchored to the top of each source's allocated area. New words wrap
naturally. Once the area fills, the viewport advances one complete rendered line at a time;
there is no continuous centring, animated scrolling, or moving caret. Earlier turns keep the
same colour, so finishing a turn does not appear to move the reading point.

This mode keeps the session's caption context in memory, including during pauses. When the session
ends, its last lines stay for the reading pause below, then clear. The oldest lines are dropped once
they are far out of view, without moving those on the screen. The two sources remain independent and
share the window. Resizing, changing fonts, adding a second source, or provider corrections can still
reflow text.
The backing is even across the reading area, so top-aligned text is readable over light content.

![Stable reading on the overlay over a light slide: three lines of English captions, aligned on the left, on an even dark backing.](assets/guides/stable-reading-overlay.webp)

## Hide filler words

**Hide filler words** is off by default ([issue #80](https://github.com/fmadore/Live-translation/issues/80)).
It removes listed words from the overlay and repairs the clause punctuation around them: only
the removed word and its adjacent commas, semicolons or colons go, so other punctuation and
spacing (including French spacing before `?` and `!`) stay as the provider returned them. The
built-in list is the hesitation tokens `um`, `uh`, `erm`, `hmm`, `euh` and `heu`. Substrings,
all-capital abbreviations, quoted words (including French « spaced » guillemets) and unfinished
streamed tokens are preserved. This is a conservative text filter, not semantic speech
analysis.

Translation mode filters the translated text shown to the audience; subtitle mode filters the
same-language text. The operator transcript, saved history, recovery copy and exports keep the
original text, and no provider setting or extra request is involved. In Stable reading, each
turn is cleaned once as it joins the retained context, so a mid-session change to the option
or the list applies to the live turn and new captions without re-wrapping lines already read;
Fit window and Compact apply it to the text on screen at once.

### The word list

While the option is on, **Settings → Reading** shows the active list under it
([issue #85](https://github.com/fmadore/Live-translation/issues/85)). Operators can remove any
word, including the built-in ones, add words one at a time, and use **Reset to defaults**. Each
change reaches the overlay at once, without restarting the session.

![Settings, Reading tab: the three caption layouts, each with a drawing and a sentence, Stable reading chosen, then Hide filler words on, with its word list (um, uh, erm, hmm, euh, heu) and an Add a word field.](assets/guides/reading-settings.webp)

- **Whole words only.** A listed word matches only between spaces or punctuation, in any
  script and without regard to case; `eh` never matches inside `ehé`. It is removed wherever it
  stands on its own, whatever it means there, which is why the interface warns against
  ambiguous words such as “like”, “well” or “so”.
- **One word per entry.** Entries are trimmed, and blank entries and duplicates (ignoring case)
  are rejected. Letters, marks and digits may be joined by hyphens or apostrophes (`mm-hmm`,
  `y'know`); either apostrophe or hyphen form in the captions matches. Phrases, patterns and
  per-language lists are not supported. The list holds up to 100 words of up to 40 characters.
- **Languages written without spaces.** In Chinese, Japanese and Thai captions a listed word is
  removed only when it stands alone between spaces or punctuation.
- **An empty list hides nothing.** **Reset to defaults** brings the built-in words back.

The option and the list are kept after a relaunch and stay in step with the live controls. The
list is not part of the appearance: resetting the appearance switches the option off but keeps
the list, and meeting profiles do not store it.

## Original speech under translations

Settings → Reading → **Show the original speech under translations** adds a smaller (0.6×),
dimmed line under each translated caption, for people following the speaker's own language: two lines
when the row has room for them, and one otherwise. It is left out of Stable reading —
a second, separately scrolling language under one flowing paragraph would be two things to read
at once — and subtitles have no separate original to show. Snap to bottom makes room for one
line of it per row. Off by default.

## A notice instead of the captions

During a break the operator can show one line on the overlay in place of the captions
([meeting controls](usability.md#notice-on-the-overlay)). It is set like a finished caption, centred,
and shrinks, down to 12 px, until the whole line fits the strip. A notice is never cut with an
ellipsis like a caption: it is short and read whole.

## Two caption languages

With a second caption language (Step 04, translation only), each source gets a row per
language, the first above the second, in the order remote-first, room-second. Each row is
labelled with its language code — `FR`, `EN` — since a language's name would crowd the caption
at projector distance. When both sources are on screen, each speaker's two rows are held
together: the source name appears once, centred on the pair beside a thin rule, and the space
between the two speakers is wider than the space between one speaker's languages. All the captions
centre on the same line, whatever the width of the labels beside them. The original speech, when
shown, goes under the first language only: the second comes from the same speech. Snap to bottom
sizes the strip for up to four rows. With a second display, each language can have
[its own](#captions-on-a-second-display).

![The overlay with two speakers, each captioned in French and English: the names Remote and Room each stand once beside a rule, with the two languages of that speaker next to it.](assets/guides/two-languages-overlay.webp)

## Captions on a second display

*From the version after 2.6.0.*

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
- **Placement.** **Move second overlay**, in Settings and in the live rail, moves and resizes it with
  the same handles, buttons and keys as the first. Where you lock it is remembered for each display
  arrangement, separately from the first overlay. The app never puts both on one display; you can, by
  dragging the second one there. Saved positions and meeting profiles are for the first overlay only.
- **A display that goes away.** The second overlay goes with its display and comes back with it. It
  also makes way when the first overlay has to move to the only display left. While no other display
  is free, the settings and the live rail say so, and the first overlay shows both languages.

## Recent context and the transcript

Fit window keeps a limited recent history in memory for each source. Completed text is
dimmed ahead of the current turn. Growing the window can reveal more of that history;
shrinking it removes older words from the audience view first. Very long unbroken tokens can be
shortened so their newest characters still fit.

In Fit window and Compact, captions clear after the [reading pause](#reading-pace-and-preview),
and clearing also removes that source's reading context. This is a live-caption view, not a
scrolling transcript viewer. The full operator transcript and exported files are unaffected by
overlay trimming or expiry, and this history is never written to disk.

## Reading pace and preview

Fit window and Compact keep finished captions for a configurable **2–30 seconds** (default
4 seconds). This is a per-source reading pause after its latest completed caption, not a
minimum display time that delays new speech. Unfinished, stalled text still expires after
3 seconds. Stable reading keeps its session-long context, bounded as described above, and
gives the last lines of a session the same pause.

**Immediate** is the default. **Steadier** presents the most recent interim hypothesis
every 450 ms per source, without waiting indefinitely for silence. Final text and turn
transitions flush promptly; Steadier can still revise words already displayed. This setting only
changes presentation: it does not buffer audio, delay transcription storage or add requests.

**Settings → Captions** keeps presets and the appearance preview visible, with sample text at
the selected font size over bright and dark slides. Standard, Large room and High contrast
presets change appearance. Reset also restores the default reading pace and hold time and
switches the filler filter off; the word list keeps its own reset. The real overlay may have
different dimensions, so finish placement on the presentation display.

Gemini subtitles are requested
[word for word](gemini-live-api.md#gemini-transcribe-live-1) (`VERBATIM`), fillers included,
so the local filler filter hides them on the overlay while keeping the raw transcript intact. Raw
text means the provider's returned text, not a guaranteed verbatim record of speech.
