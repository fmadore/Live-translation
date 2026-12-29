# Meeting controls and profiles

What you can prepare before a session and do while it runs: starting and pausing, dictation, a limit on
spending, notices for breaks, profiles, markers and the keyboard. For a whole event, from the day before to
the day after, see [Captioning an event](captioning-an-event.md).

## Session controls

Three buttons stay at the top of the window, however far you scroll:

- **Start** captions the sound you chose.
- **Rehearse** sends a sample talk through the same engine to the same overlay, so that you see both work.
- **Dictate** writes what you say [to the clipboard](#quick-dictation-to-clipboard).

While Start is greyed out, a few words beside it say what it waits for: *Download a model to start*, *Add an
API key to start*, *Choose an application to start*. In the checklist, that step is amber and marked
**Required**. The grey ones, such as the audio test, are worth doing and never hold Start back.

### Engines and keys

A new installation opens on Whisper, with its Base model, and detects the language by itself. **Download Base
(57 MB)**, in the checklist, fetches the model once.

Each engine takes one line, with its name and its price per hour. The app remembers which one you use for
**Subtitles** and which for **Live translation**, and goes back to it when you change from one to the other.

A cloud engine needs a key, which you paste once in the checklist
([where to get one](cloud-engines.md#getting-a-key)). Both engines of Google share a key, and so do both of
OpenAI's. **Remove** asks before it deletes one. Before your first session with a provider, the app asks
whether to send it your audio, and says what Google, with a free key, or Mistral may do with it
([privacy policy](privacy.md#third-party-processing)).

### Quick dictation to clipboard

Click **Dictate**, or press Ctrl+Shift+D (⇧⌘D), and speak. **Stop & copy**, or the same keys, puts the text on
the clipboard, and you paste it where you want it. It uses the engine you chose, so it can also write in
another language what you say in yours.

- **It stays with you.** Nothing shows on the overlay or in Zoom, and nothing goes into the transcript or the
  history. It listens to the microphone, in one language, whatever the session is set for.
- **Cancel** throws the text away and leaves the clipboard as it was.
- **To pause**, press Ctrl+Shift+P (⇧⌘P). **Resume** then stands beside **Stop & copy**.
- **[Hide filler words](caption-layout.md#hide-filler-words)**, when it is on, applies here too.
- **If the microphone fails**, trying again from the message goes on with the same text.
- **If the clipboard refuses the text**, it stays in the window until you copy or dismiss it.
- **If you quit** meanwhile, the app copies the text first.

### A recording instead of live sound

*From 2.7.0.*

**Transcribe a recording…**, under *Where the audio comes from*, turns an audio or video file into a
transcript on your computer. See [Transcribing a recording](recordings.md).

### When you quit

If a session is running, or if there are captions that are neither saved nor in the
[history](transcript-history.md), the app asks what to do before it closes. It asks too when you log out,
restart or shut down: Windows then says that Live Translation is holding it up.

## Both sources: headphones or loudspeakers

**Both** captions the microphone and the sound of the computer together. In a call, you come from the one and
everybody else from the other.

With headphones, this works as it is. On loudspeakers, the microphone hears the call too, and everyone who is
far away is captioned twice. Turn on **Leave out the call heard by the room mic**, under *Where the audio
comes from* or in the **Loudspeakers?** row of the checklist.

A line of the microphone that repeats what the computer has just said is then left out, and what you say
yourself still appears. To compare the two, the app holds finished lines of the microphone back for some
seconds while the call can be heard, and up to about 30 seconds with Whisper. It compares words, so a
microphone that hears the call badly can let a repeat through. With headphones, leave it off.

## Pause

**Pause**, beside Stop, or Ctrl+Shift+P (⇧⌘P), holds the captions, the clock and the transcript until you
click **Resume**. The connection to a cloud engine closes, so nothing is sent or billed. A model on your
computer first finishes what it has heard. The levels keep moving, so you can see that the sound still
arrives.

**Hide overlay** is not a pause. The captions are out of sight, and the engine goes on listening, and billing.

**Stop** ends the session. A model on your computer may need some seconds to finish: wait for it before you
export.

The running cost counts only the time that was sent, for each source, at the price of its engine. Mistral,
Qwen and OpenAI's subtitles also report what they bill, and that replaces the estimate. For the others it
stays an estimate.

### Spending guard for cloud engines

A cloud session that runs on through lunch is billed through lunch. **Settings → App → Cloud spending** has
three limits, all on **Never** until you set them:

- **Pause when nothing has been captioned for** 5, 10, 15 or 30 minutes. The connection closes, and a message
  says why, with **Resume** and a button that puts a notice on the overlay. It never ends the session.
- **Tell me when the estimated cost passes** $1 to $50.
- **Tell me when a session has run for** 1 to 8 hours.

The last two show a message once in a session, and stop nothing. The engines on your computer are free, so
none of this applies to them.

![Cloud spending in Settings, App tab: pause when nothing has been captioned for 15 minutes, and say so when the cost passes $5.00 or the session has run for 2 hours.](assets/guides/spending-guard.webp)

### Notice on the overlay

**Show a notice on the overlay…**, under the overlay controls, puts one line in the place of the captions
during a break. Choose **Captions paused**, **Back soon** or **Short break**, or write your own, up to 80
characters. The ready-made ones are in the language of the captions if that is English, French or German, and
otherwise in the language of the app.

The notice goes by itself with the first caption after a pause, unless you untick **Remove it when captions
resume after a pause**. **Clear notice** removes it at any time, and so does stopping the session. It is not
written in the transcript or sent to Zoom.

![Overlay controls in the running rail: caption size, Move and Hide overlay, saved positions (Projector bottom, Laptop top), Save position, and the Notice on the overlay form with presets and a custom message.](assets/guides/overlay-positions-notice.webp)

## Meeting profiles

A profile keeps a whole setup under a name: one for the seminar room, one for calls. Click **Save current
setup…**, above step 01. From then on, choosing a profile in the list loads it. **Manage profiles** has the
rest: update one with the current setup, rename it, or delete it.

| It keeps | It does not keep |
| --- | --- |
| Subtitles or translation, the engine and the languages | API keys |
| The source of the sound, and its devices | The application to capture: choose it again |
| [Names and terms](names-and-terms.md) | Transcripts and history |
| The look of the captions, their layout and pace | The words that count as filler words |
| The place of the overlay | The place of a [second overlay](caption-layout.md#captions-on-a-second-display) |

Loading a profile starts nothing, and cannot be done while a session or an audio test runs. If one of its
devices is missing, the app takes the default one of the system and says so. Look at the checklist again
afterwards, and at the overlay if the displays have changed: from a display that is gone, it moves to the
main one.

## Two caption languages and original speech

In **Live translation**, **Second caption language** adds another language of the same engine. Both appear
on the overlay and in the transcript, or [one on each of two
displays](caption-layout.md#captions-on-a-second-display). Each language is a translation of its own for
each source, so a second one doubles the cost, and so does a second source. The checklist and the running
session say so with **×2**.

**Settings → Reading → Show the original speech under translations** adds what was said, in small type
([how it looks](caption-layout.md#original-speech-under-translations)). To have it in a file, tick
**Include original speech** when you export.

Whisper translates into English only, so with it there is no second language, and no original to show.

## Settings

The cogwheel opens four tabs, and what you change applies at once:

- **Captions**: the size, the font, the colours, and the place of the overlay.
- **Reading**: the [layout](caption-layout.md), how long captions stay, and filler words.
- **Transcript history**: [keeping sessions](transcript-history.md), and the recovery copy.
- **App**: the language, the theme, the text size, the
  [spending guard](#spending-guard-for-cloud-engines) and the shortcuts.

### Text size

**Settings → App → Text size** sets the text of the window you work in: 90%, 100%, 115%, 130% or 150%. When
the columns no longer fit side by side, they go one above the other. On Windows it comes on top of the text
size of Windows itself, up to 225% in all. The captions have a size of their own, in **Settings →
Captions**. See [Accessibility](accessibility.md#text-size-in-the-app).

## Input status

Under **Audio arriving**, each source has its name, its state and its level:

| State | What it means |
| --- | --- |
| **Receiving captions** | It was captioned a moment ago |
| **Receiving audio** | The sound arrives. If no caption follows within 15 seconds, the app says so: check the provider and the connection |
| **Listening — no recent audio signal** | It is quiet |
| **Reconnecting…** | The connection was lost, and the app is trying again |

The app tells sound from silence, and not speech from other sounds: music counts as audio ([no captions
appear](troubleshooting.md#no-captions-appear)). A screen reader hears about a source only when it stops
with an error or goes 15 seconds without captions.

## Keyboard controls

These work while the window of the app is in front, and not while you type in a field or a dialog is open.
**Settings → App** lists them too.

| Windows and Linux | Mac | What it does |
| --- | --- | --- |
| Ctrl+Shift+Space | ⇧⌘Space | Start or stop |
| Ctrl+Shift+D | ⇧⌘D | Dictate, then stop and copy |
| Ctrl+Shift+P | ⇧⌘P | Pause or resume |
| Ctrl+Shift+O | ⇧⌘O | Show or hide the overlay |
| Ctrl+Shift+Up, Down | ⇧⌘↑, ⇧⌘↓ | Larger or smaller captions |
| Ctrl+Shift+M | ⇧⌘M | Add a marker to the transcript |
| Ctrl+F | ⌘F | Find, on the **Transcript** tab |
| F2 | F2 | Change between your first two pinned languages, before starting |

Up to 2.6.0, F5 and Ctrl+R load the window again, and the transcript on screen is lost: leave them alone while
captions run.

### System-wide Pause and overlay keys

With slides full screen on the same computer, the keys above are out of reach. **Settings → App → Use
shortcuts while other apps are in front**, off by default, adds two that work in any program:

| Windows and Linux | Mac | What it does |
| --- | --- | --- |
| Ctrl+Alt+Shift+P | ⌃⌥⇧P | Pause or resume |
| Ctrl+Alt+Shift+O | ⌃⌥⇧O | Show or hide the overlay |

- **They work only while a session runs or is paused.** The rest of the time, other programs can have them.
- **None of them starts or stops a session**: a key pressed by accident must not start one that is billed, or
  end a transcript.
- **If another program already has one of them**, Settings says which, and the other still works. On a Mac the
  system does not always say so.
- **With the Polish keyboard**, and others where AltGr+Shift+P or O writes a letter, that letter cannot be
  typed while a session runs with these keys on.
- **On Windows, up to 2.6.0**, showing the overlay takes the keyboard from the slides: click them once, or the
  next press of the clicker does nothing.

### The two keys on Linux with Wayland

There, only the desktop knows of a key pressed in another program. From the version after 2.7.0 the app
asks it to pass these two on. Up to 2.7.0, most desktops pass them on only from programs that run under X11.

- **On KDE Plasma 6, and on GNOME 48 or later,** the desktop asks whether the app may have the keys, and
  lets you choose others. Turn the option on before the audience is there. It asks once, then keeps the keys
  for the app while it is open, between sessions too, when they do nothing. If you say no, the option goes
  off again.
- **To change them later,** use the desktop's settings: **System Settings → Keyboard → Shortcuts** on KDE
  Plasma, **Settings → Apps → Live Translation** on GNOME.
- **On other desktops, and often with the AppImage,** the app cannot have keys of its own, and the option
  shows two commands instead. In the desktop's keyboard settings, add a shortcut for each. On GNOME that is
  **Settings → Keyboard → View and Customize Shortcuts → Custom Shortcuts**.

The two commands are `live-translation --toggle-pause` and `live-translation --toggle-overlay`. They work on
every Linux desktop while the app is open, under X11 too and with the option off, for a foot pedal or a
box of buttons as well as for a key.

## Markers and find in the transcript

**Add marker**, above the transcript, or Ctrl+Shift+M (⇧⌘M), notes where a talk or a question begins. Type its
title or the name of the speaker and press Enter, or leave it empty for a number (**Section 2**). It becomes
a heading in the transcript, with the time, and in the [files you save](transcript-export.md#markers),
except SRT. It never shows on the overlay or in Zoom.

**Find**, or Ctrl+F (⌘F), on the **Transcript** tab, searches the captions, the markers, and the original
speech if it is shown. Enter goes to the next match, and Shift+Enter to the one before. Capitals do not
matter and accents do: *café* finds *CAFÉ*, and not *cafe*. While it is open, new captions do not move the
text.