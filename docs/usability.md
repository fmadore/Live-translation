# Meeting controls and profiles

Run a live session smoothly from start to finish: caption a call on loudspeakers once, pause
during breaks, guard cloud spending, save reusable room profiles, display two caption languages, drop transcript markers and control the
overlay from the keyboard.

## Session controls

Start and Stop sit in the bar at the top of the window, staying visible while
either column scrolls — including in the single-column layout at narrow widths or enlarged text
sizes. Rehearse and Dictate sit beside Start; setup, live captions and the transcript stay below.

Start, Rehearse, Dictate and their shortcuts share one rule: nothing starts while another start,
stop or profile load is in progress, while the selected caption language is unsupported by the
engine, or before the engine is ready (API key saved, Whisper model installed or demo selected).
Start also requires a chosen application to be running; Rehearse plays the bundled sample instead,
Dictate always captures the microphone directly, and the built-in demo has neither rehearsal nor
dictation.

While Start is disabled, a few words beside it say what it is waiting for: *Download a model to
start*, *Add an API key to start*, *Choose an application to start*. In the pre-flight checklist
the same step is amber and marked **Required**. Testing the audio and placing the overlay are
optional, so they stay grey until done and never hold Start back.

### Quick dictation to clipboard

**Dictate** (beside Rehearse, or `Ctrl+Shift+D` / `⇧⌘D`) turns your existing local (Whisper or
Cohere Transcribe 2) or cloud engine into a quick voice-to-clipboard note, including translating
what you speak into another language when Translation mode is selected.

- **Microphone only, single language.** Dictation always opens your chosen microphone in one
  language, even if your meeting setup captures system audio, an application or two caption
  languages.
- **Private and isolated.** While dictating, captions are routed to the operator window alone:
  nothing appears on the presentation overlay, nothing is sent to Zoom, and any meeting transcript,
  crash-recovery spool or saved history stays untouched.
- **Stop & copy, or Cancel.** Clicking **Stop & copy** (or pressing `Ctrl+Shift+D` / `⇧⌘D` again)
  waits for the engine to finish draining your final words, joins them into plain text (honouring
  your **Hide filler words** setting when enabled) and writes the result directly to the system
  clipboard so you can paste it anywhere with `Ctrl+V` / `⌘V` — even if you already switched to
  another window while Whisper finished decoding. Clicking **Cancel** discards the dictation
  without touching your clipboard, and does not wait for Whisper to work through what it was
  behind on.
