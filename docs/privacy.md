# Privacy Policy — Live Translation & Subtitles

**Effective date:** 29 December 2026 (from the version after 2.7.0, the Linux app can also listen to a
[single application](#audio), as those for Windows and macOS do, and on a Wayland desktop it asks the
desktop for its two [optional system-wide shortcuts](#optional-system-wide-shortcuts). What the app sends
and keeps has not changed)

Previous version: 27 December 2026 (from 2.7.0, a session in the
[optional history](#optional-transcript-history) also says which spoken language you chose for its
subtitles, the app remembers whether offline words are shown as they are spoken and how many
processor threads *Test this computer* found best, and on Windows ARM64 laptops with a Qualcomm
Hexagon NPU the Microsoft Store package includes `whisper-npu` with ONNX Runtime (telemetry turned
off) and downloads Qualcomm AI Hub's precompiled Whisper NPU models when you download Tiny, Base or
Small. All recognition stays on your computer)

Previous version: 25 December 2026 (from 2.7.0, the Mac App Store version no longer keeps the folder
of your last export: the save dialog of macOS remembers it instead)

Previous version: 24 December 2026 (a visit to [the website](#the-website) now reaches nobody but
GitHub, which hosts it: its home page no longer loads badges from Microsoft and Apple, nor asks
GitHub for the latest release. The app is unchanged)

Previous version: 23 December 2026 (from 2.7.0, the installed Windows app keeps a
small log of its own problems on your computer, described under
[Problem log](#problem-log-windows); it is never sent, and holds no captions, audio or keys. The app
can also transcribe an audio or video file you choose, which it reads on your computer and sends to
nobody ([Audio](#audio)), and it sends DeepL the id of a glossary you choose in your account there.
This version also says what Google and Mistral may do with the audio they receive, under
[Third-party processing](#third-party-processing), and what a visit to [the website](#the-website)
sends)

Previous version: 22 December 2026 (this version describes the app more completely; what it sends
and keeps has not changed. It now says that Gemini subtitles also receive your chosen spoken
language and that Dictate copies your dictated text to the clipboard, lists more of the saved
preferences, and counts the Mac App Store build's request for the tip prices among those the app
makes on its own)

Previous version: 21 December 2026 (the Mac App Store build adds an optional tip jar of three
consumable in-app purchases handled by Apple through StoreKit 2; the app receives no payment
details, stores no purchase history and unlocks no extra features)

## What this app is

Live Translation & Subtitles is a desktop application for Windows, macOS and Linux,
with three modes of operation:

- local multilingual speech transcription using Whisper or Cohere Transcribe on your computer,
  or translation into English using Whisper, of live sound or of an audio or video file you choose;
- optional cloud captioning or translation through a provider you choose and configure: Google
  Gemini, OpenAI, Mistral, DeepL or Alibaba Cloud (Qwen LiveTranslate); and
- a scripted demonstration of the caption display, overlay, timer, level meter, transcript and
  export workflow.

With any of these, you can optionally share one caption language with a Zoom meeting's built-in
caption bar, as described under [Optional captions in Zoom](#optional-captions-in-zoom).

The built-in demonstration is clearly labelled as a demonstration. It does not capture or
recognise speech.

## Audio

The built-in demonstration never opens a microphone or system-audio device. Its simulated level
data and English/French caption scripts are bundled inside the application and stay on your
device.

When a live provider is selected, the app captures only the audio source you choose: a microphone,
the computer's system audio, or both. With a cloud provider, audio is processed in memory and
streamed directly to that provider for the duration of the session; nothing is written to disk.
System capture can listen to all audio on an output device or to a single application (its child
processes on Windows, or its helper processes on macOS and Linux). Single-app capture includes that
application's notifications and may include multiple browser tabs. On macOS, system audio uses a
Core Audio process tap, which macOS grants only after you allow *System Audio Recording*; it
captures sound only, never screen content. Application titles and process identities stay local to
select the source and are never sent to a speech provider.

With **local transcription** (Whisper or Cohere Transcribe), audio is processed on your computer
and is never uploaded. Pending audio
is buffered in a temporary file so a slower recogniser can catch up without dropping speech. This
file stays local, is not a saved recording, and is deleted automatically when its handle closes,
including when the app exits. It is neither an encrypted archive nor a recoverable recording.
Stopping a session finishes any remaining audio; discarding the backlog, or closing the app before
it finishes, keeps captions already produced but leaves the transcript incomplete. Pausing
excludes new audio from recognition and temporary storage while keeping input meters active.

**A recording you choose to transcribe** is read on your computer by Whisper or Cohere Transcribe and
is never uploaded, whatever engine you use for live captions. You pick the file in your system's own
dialog, and the app opens that file alone: it reads it while it transcribes, and neither copies nor
changes it. The part waiting to be transcribed passes through the temporary file described above.
Nothing is captured from a microphone or from the computer's sound meanwhile. The transcript is
treated as any other. With session history on, the name of the file becomes the title of its entry;
nothing else about the file is kept.

If a cloud source stops mid-session, you can continue it offline on your computer (with Whisper
or Cohere Transcribe); from that point on, that source's audio stays on your computer.

On Windows and Linux, Whisper can run in `whisper-vulkan`, a bundled helper that uses your graphics
processor. On Windows ARM64 laptops with a Qualcomm Hexagon NPU, the Microsoft Store package also
includes `whisper-npu` and its local ONNX Runtime and Qualcomm QNN runtime libraries; ONNX
Runtime's telemetry is disabled both in the environment (`ORT_DISABLE_TELEMETRY=1`) and through its
API before any session is created. Audio reaches either helper only through local memory, never over
a network, and neither keeps anything once the session ends. Cohere Transcribe runs in
`transcribe-helper`, another bundled helper, on every system, in the same way: audio reaches it
through local memory only, and it keeps nothing once the session ends. The speech-detection model
that skips silence before either — and marks natural speech pauses locally for Gemini subtitles —
is bundled with the app and is never downloaded.

Whisper and Cohere model files download only when you click their **Download** button. Downloads contact
Hugging Face and its file-delivery infrastructure (Whisper's from the `ggerganov/whisper.cpp`
repository, Cohere's from `handy-computer`'s), and on Snapdragon laptops with a Hexagon NPU,
downloads of Whisper Tiny, Base and Small also fetch Qualcomm AI Hub's precompiled NPU archives
from Qualcomm's public Amazon S3 bucket (`qaihub-public-assets.s3.us-west-2.amazonaws.com`). Those
hosts receive ordinary network request details such as your IP address, with no captured audio,
captions or API keys. If a proxy server is configured in Windows Settings, macOS network settings,
or `HTTPS_PROXY`/`HTTP_PROXY`, downloads go through it and the proxy sees the same request details.
While downloading, files are saved under `.part` names in the models folder; if the download is
interrupted or cancelled, the partial file is kept locally so the next download can resume where it
left off, and is deleted if checksum verification fails or once the verified model is installed into
place. The app verifies each model's size and SHA-256 checksum (including the four unpacked NPU
model files) before installation and before use. Models stay in the application's local-data
`whisper-models` folder until you remove them. Once a model is installed, local transcription and
translation need no internet connection.

## Captions and transcripts

Caption text is held in memory while the app runs, and the full session is kept intact: the
transcript is never truncated or discarded behind your back. A transcript is written to disk only
when you explicitly save it, or if you turn on the optional recovery copy or session history
described below. Saved transcripts are never uploaded automatically. Markers you add to the
transcript (such as a talk's start or a speaker's name) are stored and exported with it; break
notices shown on the overlay stay in memory only.

The overlay keeps a bounded amount of recent reading context in memory so a taller window can show
more lines. Stable reading drops the oldest hidden lines once its buffer fills. Text cleared from
the overlay by resizing or its idle timeout stays in the full session transcript. Layout choices
create no extra disk history or network requests.

Clicking **Copy** in the live transcript or a saved session puts the selected text on your system
clipboard as plain text. **Dictate** does the same with your dictated text when you choose
**Stop & copy**, or if you quit while dictating; dictated text is kept in memory only and is not added
to the transcript, the history or the recovery copy. Other apps can then read the clipboard. If clipboard history or cross-device sync is
enabled in Windows Settings, Windows keeps or syncs it like any copied text; on macOS, Universal
Clipboard may offer it to your nearby Apple devices. The app writes to the clipboard but never
reads from it.

Closing the app with unsaved captions asks whether to save or discard them first. Signing out,
restarting or shutting down the computer with unsaved captions asks too, on Windows and macOS. With
session history on, the app does not ask once every caption is in the history, where it stays.

## Optional local recovery copy

Recovery is **off by default**. If you turn on *Keep a local recovery copy while captioning*, the
app periodically saves finalised caption lines from the current session to a single file in its
local application-data folder:

`%LOCALAPPDATA%\io.github.fmadore.live-translation\recovery\transcript.json` (on Windows; the
Microsoft Store copy [has a folder of its own](#windows), and so have [macOS](#macos) and
[Linux](#linux))

- It stores only finalised caption text and any transcript markers (text and timestamp), including
  markers added before the first caption. It never stores audio, API keys, provider identities or
  device names.
- It is never uploaded, transmitted or shared; the developer operates no service that could receive
  it.
- Only one file exists, with no history: each write replaces the previous one.
- It is deleted automatically as soon as you save the transcript, clear the log, transcribe a
  recording in its place, answer the unsaved-transcript prompt, close the app with every caption in
  the session history, turn recovery off, or restore or decline it at the next launch.
- After a clean exit, no recovery file remains. It appears at startup only after a crash or power
  cut, when the app asks whether to restore or delete it. If only the app's window is reloaded while
  a session or a recording goes on, its lines are put back without asking.

You can delete the file manually at any time without affecting the app.

## Optional transcript history

History is **off by default**. Turning on *Automatically save sessions locally* progressively saves
finalised raw caption lines from that point onward, one file per session, under:

`%LOCALAPPDATA%\io.github.fmadore.live-translation\history\<session-id>.json` (on Windows; the
Microsoft Store copy [has a folder of its own](#windows), and so have [macOS](#macos) and
[Linux](#linux))

Each file stores its optional title (for a recording, the name of its file until you change it),
start time, duration through the last save, output mode, its languages (the spoken one only if it
was chosen), raw translated and source text with cue timing, and any transcript markers
(text and timestamp). A session containing only markers is also saved. Auto-detected source
languages are marked as such rather than guessed. No audio, credentials, application identity or
device name is saved.

History remains after you export, clear the active transcript, close the app or turn history off.
Turning history off stops future saves; delete unwanted sessions permanently (with confirmation)
inside Transcript history. Files are local, unencrypted, never uploaded automatically and never
expire on their own. An interrupted session stays readable up to its last completed save. Clearing
the recovery copy does not affect history.

*Hide filler words* is an optional overlay display filter. Its word list is edited by you and
stored only on this device. Raw text in the transcript, history, recovery copy and exports stays
untouched, and the filter makes no network requests.

## Problem log (Windows)

When something goes wrong, the installed Windows app writes a line about it to a small text file in
its local application-data folder, so that you have something to look at, or to attach to a bug
report if you choose to:

`%LOCALAPPDATA%\io.github.fmadore.live-translation\logs\live-translation.log` (the Microsoft Store
copy [has a folder of its own](#windows))

- It holds the app's own warnings and errors with their time: for example a lost connection and what
  the provider answered, a microphone that stopped, or where in its code the app crashed. A line can
  name an audio device or a file on your computer, whose path may include your Windows user name.
- It never holds captions, transcripts, dictated text, audio, API keys or Zoom caption links.
- It is never uploaded or sent by the app; nobody receives it unless you send it yourself.
- Nothing is written while all goes well. The file is limited to 512 KB; when it is full, one earlier
  file (`live-translation.previous.log`) is kept beside it and older lines are gone.

You can delete both files at any time without affecting the app. The macOS and Linux versions keep
no such file.

## Optional captions in Zoom

Sharing captions with Zoom is **off until you start it** for a meeting. Once you paste the caption
link (API token) copied by the meeting's host and start sharing, the app sends finished caption
text in your chosen language and from your chosen sources directly to Zoom, which displays it to
attendees. This includes captions generated locally on your computer (by Whisper or Cohere
Transcribe): once sharing is active, their text leaves your computer, though the audio never does. No audio, API key, device name or transcript
file is sent, and nothing passes through a developer server. Because captions reflect what was
said, they may contain names or other personal information, visible to anyone in the meeting who
turns captions on. **Send test caption** sends one fixed sentence in the interface language ("Test
caption from Live Translation." in English). Sharing stops when you click **Stop sharing** or quit
the app, and stays active across Stop and Start of caption sessions until then.

The caption link stays in memory only until the app quits, so you can stop and restart sharing
without pasting it again. It is never saved in preferences, meeting profiles, history, the recovery
copy or logs. Zoom receives ordinary network request details, such as your IP address, with each
caption. How Zoom handles those captions, including whether they enter a meeting transcript or
recording, is governed by Zoom's terms and the host's settings.

## New-version check (copies installed from GitHub)

Microsoft Store and Mac App Store builds update automatically and never run this check or display
any setting for it, nor do the MSIX test packages attached to GitHub releases. Copies installed
directly from GitHub (the Windows installer or MSI, the Mac disk image, or the Linux `.deb`,
`.rpm` or AppImage) can optionally check for newer releases.

- **Off until you turn it on.** From the second launch, the start screen asks once: *Check for new
  versions? This asks GitHub once a day.*, with **Turn on** and **No thanks**. Nothing is sent
  until you click **Turn on** or enable *Check for new versions* under Settings → App → Updates,
  where you can also turn it off.
- **What is sent.** One standard HTTPS request to GitHub's API (`api.github.com`) for the
  repository's latest release, with no account or key. Its User-Agent header names only the app
  and version (for example `LiveTranslation/1.14.0`). No user, device or installation identifier
  is sent, and no audio, captions, transcripts, settings or keys leave your device. GitHub
  receives ordinary network request details such as your IP address; if a system proxy is set, the
  request uses it.
- **When.** At most once a day, a few seconds after launch and never during a session. Failed
  checks (offline, refused or rate-limited) are silent and retry the next day.
- **What is shown.** When a newer release exists, *Version X.Y.Z is available* appears on the
  start screen and under Settings → App, with **Release notes** (opening GitHub in your default
  browser) and **Not now** (hiding the notice until a newer version arrives). The app never
  downloads or installs updates itself.
- **What is kept.** Your choice, the launch count until you answer, the last check time, the
  newest version seen and any dismissed version are stored locally in `update-check.json` inside
  the app's local application-data folder
  (`%LOCALAPPDATA%\io.github.fmadore.live-translation\` on Windows,
  `~/Library/Application Support/io.github.fmadore.live-translation/` on macOS,
  `~/.local/share/io.github.fmadore.live-translation/` on Linux). It is never uploaded.

The developer receives nothing from this check: the request goes straight to GitHub.

## API keys

Local transcription (Whisper and Cohere Transcribe) and the built-in demonstration need no API
key. Optional provider keys are stored in
Windows Credential Manager, the macOS Keychain or, on Linux, the desktop's keyring (the Secret
Service: GNOME Keyring or KWallet), and read only by the native application core.
Each key is sent solely to the provider that issued it to authenticate live sessions. The
developer never receives, copies, proxies or stores your keys.

## Preferences stored on the device

The app stores ordinary interface preferences locally on your device:

- **Setup and engines:** the last mode, the last engine used in each, the local model, whether
  it uses the graphics processor and shows words as they are spoken, how many processor threads it is
  best given (once you have tested the computer), the spoken language, audio source and devices, whether the
  room microphone's echo is left out, caption languages and favourites, names and terms entered for Mistral, Gemini subtitles and translation,
  OpenAI subtitles, Qwen and local Whisper, and which cloud providers you have agreed to send audio to.
- **Overlay and reading:** overlay position and size for up to eight display arrangements
  (recorded as display positions, resolutions and scaling so it reopens in the same spot), up to
  six named saved overlay positions, whether a second display has captions too, in which language and
  where, caption size, typeface and colours, layout (Fit window, Compact or Stable reading), compact line width, caption hold time and
  update pace, filler-word cleanup and its word list, and whether a break notice clears itself
  when captions resume (the notice text itself is never stored).
- **Session and app behaviour:** the interface language, theme and text size, cloud spending-guard choices,
  whether history or crash recovery is enabled, the state of
  [the new-version check](#new-version-check-copies-installed-from-github) on GitHub installs, whether a
  running session opens on Live or Transcript, whether closing the window keeps the app in the notification
  area (or macOS menu bar), whether system-wide shortcuts are enabled, the format of the last export and its
  folder (in the Mac App Store version, macOS remembers the folder instead), and whether system capture
  listens to an output device or a single application.

Selected application process identities are never saved (choose the application again after
relaunch), and Zoom caption links are never stored. Named meeting profiles save your setup
(including names and terms), audio device identifiers, appearance and overlay rectangle in local
webview storage; they contain no API keys, audio, caption text, application process identities or
rehearsal mode, and stay until you delete them in Meeting profiles.

Raw transcripts preserve the text returned by the provider. Gemini Transcribe returns a
word-for-word transcript, hesitations included; the local overlay filter hides them on screen
without changing the transcript.

## Running in the notification area or the menu bar

The app never starts with your computer and does not run as a background service. It appears in
the Windows notification area (or macOS menu bar) only while running. Closing the window quits the
app unless you turn on *Keep running in the tray when I close this window* (*in the menu bar* on
macOS). When that option is on, the app tells you the first time the window is hidden, and
quitting from the icon stops any active capture before exiting.

## Optional system-wide shortcuts

Settings → App → *Use shortcuts while other apps are in front* is off by default. When enabled,
and only while a session is running or paused, the app registers two fixed combinations with the
operating system: Ctrl+Alt+Shift+P (pause or resume) and Ctrl+Alt+Shift+O (show or hide the
overlay), or ⌃⌥⇧P and ⌃⌥⇧O on macOS. It uses the system's own hot-key API (`RegisterHotKey` on
Windows, `RegisterEventHotKey` on macOS, a key grab on the X11 display on Linux), not a keyboard
hook or event tap. The app is notified
only when one of those two combinations is pressed (and released on Windows); it never sees other
keystrokes, what you type or which app is in front, and nothing is recorded or sent anywhere. Both
shortcuts are released when the session stops, when the option is turned off or when the app
quits. macOS requests no Accessibility or Input Monitoring permission for this.

On a Linux desktop that uses Wayland, the desktop holds the two shortcuts for the app, where it can (KDE
Plasma 6, GNOME 48 or later). The app gives it its name, the two combinations and what each does, in the
interface's language. The desktop asks you, remembers your answer and the keys you choose in its own
settings, and tells the app when one of the two is pressed or changed, and about no other key. It holds them
until the option is turned off or the app quits; outside a session the app ignores them. Other desktops
can run a command for a key of yours, `live-translation --toggle-pause` or `--toggle-overlay`, which tells
the open app to do just that. All of this stays on your computer.

## Support link and Mac App Store tip jar

Outside the Mac App Store (Windows, Linux and the macOS disk image), Settings → App and the foot of
the start screen include an optional *Buy me a coffee* link to `https://buymeacoffee.com/fmadore`.
Clicking it opens that fixed address in your default browser: the app sends no information about
you, your device or your usage, and contacts no payment service itself. Anything you enter on that
site is governed by the [Buy Me a Coffee privacy policy](https://buymeacoffee.com/privacy-policy).

In the Mac App Store build, the external link is omitted (in line with App Review Guideline 3.1.1)
and replaced, when no session is running, by an optional **tip jar** of three consumable in-app
purchases (*Small tip*, *Medium tip* and *Large tip*) processed entirely by Apple through StoreKit
2. When the Mac App Store build starts, it asks Apple's App Store for those three products'
localised prices and finishes any previously interrupted tip transactions on the device. If you
choose to leave a tip, Apple handles authentication, billing, tax and purchase records under
[Apple's privacy policy](https://www.apple.com/legal/privacy/). The app receives no payment
details, keeps no purchase history, sends no transaction or receipt data to the developer or any
third party, and hides the tip jar if the App Store is unreachable or payments are restricted.

On every platform, supporting development is entirely optional, unlocks no extra features and
changes nothing in the app. Cloud provider charges remain separate.

## Windows

Where this policy names the folder `%LOCALAPPDATA%\io.github.fmadore.live-translation`, that is the
one of a copy installed from GitHub. Its installer's uninstaller offers to delete the folder; the
MSI's leaves it, and you can delete it yourself.

Windows gives the Microsoft Store copy a private folder instead, and deletes it when you uninstall
the app:

`%LOCALAPPDATA%\Packages\49346FMadore.LiveTranslationSubtitles_6yxybgjxsxtpc\LocalCache\Local\io.github.fmadore.live-translation`

If a copy from GitHub was on the same PC before, the Store copy goes on using the files it left where
they are, and puts new ones in its own folder. API keys are in Windows Credential Manager either
way, and stay there after you uninstall the app: click **Remove** beside each saved key first.

## macOS

On macOS, the app requests Microphone and System Audio Recording permissions the first time a
session needs them; either can be revoked in System Settings → Privacy & Security. Its data folder
(Whisper models, optional history and recovery copy) lives at
`~/Library/Application Support/io.github.fmadore.live-translation`, or inside the sandbox
container (`~/Library/Containers/io.github.fmadore.live-translation`) for the Mac App Store build.
On first launch of the Mac App Store version, macOS migrates any existing disk-image data folder
into that container. Distribution through Apple (notarisation, App Store and TestFlight) involves
Apple receiving the app package from the developer, never any user data; App Store downloads are
governed by Apple's privacy policy.

## Linux

The Linux version is published as `.deb`, `.rpm` and AppImage packages on the project's
GitHub releases page. It records the microphone or an output's monitor through the desktop's
PulseAudio or PipeWire sound server, which asks for no permission. API keys are kept in the
desktop's keyring through the Secret Service, and the data folder (Whisper models, optional
history and recovery copy) lives at `~/.local/share/io.github.fmadore.live-translation`. The tray
icon goes through the desktop's status-icon service (AppIndicator). Nothing else differs from the
sections above.

## What the developer collects

The developer operates no server, relay, account system, telemetry, advertising, analytics or
crash-reporting service for this app, and receives no audio, captions, transcripts, API keys,
payment details, purchase history, device identifiers or usage data. Apart from the
speech providers, Zoom meetings and model downloads (Hugging Face and, on Snapdragon laptops with a
Hexagon NPU, Qualcomm AI Hub's public S3 bucket) you choose, the app makes two
kinds of request on its own: the optional daily version check to GitHub, on copies installed from
GitHub, and, in the Mac App Store build, the request to Apple's App Store at launch for the tip
prices.

## The website

This policy and the guides are at <https://live-translation.frederickmadore.com/>, on GitHub Pages,
and GitHub logs the IP address of everyone who opens a page there, for security. The pages load
nothing from anyone else: their pictures, fonts and script come from the website itself.

The website sets no cookies and has no accounts, forms or analytics. The developer sees GitHub's
totals of downloads and of visits to the code repository, which name nobody.

## Third-party processing

Starting a cloud session streams audio directly to the provider you chose under your own account
and terms. Before your first session or rehearsal with each provider, the app asks for
confirmation: it names the provider, explains that captured audio goes there under your own
account, API key and terms, says what Google or Mistral may do with it beyond the captions, and
gives the address of this policy. Nothing is sent unless you agree, and your answer is remembered
locally for that provider. Deleting a provider's API key stops all traffic to it.

Two providers may use what they receive for more than your captions (their pages read on 23 December
2026):

- **Google, with a free Gemini key.** A key is free when its Google Cloud project has no active
  billing account. Under [Google's terms](https://aistudio.google.com/docs/terms), Google then uses
  what you send and what it returns to improve its products, and human reviewers may read and
  annotate it, after it has been separated from your Google account and key. The terms ask you not
  to send sensitive, confidential or personal information this way. With a key from a project with
  billing, and with any key in the European Economic Area, Switzerland and the United Kingdom, Google
  does not use it to improve its products; it keeps it for a limited time, to detect abuse and for
  disclosures the law requires.
- **Mistral.** Mistral may use what you send and what it returns to improve its services, and on its
  free plan to train its models. You can refuse at any time: in Mistral's Admin panel, open
  **Privacy** and turn off **Anonymous improvement data**
  ([Mistral's instructions](https://help.mistral.ai/en/articles/455207-can-i-opt-out-of-my-input-or-output-data-being-used-for-training)).

With Mistral, Gemini or OpenAI subtitles, and with Gemini translation, any names and terms you
entered are sent to that provider at session start alongside the audio to guide spelling: the
whole list (up to 1,000 entries) to Gemini subtitles, and the first 100 to Gemini translation
(via `systemInstruction`), Mistral and OpenAI subtitles. Enter only names you are comfortable
sharing with that provider. Importing the list from a file or exporting it to one happens on your
computer; the file is not sent anywhere. With Gemini, OpenAI and Mistral subtitles, your chosen
spoken language (if set) is sent too; OpenAI subtitles use the same API key as OpenAI translation. Local Whisper uses names and terms on
your computer alone; Cohere Transcribe does not use them. Qwen LiveTranslate receives the first
100 entries too (below); OpenAI and DeepL translation do not.

With **DeepL** (translation only), audio from your chosen sources and the target caption language
are streamed to DeepL SE (Cologne, Germany) while the session runs, and DeepL returns the source
transcript and translation. Your DeepL key stays in Windows Credential Manager, the macOS
Keychain or your Linux desktop's keyring and goes only to DeepL. DeepL Voice requires a paid DeepL API plan; the app refuses
free-plan keys without sending audio. When you open **Glossary and spoken terms** in the setup, the
app asks DeepL, with your key, for those in your account, and reads their names and languages, not
their entries. The one you choose is saved with your setup by its name and DeepL's id for it, and
each session sends DeepL that id.

With **Qwen LiveTranslate** (translation only), audio from your chosen sources, the target caption
language and any names and terms you entered are streamed to Alibaba Cloud Model Studio in the
Singapore region (`dashscope-intl.aliyuncs.com`) under your own API key, and Alibaba Cloud returns
the source transcript and text translation. Your API key stays in Windows Credential Manager,
the macOS Keychain or your Linux desktop's keyring and goes only to Alibaba Cloud.

Each provider's own terms and privacy policy apply:

- [Google Privacy Policy](https://policies.google.com/privacy)
- [OpenAI Privacy Policy](https://openai.com/policies/privacy-policy/)
- [Mistral AI Privacy Policy](https://mistral.ai/terms/#privacy-policy)
- [DeepL Privacy Policy](https://www.deepl.com/privacy)
- [Alibaba Cloud Privacy Policy](https://www.alibabacloud.com/help/en/legal/latest/alibaba-cloud-international-website-privacy-policy)

The built-in demonstration and local transcription (Whisper and Cohere Transcribe, subtitles and
English translation alike) contact none of these services. Captions shared with Zoom are governed by the
[Zoom Privacy Statement](https://www.zoom.com/en/trust/privacy/privacy-statement/) and the meeting
host's settings. Model downloads are covered by the
[Hugging Face privacy policy](https://huggingface.co/privacy) and, for precompiled Snapdragon NPU
models, by the [Qualcomm Privacy Policy](https://www.qualcomm.com/site/privacy) and Amazon Web
Services hosting terms. GitHub version checks, and visits to the website, are covered by the
[GitHub General Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

## Children

The app is not directed to children, and the developer knowingly collects no personal information
from children.

## Changes to this policy

Material changes are published with a new effective date. The policy matching each release appears
in its Store listing and repository documentation.

## Contact

For privacy questions, use the publisher support contact listed on the Microsoft Store page for
Live Translation & Subtitles (Product ID `9PFB8LR3RR9X`).
