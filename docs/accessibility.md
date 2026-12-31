# Accessibility

What the app offers if you work with the keyboard, a screen reader, larger text or a contrast theme,
and how to set captions that a whole room can read.

## With the keyboard

Tab reaches every control, and a ring shows where you are. The actions of a meeting have shortcuts:
start and stop, pause, show or hide the overlay, caption size, marker and find
([the list](usability.md#keyboard-controls)). Pause and the overlay can also have one that works
[while another app is in front](usability.md#system-wide-pause-and-overlay-keys).

- When Start turns into Stop, or back, the focus goes with it.
- In a dialog, Tab stays inside, Escape closes it, and the focus returns to where it was. A question
  that could cost you something, such as removing a key, opens on the safe answer.
- **The overlay** can be placed without a mouse: press **Move overlay** and keyboard focus moves to
  it. The arrow keys then move it by one pixel, or by ten with Shift; `+` and `-` change the
  caption size, Enter leaves it there and Escape puts it back, returning focus to the main window.
  Its width and height need the mouse, but **Snap to bottom** gives it a good strip, and
  [saved positions](caption-layout.md#placing-the-overlay) bring it back with one press.
- With voice control, a button answers to the words printed on it.

## With a screen reader

- Each part of the window has a heading, and so has each
  [marker](usability.md#markers-and-find-in-the-transcript) in a transcript: with Narrator, `H` goes from
  one heading to the next, and so from one talk to the next.
- The app speaks when something changes: a session that starts, pauses or ends, a source that stops or
  has had no captions for 15 seconds, a saved transcript, a finished model download. It does not read
  the captions as they arrive, because it would talk over the speaker; they are on the **Live** and
  **Transcript** tabs.
- Captions carry their own language, so a screen reader that has a voice for it can use it.

Automated tests check the names, the headings and what is announced. A full walk with Narrator,
VoiceOver or Orca in the installed app has not been recorded yet. If something is read wrongly, or
not at all, please [report it](troubleshooting.md#report-a-problem): it counts as a bug.

## Larger text

### Text size in the app

**Settings → App → Text size** goes from 90% to 150%. On Windows, the app also follows the system's own
size (Settings → Accessibility → Text size), at once and without a restart, and the two are multiplied,
up to 225%. On macOS and Linux the app cannot see such a setting, so its own is the only one. When the
two columns no longer fit side by side, they become one that scrolls.

Neither changes the captions on the overlay: they are sized for the room, under **Settings →
Captions**.

## Contrast, colours and motion

- **Settings → App → Theme** is light, dark, or whatever the system uses. In both, every text has a
  contrast of at least 4.5:1 with what is behind it.
- With a Windows contrast theme, the app's window takes the colours of the theme. The overlay keeps its
  own, because the audience is not looking at your settings.
- If your system is set to show less motion, the app stops its animations.

## Captions the audience can read

- **Settings → Captions** sets the typeface, the size, the colours and the backing behind the text. The
  line under the colours gives the lowest contrast over a bright and a dark slide, and says when a part
  of the caption is too faint. The presets above them have a set for a *Large
  room* and one for *High contrast*.
- Look at the captions from the back of the room, over your brightest and your darkest slide.
- [Stable reading](caption-layout.md#stable-reading) keeps lines where they are, for people who read
  along; **Steadier** updates change less often.
- Arabic, Hebrew, Persian, Urdu and Sindhi run from right to left.
- To a screen reader, captions on a shared screen are only a picture. In a Zoom meeting,
  [send them to Zoom as well](zoom-captions.md): each participant then has them as text, in the size
  they chose. Elsewhere, [share the transcript](transcript-export.md) afterwards.

What the code guarantees, what the tests check and what is tried by hand before a release is in
[accessibility checks](accessibility-checks.md).