- **Pausing.** A dictation has no Pause button, but `Ctrl+Shift+P` / `⇧⌘P` pauses and resumes it,
  and the [spending guard](#spending-guard-for-cloud-engines) pauses one that has gone silent.
  While it is paused, **Resume** stands beside **Stop & copy**.
- **If something interrupts it.** When the microphone fails, retrying from the message carries on
  the same dictation with the words you already said. Text the clipboard refuses stays in the window
  until you copy or dismiss it: if you dictate again meanwhile, the panel says that it still waits,
  and it comes back once you dismiss the newer text. Quitting the app while you dictate copies the
  text first; if the clipboard refuses it, the window stays open with the text on screen, and
  quitting again goes ahead. The same goes for signing out, restarting or shutting down: with
  dictated text, a running session, or captions that are neither saved nor in the
  [history](transcript-history.md), Windows says that Live Translation is holding it up, and the app
  asks what to do.
- **Store-safe by design.** Dictation writes only plain text to the system clipboard; it never
  simulates keystrokes, hooks the keyboard or requests macOS Accessibility permissions.

### A recording instead of live sound

*From the version after 2.6.0.*

**Transcribe a recording…**, under *Where the audio comes from*, turns an audio or video file into a
transcript on your computer, whatever engine is chosen for live captions. Nothing is captured
meanwhile, and nothing is shown on the overlay or sent to Zoom. See
[Transcribing a recording](recordings.md).

A cloud engine's API key is pasted once, in its row of the pre-flight checklist, and kept in
Windows Credential Manager (the Keychain on a Mac, or the desktop's keyring on Linux), never in a profile, export or log. **Remove**
beside a saved key asks first: *Remove the … key?* names the engine and where the key is stored,
**Keep key** has the focus and Escape keeps it, so a stray click does not cost a key you would have
to fetch again from the provider. Both Gemini engines share one key, and so do both OpenAI engines.
Before the first session with a provider, the app asks whether to send it your audio, and says what
Google (with a free key) or Mistral may do with it beyond the captions; the
[privacy policy](privacy.md#third-party-processing) has the details.

Fresh installations open on Whisper with Base and automatic language detection. The pre-flight
checklist's **Local transcription** row includes a direct download button showing the model's size
(**Download Base (57 MB)**) with progress and Cancel. Switching modes
restores the engine you last used in that mode (`setup.lastEngines` in local storage); without one,
Subtitles defaults to Whisper (or the built-in demo on unsupported processors) and Live
translation defaults to Gemini. Switching modes keeps your audio source without starting capture
or downloading anything, and existing setups carry across upgrades.

In the engine step each engine takes one line, its name and hourly rate, and the chosen one shows its
model and notes. A limit that decides the choice stays in view: DeepL needs a paid plan, and Whisper
translates into English only. Pointing at another engine shows its model.

## Both sources: headphones or loudspeakers

With **Both** sources, the app captions the room microphone and the computer's sound together:
in a Teams or Zoom call, your own voice comes from the microphone and the other participants
from the system audio. With headphones, the call goes to your ears only, and each person is
captioned once.

On loudspeakers, the microphone also hears the call. The remote speaker is then captioned twice:
once from the system audio, and once from the microphone, as if you had said the same thing.
To prevent this, turn on **Leave out the call heard by the room mic** under the Both tile in
*Where the audio comes from*. Since the app cannot tell headphones from loudspeakers, the
pre-flight checklist also shows a **Loudspeakers?** row under Both, whose **Leave out the call**
button switches the same setting on or off.

With it on, a microphone line whose words repeat what the system audio captioned at the same
moment is left out. Nothing is lost: that line is already on screen from the system audio, and
what you say yourself still appears, since the call does not send your voice back through the
system audio. While the call is sounding, finished microphone lines reach the transcript a few
seconds later (up to about 30 seconds with local Whisper), because each waits to be compared
with the system audio. The comparison is made on the words, so a microphone that hears the call
badly, in a noisy room or at a low volume, can still let a copy through. With headphones, leave
the setting off.

## Pause

**Pause** (beside Stop, or Ctrl+Shift+P) holds the session, clock and transcript together during a
break. Cloud connections close cleanly after flushing their final turn, so no audio is streamed or
billed until you click **Resume**. The running cost estimate counts only streamed time per source,
at each engine's own rate: ended streams stop ticking, and a source switched to offline Whisper
costs nothing from that point on
([local Whisper](local-whisper.md#when-a-cloud-engine-stops-continue-with-whisper)). Mistral
subtitles, OpenAI subtitles and Qwen also report what they bill, which replaces the estimate for
the time each report covers; for the other engines the figure stays an estimate. With
**Whisper**, Pause stops new audio from entering recognition or temporary storage while any queued
speech finishes decoding. The built-in demo pauses between scripted lines.

Under **Audio arriving**, each source has one entry: its name, what it is doing (*Receiving
captions*, *Paused*, *Reconnecting*) and its level.

Audio capture and level meters stay live while paused. **Hide overlay** only hides captions on
screen without pausing capture or cloud billing. Normal Stop lets Whisper finish its backlog; wait
for completion before exporting a full transcript.

### Spending guard for cloud engines

Leaving a cloud session running over lunch bills every open stream. **Settings → App → Cloud
spending** offers three optional guards, each set to **Never** until you enable it:

- **Pause when nothing has been captioned for** 5, 10, 15 or 30 minutes. If no interim or final
  caption arrives from any source during that window, the app pauses the session cleanly so cloud
  connections close and billing stops until you click **Resume**. Time spent connecting or
  reconnecting does not count. A banner above the stage explains why, with **Resume** and, outside
  a dictation, a shortcut to show a break notice on the overlay; resuming by any means clears it.
  It never stops the session or alters the transcript.
- **Tell me when the estimated cost passes** $1–$50, and **when a session has run for** 1–8
  hours: shows a dismissible notice above the stage once per session without stopping captions.

The guard watches cloud engines only: the engines on your computer and the demo are free.

![Settings, App tab: Minimize to tray, Cloud spending with idle pause and cost or duration warnings, and keyboard shortcuts.](assets/guides/spending-guard.webp)

### Notice on the overlay

**Show a notice on the overlay…** (under the overlay controls in the running rail) replaces
captions with a single centred line during a break. Preset phrases (**Captions paused**, **Back
soon**, **Short break**) display immediately in the caption language when supported (English,
French or German) and in the interface language otherwise, or you can type any custom message up
to 80 characters and click **Show notice**. Click **Clear notice** to restore captions. With
**Remove it when captions resume after a pause** on (the default), the first caption after a pause
clears the notice automatically. Notices shown while speech is still running (for instance over a
video clip) stay until cleared; stopping the session always clears them.

A long notice is drawn smaller to fit a shallow strip. It is never saved to the transcript, sent to
Zoom or stored on disk.

![Overlay controls in the running rail: caption size, Move and Hide overlay, saved positions (Projector bottom, Laptop top), Save position, and the Notice on the overlay form with presets and a custom message.](assets/guides/overlay-positions-notice.webp)

## Meeting profiles

Above step 01, click **Save current setup…** to save your first profile. Once at least one profile
exists, the profile picker loads any saved profile directly when selected; click **Manage
profiles** beside it to open the full list, where each profile offers **Load profile** and a menu
for **Update with current setup**, **Rename** or confirmed deletion. Each save creates a named
snapshot, kept on this computer.

A profile holds the output mode, the engine, the caption language, the audio source and its devices,
the caption appearance, reading pace and hold time, whether filler words are hidden, and where the
overlay is. It does not hold API keys, transcripts, rehearsal, the
[second overlay](caption-layout.md#captions-on-a-second-display) or which application was captured.
Loading one starts nothing, and leaves the history and recovery switches as they are.

A profile cannot be loaded during a session, an audio test or another change of the setup. When one of
its devices is not there, the app uses the system's default device and says so. An application to
capture has to be selected again. Go through the pre-flight checklist once more after loading, and look
where the overlay is after a change of displays or scaling: on a display that is gone, it moves to the
main one. The place a profile gives the overlay is also where it opens at the next start
([caption layout](caption-layout.md#fit-window)).

## Reading and saved sessions

### Two caption languages and original speech

In **Live translation**, choose your first target in the language step, then use **Second
caption language** for an additional target supported by the same engine. The two targets
must differ. Choose no second language to return to a single output. Both captions appear
in the overlay and transcript, or
[one on each of two displays](caption-layout.md#captions-on-a-second-display); exports preserve each
line's language. Each target opens a
separate provider session for each audio source, so adding a target increases cloud usage.
The pre-flight cost row and the running rail both mark the rate **×2 sources** and
**×2 languages** where each applies.

In **Settings → Reading**, **Show the original speech under translations** adds a smaller
source-text line when the provider supplies one. It works in Fit window and Compact, not
Stable reading. This display choice is separate from **Include original speech** in the
export controls. Neither option creates missing source text. Local Whisper translates into
English only (with no second caption language and no separate original-speech line), and
Whisper subtitles transcribe in the spoken language.

### Settings and history

Settings has **Captions**, **Reading**, **Transcript history** and **App** tabs. **App** also
holds the interface language, the theme, the window's [text size](#text-size) and the
[spending guard](#spending-guard-for-cloud-engines).
Use the Left and Right arrows, Home or End to change tab, and Tab to reach what is in it.
Changes apply immediately; close with the corner button or Escape. Until a session has been
saved, **Transcript history** shows only its opt-ins and one sentence; the search, the date and
language filters and the session reader appear with the first saved session.

See [caption layout](caption-layout.md#reading-pace-and-preview) for the adjustable reading pause,
Steadier updates and presets. See [transcript history](transcript-history.md#titles-and-search)
for session titles, full-text search and inclusive date and language filters.

### Text size

**Settings → App → Text size** makes the operator window's text larger or smaller: 90%, 100%
(the default), 115%, 130% or 150%. On Windows it applies on top of Windows' own text size
(Settings → Accessibility → Text size), so 100% is the window exactly as Windows sizes it and
130% with Windows at 150% draws it at 195%; the window never goes past 225%. On macOS and Linux
it is the only text size setting the window has. The layout grows and shrinks with the text, and the two
columns stack into one when they no longer fit. The choice applies at once and is kept for the
next start. It does not change the caption overlay, whose captions keep their own size under
**Settings → Captions**. See [accessibility](accessibility.md#text-size-in-the-app).

## Input status

The running rail describes each active source independently. Connection, reconnection and error
states come first. A source that was captioned a moment ago says **Receiving captions**, and one whose
sound arrives says **Receiving audio**. When sound has arrived for 15 seconds without a caption, the app
suggests checking the provider or the connection. A quiet one says **Listening — no recent audio
signal**. The app tells sound from silence, not speech from other sounds: music counts as audio
([no captions appear](troubleshooting.md#no-captions-appear)).
A screen reader hears a source only when it stops with an error or goes 15 seconds without
captions, not on every change of label.

## Keyboard controls

These shortcuts work while the app's window is in front, and not while you type in a field or a dialog
is open. They cannot control the app while another application is in front; two of
them have a twin that can, once you turn it on ([below](#system-wide-pause-and-overlay-keys)).

| Shortcut | Action |
| --- | --- |
| Ctrl+Shift+Space | Start / stop; follows the same rule as Start, and says why when an unsupported language or a missing application stops it |
| Ctrl+Shift+D | Quick dictation to clipboard / stop and copy |
| Ctrl+Shift+P | Pause / resume a running session |
| Ctrl+Shift+O | Show / hide the overlay |
| Ctrl+Shift+Up / Down | Increase / decrease caption size |
| F2 | Swap the first two favourite caption languages while stopped |
| Ctrl+Shift+M | Add a marker to the transcript while captioning |
| Ctrl+F | Find in the transcript, on the stage's Transcript tab |

Shortcut help lives in **Settings → App**. Start and Stop show their shortcut inside the button. Existing overlay
move-mode keys are unchanged. On a Mac each Ctrl is ⌘ (⇧⌘M, ⌘F). Outside the
Transcript tab Ctrl+F does nothing. The browser keys of the webview are off: F5 and Ctrl+R do
not reload the window, which would lose the transcript on screen during a session. (Up to 2.6.0 they
do: leave them alone while captions run.)

### System-wide Pause and overlay keys

A presenter running slides full screen on the same computer cannot reach the window's
shortcuts without switching to it. **Settings → App → Use shortcuts while other apps are in
front** (off by default) adds two system-wide keys:

| Shortcut | macOS | Action |
| --- | --- | --- |
| Ctrl+Alt+Shift+P | ⌃⌥⇧P | Pause / resume captions |
| Ctrl+Alt+Shift+O | ⌃⌥⇧O | Show / hide the overlay |

- **No Start or Stop key.** A stray press must not start a billable session or end a meeting's
  transcript.
- **Held only while a session is running or paused.** An idle app holds no system-wide key,
  so another application can have the combination; the keys are released on Stop, when the
  switch goes off and when the app quits.
- **The same action as the window's key, button and tray entry**, under the same conditions: Pause works
  only while a session runs. Holding the keys down acts once.
- **Why these keys.** The window's own P and O, with Alt (Option) added, and Control rather
  than Command on a Mac. Ctrl+Shift+P opens a private browser window and ⇧⌘P is taken in many Mac
  apps; PowerPoint, Keynote, Zoom, Teams and the browsers leave Ctrl+Alt+Shift and ⌃⌥⇧ alone.
  Ctrl+Alt is AltGr on some keyboard layouts: where AltGr+Shift+P or O types a character (the
  Polish layout's Ó, for one), it cannot be typed while a session runs with the switch on.
  The keys are fixed in this version.
- **When another app has the combination**, nothing else is affected: the other key still
  works, the window's own shortcuts still work, and Settings says which combination
  could not be registered. On a Mac the system may accept a combination
  another app also uses, so a clash is not always reported there.
- **The slides keep the keyboard.** On Windows, up to 2.6.0, showing the overlay takes it from them:
  click the slides once, or the next press of the clicker does nothing.

## Markers and find in the transcript

**Add marker**, in the transcript's toolbar while a session runs (or Ctrl+Shift+M), opens a
one-line field under the toolbar: type a talk's start or a speaker's name (up to 80
characters) and press Enter, or leave it blank for a numbered section break (**Section 2**).
Escape puts the field away; either way focus goes back to where it was. The marker is placed at
the session's time, between the paragraphs on either side of it; it is drawn as a heading in
the log, so a screen reader can move from one talk to the next, and a status says it was added.
Markers make the transcript unsaved, are written into Word, plain text, Markdown and WebVTT exports (see
[transcript export](transcript-export.md#markers)), and are kept in the recovery copy and the
session history when those are on, even before the first caption. SubRip omits markers. They are never shown on the overlay or sent to Zoom.

**Find** (or Ctrl+F), on the stage's **Transcript** tab, opens a field over the log with the
match count (**2 of 7**), previous and next (Enter, Shift+Enter) and close (Escape, which hands
focus back to where it was). Capitals do not matter, accents do: *café* finds *CAFÉ*, not *cafe*.
Captions, the original speech when it is shown, and marker titles are searched. What is still being
spoken is found once its line is finished. Past a thousand matches only the current one is
highlighted, though all are counted. While find is
open, new captions do not move the log, so the current match stays where it is being read.
