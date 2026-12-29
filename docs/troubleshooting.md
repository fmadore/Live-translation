# Troubleshooting

What to do when captions do not come, come late or come twice, when a source stops, and when the
overlay is not where you want it.

What the app says is in italics here, and what you click is in bold. A message often ends with more
words in brackets: they are the answer of the system or of the provider, and they usually say exactly
what is wrong. Keep them if you [report a problem](#report-a-problem).

## The app does not install or start

- **Windows says that it protected your PC**, or refuses a `.msix` file: see
  [the installer from GitHub](installing.md#the-installer-from-github).
- *Live Translation & Subtitles needs the Microsoft Edge WebView2 Runtime*: install it from
  [Microsoft's page](https://developer.microsoft.com/microsoft-edge/webview2/), then start the app
  again.
- **The app does not start on Ubuntu 26.10**, up to 2.7.0: the `.deb` does not bring a library that
  this system no longer has by itself. Add it with `sudo apt install libssl3t64`.
- **The AppImage does nothing on Linux:** make it executable (`chmod +x`), and check that the
  distribution has glibc 2.35 or later (`ldd --version`). If a terminal says that it needs FUSE, start
  it with `--appimage-extract-and-run`.

## Start is greyed out

The words beside it say what it is waiting for.

| The app says | What to do |
| --- | --- |
| *Add an API key to start* | Paste a key for the engine you chose, or choose one that runs on your computer. |
| *The saved key could not be read* | The system's own store did not answer: see [keys](#the-saved-key-cannot-be-read). |
| *Download a model to start* | Click the download button in the checklist. It needs a connection this once. |
| *Model downloading…* | Wait. If it does not move, see [the model does not download](#the-model-does-not-download). |
| *Choose a model that translates* | Large v3 Turbo and the Cohere models only write what is said. Choose **Small** to translate into English. |
| *Choose another engine to start* | This processor cannot run the engines on your computer. The cloud engines and the built-in demo still work. |
| *Choose another caption language* | The engine you chose does not offer this language. Choose another engine or another language. |
| *Choose an application to start* | The sound comes from **One application**, and none is chosen. Open it, then choose it in the list. On Linux, it has to be playing something when you refresh the list. |
| *The demo is not ready* | Start the app again. If it still says so, [report it](#report-a-problem). |

## No captions appear

While a session runs, **Audio arriving** has a line for each source. What it says tells you where the
problem is. **Test audio**, before you start, checks the sound without sending anything.

### No sound arrives

*Listening — no recent audio signal*

- **Room mic:** check that it is the right microphone, and that it is not muted on the device itself or
  in the system's sound settings.
- **System audio:** the app listens to one output. If the call plays in your headset, choose the headset
  under **System audio output**. Something has to be playing: a call where everybody is muted is
  silent.
- **One application:** choose the application that plays the sound, not another window of the same
  call. On a Mac, Safari's sound cannot be captured by itself: choose **All audio on the selected
  output**. On Linux, check that the application is not muted in the desktop's volume mixer.

### Only silence arrives

*Sound is playing, but only silence arrives*

On a Mac, this is what a refused permission looks like. Allow the app under **System Settings → Privacy
& Security → Screen & System Audio Recording**, then start again
([what macOS asks](installing.md#what-macos-asks)).

### Sound arrives, but no words

*Audio is arriving, but no captions have arrived for 15 seconds*

- Nobody is speaking, and the sound is music or noise: nothing is wrong.
- The spoken language you chose is not the one being spoken. Choose the right one, or **Detect
  automatically**.
- The provider or the connection is slow. If it goes on, continue
  [with an engine on your computer](#the-connection-drops).
- An engine on your computer is behind: see [captions come late](#captions-come-late).

### Captions are in the window, but not on the screen

See [the overlay](#the-overlay).

## A source stops

When a device disappears, the app tries for about six seconds to open it again. After that it stops
this source and says why. The other source goes on, and the transcript is kept. The banner has a
button to try again with the same device and, if you had chosen another one, one to use the system's
default device. On Windows and macOS, **Open system settings** opens the page where that failure is
put right.

| The app says | What to do |
| --- | --- |
| *The microphone stopped sending audio* | Check the cable or the Bluetooth link, then retry. |
| *Microphone capture failed* | Let the app use the microphone: on Windows, **Settings → Privacy & security → Microphone**, with the switch for desktop apps on; on a Mac, **System Settings → Privacy & Security → Microphone**. On Linux, check that it is connected and not muted. |
| *No microphone is connected* | Connect one, or choose **System audio**. |
| *System audio capture failed* | Check that the output exists and works, under **System audio output**. On a Mac, check the [permission](installing.md#what-macos-asks). On Linux, PulseAudio or PipeWire has to be running. |
| *The application being captioned has closed* | Open it, choose it again in the list, then start. The app never captures another one in its place. |
| *The output being captioned was disconnected or turned off* | Choose another output, then start. |

**On Linux, up to version 2.6.0,** system audio stops by itself after about three minutes, and other
programs can lose their sound until you close the app. Restarting the app gives another three
minutes. And on a computer without a microphone, a headset or a webcam plugged in during a session
can take the place of system audio, so that its microphone is captioned: plug it in before you start.
2.7.0 corrects both.

## A cloud engine does not work

### The provider refuses the key

*The provider rejected the connection — check the API key and model access*

Check that the key is the one of this provider and that you copied all of it. If it is, the account is
usually the reason:

- **The words in brackets speak of a quota, of billing or of credit:** the account has none left, or no
  means of payment. Add some on the provider's site.
- **They speak of the model:** this account may not use it yet.
- **DeepL** needs a paid API plan. Free keys, which end in `:fx`, are refused when you save them.
- **Qwen** needs a key created in the Singapore region
  ([setting it up](qwen-livetranslate.md#if-the-key-is-refused)).

*The API key was not saved* means that what you pasted holds a space or a character that no key has.
Copy it again.

### The connection drops

*The connection dropped; reconnecting*

The app keeps trying by itself. After 30 seconds, or at once when the provider ends the session, a
banner offers to
[continue with an engine on your computer](local-whisper.md#when-a-cloud-engine-stops-continue-with-whisper),
in the same transcript. That needs a model you have already downloaded, so download one before an
event. It is not offered while two caption languages are on.

### It never connects from work or from a university

Captions go straight to the provider. The app does not use a proxy for them, even one that you set in
the system: on a network that lets programs out only through a proxy, no cloud engine connects. Use
an engine on your computer or another network, or ask for these addresses to be opened, on port
443:

| Engine | Address |
| --- | --- |
| Gemini | `generativelanguage.googleapis.com` |
| OpenAI | `api.openai.com` |
| Mistral | `api.mistral.ai` |
| DeepL | `api.deepl.com` |
| Qwen | `dashscope-intl.aliyuncs.com` |

### The saved key cannot be read

*Windows Credential Manager refused the request*, or the same about the Keychain or the keyring.

- **Windows:** sign out and in again.
- **macOS:** unlock the “login” keychain in Keychain Access.
- **Linux:** GNOME Keyring or KWallet has to be running and unlocked.

Then click **Try again**. The key is still there: the app does not replace one that it could not read.

### The session paused by itself, or costs more than you expected

*Paused: nothing was captioned for … minutes* is the
[spending guard](usability.md#spending-guard-for-cloud-engines) that you turned on, under **Settings → App →
Cloud spending**. **Resume** goes on.

A provider bills each stream of its own: a second caption language doubles the cost, and so do two
sources. **Pause** and **Stop** end the bill; hiding the overlay does not.

## Captions made on your computer

### Captions come late

*Audio waiting to be processed*

The computer does not keep up with the speech. No word is lost: the app catches up in the pauses, and
after **Stop** it finishes what is waiting, so let it. To be faster next time:

- click **Test this computer**, under the model (from 2.7.0): it names the
  [best of your models that keeps up](local-whisper.md#test-this-computer);
- choose a smaller model: **Base** or **Tiny**, or **Cohere Nano** when it knows your language, which
  is much faster on the processor than Whisper models as accurate;
- keep **Use the graphics processor** on;
- turn off **Show words as they are spoken**, under the model: finished captions then have the processor
  to themselves;
- plug the laptop in, and close what else is working hard.

### The words are wrong

- Choose the spoken language instead of **Detect automatically**, above all for short sentences.
- Choose a larger model. Tiny and Base also translate poorly: choose **Small** for that.
- Add the speakers' names and the terms of the day to [names and terms](names-and-terms.md).
- Bring the microphone nearer to the speaker, or caption the call itself with **System audio** instead of
  what the room hears of it.

Over noise or music, Whisper can write words that nobody said. The app removes most of them. Up to
2.7.0, more of them get through if you have chosen the spoken language, often "Thank you." or "you".

### The model does not download

- *There is not enough free disk space to download this model*: it needs its own size and 256 MB more.
- **It stops halfway:** click download again. It goes on from where it stopped.
- **Your network needs a proxy:** a download uses the one that is set by hand in Windows or macOS, or in
  `HTTPS_PROXY`. A proxy that a script chooses (PAC) is not used. The models come from
  `huggingface.co`.

### Whisper does not use the graphics processor

*The graphics processor could not be used, so Whisper decodes on the processor*

The session goes on, only slower. What the graphics processor reported is under the message, and a
newer driver can solve it. PCs with a Snapdragon always use the processor, and so do the Cohere
models.

## The overlay

### The captions are not on the screen

- **They are hidden:** click **Show overlay**, or press `Ctrl+Shift+O` (`⇧⌘O` on a Mac).
- **They are on another display:** click **Move overlay**, then **Snap to bottom**.
- **They have already gone:** a finished caption stays four seconds. To keep it longer, change *Keep
  finished captions (seconds)* under **Settings → Reading**.
- **A notice is in their place:** click **Clear notice**.
- **A game fills the screen:** set the game to windowed or borderless. In exclusive full screen it
  covers every other window.

### People who see your shared screen do not see them

Share the whole screen, not one window: the overlay is a window of its own. In Zoom, you can also send
the captions to [Zoom's own caption bar](zoom-captions.md).

### They are smaller than you chose

*the overlay is too shallow*

The app draws them smaller rather than leave a line out. Click **Move overlay**, then **Snap to bottom**,
or pull its edge to make it taller.

### Their rows are cut through

On Linux and on a Mac, up to 2.6.0, *Stable reading* shows half rows once a session has run for some
minutes. Choose *Fit window* instead.

### Clicks go through it

They are meant to, so that you can go on working in what is under it. **Move overlay** makes it a
window that you can drag and resize, until you click **Done**.

### Clicks do not go through it

On Linux with Wayland, up to 2.7.0, the captions take the clicks meant for what is under them.
[Start the app under XWayland](#the-overlay-stays-behind-other-windows), where they do not.

On KDE Plasma 5 they still do, over programs that do not run under X11 themselves, where the system's
XWayland is older than 24.1, as in Debian 12 and Ubuntu 24.04. Sign in to **Plasma (X11)** instead; no
click is lost there.

### The slides no longer turn after the captions are shown again

On Windows, up to 2.6.0, captions that come back after **Hide overlay** also take the keyboard, so the
arrow keys and the clicker no longer reach the slides. Click the slides once.

### The overlay stays behind other windows

On Linux with Wayland, the desktop decides which window is in front: GNOME ignores what the app asks,
and KDE Plasma puts slides in full screen in front of the captions. From the version after 2.7.0, the app
runs under XWayland there, and the captions stay in front. Up to 2.7.0, start it that way yourself,
`GDK_BACKEND=x11 live-translation` (with the path of the AppImage in place of `live-translation`, if
you use that), or sign in to an X11 session.
The [keys that work while other apps are in front](usability.md#system-wide-pause-and-overlay-keys)
need X11 too.

## Every line is captioned twice

With **Both**, the room's microphone also hears the call from the loudspeakers. Turn on **Leave out
the call heard by the room mic**, or use
[headphones in place of loudspeakers](usability.md#both-sources-headphones-or-loudspeakers).

## Captions do not reach Zoom

The app says whether Zoom is waiting, refused the link or cannot be reached:
[what each one means](zoom-captions.md#what-the-status-means). Each meeting has its own link, and
each attendee has to turn captions on in Zoom.

## The transcript

- *The transcript could not be written*: the folder is full or refuses new files, or the file is open in
  another program. Choose another place. The lines are still in the app.
- *Recovery copy failing* or *History not saving*: the disk is full, or the app's folder is blocked. The
  session goes on; save a file yourself with **Save as…**.
- **SRT and WebVTT cannot be chosen:** this transcript came back from an old recovery copy, which has no
  times. Save it as text or Markdown.
- **The app closed before you saved:** it offers the transcript when it next starts, if **Keep a local
  recovery copy while captioning** was on. If **Automatically save sessions locally** was on, the session
  is in the history. Both are under **Settings → Transcript history**, and both are off until you turn them
  on.

## A shortcut does nothing

The shortcuts work while the app's own window is in front, and not while you type in a field. Two of them
can also work [while other apps are in front](usability.md#system-wide-pause-and-overlay-keys). If
**Settings → App** says that it could not register one, another app already uses this combination; the
shortcuts in the window still work.

On Linux with Wayland, the desktop [has to give the app these two](usability.md#the-two-keys-on-linux-with-wayland),
or run a command for them. Up to 2.7.0 they often do nothing there while another program is in front.

## Report a problem

[Open a report on GitHub](https://github.com/fmadore/Live-translation/issues/new/choose). It asks for the
version, the system, the source and the engine, and for the exact words of the message.

- **Your version:** on Windows, **Settings → Apps → Installed apps**; on a Mac, **About Live Translation** in
  the app's menu; on Linux, `apt show live-translation` or `rpm -q live-translation`.
- **The problem log**, on Windows only and from 2.7.0, is a small text file:
  `%LOCALAPPDATA%\io.github.fmadore.live-translation\logs\live-translation.log`
  ([elsewhere for the Store copy](privacy.md#windows)). It holds no captions and no keys. It can name your
  audio devices and your Windows user name, so read it before you attach it.

Never put an API key or a Zoom caption link in a report.
