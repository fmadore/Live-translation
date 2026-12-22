# Partner Center listing text — 2.6.0

Written for **2.6.0 / MSIX 2.6.0.0**, prepared on 22 December 2026
([handoff](store-updates.md#release-260-handoff)). The Store has **2.4.0.0** live (checked on its
public page on 22 December 2026), so What's new and the certification notes say what changed since
2.4.0; 2.5.0 changed little on Windows. All three listings, English, French and German, are live.

What to replace in Partner Center for 2.6.0, in each language:

- **What's new** (1,125, 1,276 and 1,275 characters of 1,500 in English, French and German).
- **Description:** the second paragraph adds the named overlay positions; the fourth, sixth and
  seventh name Cohere beside Whisper where both do the same; the ninth says that both need AVX2 on
  x64 (it named Whisper alone). The German one gives the dictation button its real name, *Stoppen &
  kopieren*.
- **Additional system requirements:** a line for Cohere Transcribe, and AVX2 for both.
- **Screenshots:** nine of the ten ([below](#screenshots)); their captions stay.
- **Notes for certification:** the first paragraph, and the Mistral model in *Optional cloud
  features*.

Feature lines, short descriptions and keywords stay as they are. The French and German sentences
new in 2.6.0 need the maintainer's review.

For 2.5.0 (tagged on GitHub, not known to be submitted to the Microsoft Store), What's new kept
2.4.0's text and added the transcript toolbar's export-format menu. For 2.4.0, it covered quick
dictation and the fixes of 2.3.2 and 2.3.1.

For 2.3.2 (tagged on GitHub, rolled into 2.4.0 for the Store), What's new covered device-loss
recovery banners, Zoom echo suppression, OpenAI subtitle metering, frozen history durations and
2.3.1's audit fixes (1,042, 1,138 and 1,102 characters of 1,500 in English, French and German).

For 2.3.1 (tagged on GitHub, rolled into 2.3.2 for the Store), What's new covered the audit fixes
from 2.3.0 (731, 878 and 863 characters of 1,500 in English, French and German).

For 2.3.0, prepared on 14 December 2026, What's new and the certification notes (first
paragraph and *Optional cloud features*) changed: What's new covered mid-session Bluetooth and
default-device recovery (fixing the Windows `RPC_E_CHANGED_MODE` microphone error), resumable
local model downloads with free-space check, session keep-awake, the 180 s idle local model cache,
Mistral spoken-language hints, real Gemini/Mistral usage metering, Gemini detected-language badges
with automatic RTL layout, and server `Retry-After` backoff. Every French and German sentence new in 2.3.0 needs the maintainer's review.

For 2.2.0, What's new, the certification notes (first paragraph and *Optional cloud
features*) and the 10-screenshot set in all three languages changed: What's new covered the
redesigned operator interface, one-click saved overlay positions, Names and terms and sentence-end
finalisation on Gemini 4 Live Translate, local Silero pause detection on Gemini subtitles, and
2.1.1's cloud/offline reliability fixes.

For 2.1.1 (tagged on GitHub, rolled into 2.2.0 for the Store), What's new covered the cloud
session fixes on quiet system audio and long meetings, local engines, the echo filter, Names and
terms import and OpenAI subtitles' spoken language (674, 781 and 758 characters of 1,500 in
English, French and German).

For 2.1.0, What's new was replaced with one paragraph on the
names and terms list (up to 1,000 entries, paste, import, export) and Gemini Transcribe Live 1, and
one line on the Rehearse fix (633, 810 and 770 characters of 1,500 in English, French and German).
The description's names-and-terms sentence and the fifth feature line (186, 185 and 176
characters of 200) say the list holds up to 1,000 entries and can be imported; the certification
notes' first paragraph said what changed since 2.0.0, and *Optional cloud features* how many
entries each provider receives. The short descriptions, keywords and screenshots stayed as they were.

For 2.0.0, What's new was replaced with one paragraph on
Cohere Transcribe 2, the new offline engine beside Whisper (649, 719 and 782 characters of 1,500
in English, French and German). The description's first and third paragraphs and the second
feature line named Cohere Transcribe; the certification notes' first paragraph and test steps 1
and 7 followed the engine's new name, *On this computer*, and their last paragraph named the bundled
transcribe-helper.exe.

For 1.18.2, only What's new and the certification notes' first paragraph changed: What's new kept
1.18.1's paragraph and opened it with the window that now fits small screens (644, 769 and 740
characters).

For 1.18.1, What's new was replaced with one paragraph on the three fixes Windows users
see (a rehearsal no longer ticks the audio check, the overlay starts along the bottom, saved
transcripts say Room and Remote), then one line recalling Qwen from 1.18.0 (489, 561 and 539
characters in English, French and German). The Mac-only fixes of 1.18.1 do not concern the Microsoft
Store. The descriptions, features, short descriptions, keywords, requirements, screenshots and
trademark line are as 1.18.0 left them. The French and German sentences new in 1.18.1 need the
maintainer's review.

For 1.18.0, as planned in
[store-listing-next.md](store-listing-next.md#qwen-in-the-store-copy), each language names Qwen
LiveTranslate (Alibaba Cloud) wherever the listing names the translation engines: the
description's opening paragraph, its translation paragraph (60 languages, and the names-and-terms
sentence) and the cloud translation feature line (157, 158 and 166 characters of 200). What's new
was replaced with two paragraphs on Qwen alone, since 1.17.1 was what Store users had. The
certification notes' first paragraph said what changed since 1.17.1, and *Optional cloud
features* added Qwen: its key, the question asked before audio first goes to Alibaba Cloud and
the names and terms it receives. Paste each block into its named
field after the [release checks](store-updates.md). These descriptions lead with the actual
captioning workflow; the scripted demo is a secondary setup aid.

For 1.17.1, What's new covered 1.17.0 too (never submitted): Gemini 4 Live Translate and the
confirmation before Remove, then 1.17.0's Text size and Loudspeakers? paragraphs and a summary of
1.16. The certification notes' first paragraph said what changed since 1.16.1.

For 1.17.0 (never submitted), What's new was replaced in all three languages with the Text size
and Loudspeakers? paragraphs and a summary of 1.16, and each description's accessibility
sentence and the accessibility feature line added the window's own text size.

For 1.16.1, only What's new and the certification notes' first paragraph changed, and the
screenshots were retaken from 1.16.1 on 24 November 2026.

What 1.16.0 changed in the listing, kept for reference:

For 1.16.0, What's new is replaced in all three languages: a paragraph on OpenAI subtitles and
Continue with offline Whisper, one on the Gemini subtitles fix and the first words kept at Start
or Resume, and a short list of fixes from the 20 November audit. As planned in
[store-listing-next.md](store-listing-next.md#what-1160-adds), each description changes in its
fourth paragraph (cloud translation and subtitles) only: Gemini, Mistral and OpenAI offer cloud
subtitles, OpenAI on the same key as its translation; OpenAI joins the engines that take the
names and terms; and one new sentence says the app offers to carry on with offline Whisper in
the same session when a cloud engine stops. The German opening paragraph already names every
provider and is unchanged. Two feature lines change in place, so the list stays at twenty: the
first (offline Whisper) adds that it can carry on a session when a cloud engine stops, and the
fifth (cloud subtitles) adds OpenAI. The certification notes change in their first paragraph
(the version, and everything since 1.15.0) and in *Optional cloud features* (OpenAI subtitles,
the consent answer both OpenAI engines share, and the names and terms sent to OpenAI). The short
descriptions, the keywords, the additional system requirements, the screenshot captions and the
trademark line are unchanged. The French and German sentences new in 1.16.0 need the
maintainer's review, as each release's do. The listing is for Windows: it does not mention the
Mac app.

Every paragraph inside a block is one unwrapped line, because Partner Center keeps line
breaks; blank lines separate paragraphs. Prettier ignores Markdown in this repository
(`.prettierignore`), so nothing re-wraps them.

Microsoft's [listing field documentation](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/add-and-edit-store-listing-info)
allows 10,000 characters for Description, 1,500 for What's new, and 20 features of 200
characters each. Short description accepts 1,000 characters, but only the first 270 appear
in some views. All three short descriptions below fit within 270 characters. Keywords allow
up to 7 entries of at most 40 characters, with no more than 21 words across all of
them; enter each line below as one keyword.

Each language's blocks follow Partner Center's field order: Description, What's new,
Features, Short description, Keywords.

## English (United States)

### Description — full text

```text
Follow any meeting, lecture, video call or slide deck with live captions floating right where people look. Live Translation & Subtitles transcribes speech locally on your PC with Whisper or Cohere Transcribe: download a model once and run captions completely offline, with no account or subscription. Whisper also translates into English offline. Whenever your audience reads another language, plug in your own Google Gemini, OpenAI, DeepL or Qwen (Alibaba Cloud) API key for live cloud translation (provider usage charges may apply; DeepL requires a paid DeepL API plan).

Captions appear in a transparent overlay that stays above your slides, call or any other Windows app while letting clicks pass straight through to the window underneath. The overlay remembers its position for every monitor setup and reopens right where you left it, and up to six named positions are one click away. Pick the exact audio you want: a room microphone, your PC's system audio, a single application, or microphone and system audio together. In a Zoom meeting, you can also send one caption language straight into Zoom's own caption bar using the API token copied by the host, so attendees simply turn captions on in Zoom with nothing to install. For voice chat in online games, run the game in windowed or borderless mode so the separate overlay window sits cleanly on top without injecting into the game.

For offline subtitles, pick a multilingual Whisper model and one of 99 spoken languages, or let the app detect the language automatically. Download Tiny (31 MiB), Base (57 MiB), Small (182 MiB) or Large v3 Turbo (547 MiB) once; after that, recognition runs locally on your graphics processor when available (or your CPU otherwise) with no internet connection or API key. In 14 of those languages (English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic), Cohere Transcribe Nano (503 MiB) or 2B (1,340 MiB) gives more accurate captions and runs much faster on the processor; it transcribes only. Built-in speech detection skips silence and music so Whisper does not invent captions over a quiet room. Speed and accuracy depend on your PC, model and language. Whisper captions in the spoken language or translates into English; choose Small for English translation, as Tiny and Base translate poorly and Large v3 Turbo only transcribes. For any other target language, switch to cloud translation.

For multilingual rooms, translate live into 78 languages with Gemini, 60 with Qwen LiveTranslate (Alibaba Cloud), 42 with DeepL or 13 with OpenAI. DeepL is marked experimental because it has not yet been tested in a live session, and free DeepL API keys are refused. Display two languages at once, or show the original speech beneath the translation in Fit window or Compact when the engine supplies it (a second language opens an extra cloud session per audio source and adds to provider usage). Gemini, Mistral and OpenAI also provide cloud subtitles in the spoken language with your own API key, with OpenAI reusing its translation key. Add a custom list of up to 1,000 names and terms, typed, pasted or imported from a text or CSV file, so Gemini, Mistral, OpenAI, Qwen and Whisper spell speaker names, institutions and acronyms right. If a cloud engine drops out mid-session and you have a Whisper or Cohere model installed, one click switches that source to it, offline, without ending your session.

Shape the captions to fit the room: adjust typeface, size, colours, backing, hold duration and update pace across Fit window, Compact or Stable reading, with right-to-left script support. Hide hesitations on screen with an editable filler-word filter while keeping the raw transcript untouched. Save meeting profiles for regular rooms, pause during breaks without splitting the session, and put up a break notice such as “Back soon” while paused. Optional system-wide shortcuts let you pause captions or hide the overlay while your slides or call stay in front. With cloud engines, an optional spending guard pauses idle sessions automatically and alerts you when estimated cost or duration passes your chosen limit.

During a session, the Transcript tab lets you read back, search for words and drop markers for new talks, speaker names or section breaks, all preserved in exports and history. Copy the last 5, 10 or 30 minutes (or the full transcript) to the clipboard as plain text, or export to text, Markdown, SRT or WebVTT. Need a quick note outside a meeting? Press Dictate (Ctrl+Shift+D) to speak into your microphone using any local or cloud engine — including translation into another language — and copy clean plain text straight to the clipboard on Stop & copy, without showing anything on the overlay or touching your transcript. Turn on optional local history to save finalised captions as you go, then title, search, reopen, copy, export or delete past sessions. Both history and crash recovery stay off until you enable them. With Whisper or Cohere, Stop lets queued audio finish decoding so your transcript is complete.

With Whisper or Cohere, audio never leaves your PC; speech waiting to be decoded sits in an automatically deleted temporary file. Cloud engines stream audio straight to the provider you chose, and the app asks for your permission before sending audio to each provider for the first time. Zoom sharing starts only when you turn it on and sends caption text alone, never audio. API keys live in Windows Credential Manager. The developer receives no audio, keys, transcripts or telemetry, and the app sells no subscriptions, credits or API access. An optional Buy Me a Coffee link supports development and unlocks no extra features.

Run the interface in English, French or German regardless of your caption language. The operator window works cleanly from the keyboard and with Narrator, and respects Windows text size and contrast themes, with a text size of its own in Settings. An optional English/French demo lets you test the overlay with zero setup; it plays a prepared script and does not recognise speech.

Requires Windows 11 and the Microsoft Edge WebView2 Runtime, with native x64 and ARM64 packages. On x64, Whisper and Cohere require a processor with AVX2; cloud engines work without it. Download a model before captioning offline and allow access to your chosen audio source. Capturing a single app also captures its child processes and notifications, and may include multiple browser tabs. Zoom sharing requires a meeting whose host has enabled manual captions and allowed third-party caption API tokens.

Zoom is a trademark of Zoom Communications, Inc. Live Translation & Subtitles is not affiliated with or endorsed by Zoom.
```

### What's new in this version — 2.6.0

```text
A clearer window. When Start is greyed out, a short reason now sits beside it, such as Download a model to start, and only required checks are amber. Engines take one line each until you choose one. During a session, saving and clearing the transcript are in one Export menu, each audio source has a single row with its state and level, and captions come first in a narrow window. With two speakers and two caption languages, the overlay names each speaker once and keeps their two languages together.

Steadier dictation and sessions. Dictation carries on when you retry after a lost microphone, copies your last words, and the app asks before quitting if dictated text would be lost. When a cloud connection drops, you see straight away that it is reconnecting, and why. Mistral subtitles now use Voxtral Realtime 3.1, OpenAI subtitles close each sentence while the speaker goes on, Gemini translation keeps the last words when you stop, and Qwen retries after a rate limit. Long transcripts and saved sessions respond faster, and if Windows cannot read a saved API key, the app says so instead of asking for the key again.
```

What's new in 2.5.0, kept for reference:

```text
New: quick dictation to clipboard and a polished transcript toolbar. Press Dictate (Ctrl+Shift+D) beside Rehearse to speak into your microphone with your chosen local engine (Whisper or Cohere Transcribe 2) or cloud engine — including live translation into another language — and copy clean plain text straight to the clipboard on Stop & copy. Dictation stays private in the main window and never appears on the overlay, in Zoom captions, or in your meeting transcript and history. The transcript export-format dropdown now matches the Copy-window dropdown and toolbar buttons.

Also included from 2.3.2 and 2.3.1: when a captured app closes, an output disconnects or a microphone disappears, the recovery banner appears cleanly and the reconnecting status clears once every track recovers. Room-microphone echo is kept out of Zoom captions, OpenAI subtitles meter costs by billed audio and pause/stop cleanly when idle, saved history durations stop ticking after stop, and Latin semicolons no longer split Cohere sentences. Offline Whisper and Cohere keep the last words before pauses and align export times to speech, default microphones no longer reopen repeatedly, mid-session engine switches load the chosen model cleanly, the overlay stays click-through under rapid style changes, and Pashto and Yiddish read right to left.
```

What's new in 2.4.0, kept for reference:

```text
New: quick dictation to clipboard. Press Dictate (Ctrl+Shift+D) beside Rehearse to speak into your microphone with your chosen local engine (Whisper or Cohere Transcribe 2) or cloud engine — including live translation into another language — and copy clean plain text straight to the clipboard on Stop & copy. Dictation stays private in the main window and never appears on the overlay, in Zoom captions, or in your meeting transcript and history.

Also included from 2.3.2 and 2.3.1: when a captured app closes, an output disconnects or a microphone disappears, the recovery banner appears cleanly and the reconnecting status clears once every track recovers. Room-microphone echo is kept out of Zoom captions, OpenAI subtitles meter costs by billed audio and pause/stop cleanly when idle, saved history durations stop ticking after stop, and Latin semicolons no longer split Cohere sentences. Offline Whisper and Cohere keep the last words before pauses and align export times to speech, default microphones no longer reopen repeatedly, mid-session engine switches load the chosen model cleanly, the overlay stays click-through under rapid style changes, and Pashto and Yiddish read right to left.
```

What's new in 2.3.2, kept for reference:

```text
Fixes for steadier sessions and clearer recovery. When a captured application closes, a playback output disconnects or a microphone disappears, the recovery banner appears so you can restart or fall back cleanly, and the reconnecting status clears as soon as every track recovers. When sharing captions to Zoom with both room and remote audio on loudspeakers, echo from the room microphone is now kept out of Zoom. OpenAI subtitles meter costs by the audio each completion bills, saved history durations stop ticking once a session ends, and Latin semicolons no longer split Cohere Transcribe sentences.

Also included from 2.3.1: offline captions with Whisper and Cohere keep the last words before a pause and align exported subtitle times to speech, default microphones no longer reopen repeatedly on some PCs, mid-session engine switches load the chosen model without colliding with model removal, the overlay stays click-through under rapid changes, idle OpenAI subtitles pause and stop at once, and Pashto and Yiddish read right to left.
```

What's new in 2.3.1, kept for reference:

```text
Fixes for steadier sessions. Offline captions with Whisper and Cohere keep the last words before a pause, and exported subtitles follow the speech instead of stretching across silences. Your microphone no longer reopens every few seconds on some PCs, and if a playback device is lost you see the real reason. Switching engine during a session loads the model you chose, and removing a model can no longer collide with a session that is starting.

The overlay stays click-through when you change several display settings quickly. OpenAI subtitles pause and stop without a wait when nobody is speaking. The running cost keeps its estimate for time the provider did not report. Pashto and Yiddish captions now read from right to left.
```

What's new in 2.3.0, kept for reference:

```text
More resilient meetings and offline downloads: connecting Bluetooth headphones or switching your default microphone or speakers mid-session now recovers cleanly in place without dropping the session, fixing the Windows microphone thread-mode error. Interrupted Whisper and Cohere model downloads now resume where they left off after checking for spare disk space, your PC stays awake during live sessions, and back-to-back local sessions restart instantly from a 3-minute model cache.

Sharper cloud subtitles and cost tracking: Mistral subtitles (Voxtral Realtime 3) now accept an optional spoken-language hint across 98 languages, Gemini subtitles show the detected language on the live rail and switch automatically to right-to-left layout for Arabic, Hebrew, Persian and Urdu, Gemini and Mistral report actual provider usage to the live cost meter, and rate-limited connections honour the provider's Retry-After delay.
```

What's new in 2.2.0, kept for reference:

```text
New: a calmer, more intuitive setup and live rail. Save up to six named overlay positions (such as Projector bottom and Laptop top) and jump between displays in one click without entering move mode. Meeting profiles now load in one click and can be updated in place with your current setup, optional setup panels fold away cleanly until needed, and the Zoom caption link gains a Show link toggle.

Better Google Gemini captions: Gemini 4 Live Translate now uses the first 100 entries of your Names and terms list to keep speaker names, institutions and acronyms right, and finalises continuous speech cleanly sentence by sentence. Gemini subtitles (Gemini Transcribe Live 1) now pair with the bundled local speech-detection model to cut at natural pauses for sharper captions without dropping words.

Also included from 2.1.1: quieter system-audio keepalives and idle commits across every cloud engine, mid-session handover for long Mistral meetings, Cohere Transcribe multi-utterance reset, improved echo-filter matching and quoted CSV import for Names and terms.
```

What's new in 2.1.1, kept for reference:

```text
Fixes: cloud sessions across Gemini, OpenAI, Qwen, Mistral and DeepL now handle quiet system audio and long meetings cleanly. Silent calls stay open instead of timing out, trailing phrases finish on pause or silence, OpenAI subtitles apply microphone noise reduction and keep your chosen spoken language when you switch engines, and long Mistral sessions hand over to a fresh session when they reach the context limit.

Offline and setup fixes: Cohere Transcribe resets between utterances, local model verification streams files instead of loading them whole into memory, the echo filter ignores commas, and CSV import for Names and terms handles quoted semicolons and tabs.
```

What's new in 2.1.0, kept for reference:

```text
New: your names and terms list now holds up to 1,000 entries. Paste a whole list at once, import one from a text or CSV file, export it for your next event or clear it in one go, and search a long list as you type. Gemini subtitles read every entry; Mistral, OpenAI and Qwen read the first 100, so put the most important at the top. Gemini subtitles now use Google's new Gemini Transcribe Live 1 model, which Google says follows noisy rooms and short replies better, for less: about $0.23 to $0.38 an hour in provider charges.

Fix: for subtitles, Rehearse now plays its recording in the spoken language you chose, French or English.
```

What's new in 2.0.0, kept for reference:

```text
New: Cohere Transcribe 2 joins Whisper on your PC. Under On this computer, choose Cohere Nano (503 MiB) or Cohere 2B (1,340 MiB) for offline captions that are more accurate and much faster than Whisper's in 14 languages: English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic. As with Whisper, there is no account, key or cost once the model is downloaded, and audio never leaves your PC. Cohere transcribes only: for translation into English, keep Whisper Small. If a cloud engine stops mid-session, the app now offers to continue with Cohere when it knows the spoken language.
```

What's new in 1.18.2, kept for reference:

```text
Fixes: the main window now fits small screens. On a laptop or projector too short for it, it opens smaller and centred, with its title bar and controls in reach. A rehearsal no longer ticks the pre-flight audio check, which now waits for real sound from the room mic or the computer. Until you place it, the caption overlay now opens as a strip along the bottom of the main display, where subtitles are read, rather than in the middle of the screen. Saved transcripts name their speakers Room and Remote, as the window and the overlay do.

Since 1.18.0: Qwen LiveTranslate from Alibaba Cloud joins Gemini, OpenAI and DeepL for live translation.
```

What's new in 1.18.1, kept for reference:

```text
Fixes: a rehearsal no longer ticks the pre-flight audio check, which now waits for real sound from the room mic or the computer. Until you place it, the caption overlay now opens as a strip along the bottom of the main display, where subtitles are read, rather than in the middle of the screen. Saved transcripts name their speakers Room and Remote, as the window and the overlay do.

Since 1.18.0: Qwen LiveTranslate from Alibaba Cloud joins Gemini, OpenAI and DeepL for live translation.
```

What's new in 1.18.0, kept for reference:

```text
New: Qwen LiveTranslate from Alibaba Cloud joins Gemini, OpenAI and DeepL for live translation. With your own Alibaba Cloud Model Studio key (Singapore region), it captions into 60 languages, including Chinese, Cantonese, Japanese, Korean, Thai, Vietnamese, Indonesian, Hindi and Urdu, detects the spoken language on its own and costs about $0.30 to $0.51 an hour in provider charges. Your names and terms list helps it keep speaker names and acronyms consistent, and the original speech can show under the translation.

As with every cloud engine, the app asks before audio first goes to Alibaba Cloud, and if Qwen stops mid-session it offers to continue with offline Whisper.
```

### Features — one feature per line

```text
Offline Whisper captions in 99 spoken languages or auto-detect, using your GPU when available; takes over in one click if a cloud engine stops
Download Whisper's Tiny, Base, Small or Large v3 Turbo, or Cohere Transcribe for 14 languages, once; then transcribe offline with no account, API key or internet connection
Offline translation into English with Whisper from any of its 99 languages, with no API key
Cloud translation with your own Gemini, OpenAI, DeepL or Qwen key (DeepL: paid API plan, experimental); provider usage charges apply; optional spending guard
Cloud subtitles with your own Gemini, Mistral or OpenAI key (same OpenAI key as translation); up to 1,000 names and terms, importable from a file, for Gemini, Mistral, OpenAI and Whisper
Show two translation languages at once, plus original speech underneath when the engine supplies it
Capture a microphone, system audio, a single application, or microphone and system audio together
Transparent, always-on-top, click-through caption overlay over slides, calls and any Windows app
Follow voice chat in online games in another language, in a separate desktop window with nothing injected into the game
Overlay remembers its position for each display setup and reopens where you left it
Fit window, Compact and Stable reading modes, adjustable typography and colours, and right-to-left script support
Pause and resume, break notices on the overlay, optional system-wide shortcuts, meeting profiles, language search and favourites
Editable filler-word filter for the overlay while keeping raw transcripts intact
Read back, search and drop markers in the live transcript; copy recent minutes or use quick dictation (Ctrl+Shift+D) to copy speech straight to the clipboard
Export transcripts as plain text, Markdown, SRT or WebVTT, including original speech when available
Optional local transcript history with session titles, search, reopening, bulk export and deletion
Full keyboard control and Narrator support; follows Windows text scaling and contrast themes, with a text size of its own
Light or dark operator window, or automatically match your Windows app theme
English, French and German interface; native Windows x64 and ARM64 packages
Send one caption language directly to a Zoom meeting's built-in caption bar using the host's API token
```

### Short description

```text
Free live captions over meetings, calls and slides. Transcribe offline with Whisper in 99 languages, translate into English locally, or connect your own cloud API key for other languages. Capture any mic or app, display two languages and export transcripts.
```

### Keywords — up to 7

```text
live captions
offline Whisper transcription
game voice chat translation
real-time translation
speech to text
meeting accessibility
on-device speech recognition
```

## Français (France)

### Description — texte complet

```text
Suivez chaque réunion, cours, appel vidéo ou diaporama avec des sous-titres en direct, exactement là où porte le regard. Live Translation & Subtitles transcrit la parole localement sur votre PC grâce à Whisper ou Cohere Transcribe : téléchargez un modèle une seule fois et sous-titrez entièrement hors ligne, sans compte ni abonnement. Whisper traduit aussi vers l'anglais hors ligne. Quand votre public lit une autre langue, branchez votre propre clé API Google Gemini, OpenAI, DeepL ou Qwen (Alibaba Cloud) pour la traduction en direct (des frais d'utilisation du fournisseur peuvent s'appliquer ; DeepL exige un forfait API payant).

Les sous-titres flottent dans une surimpression transparente qui reste au-dessus de vos diapositives, de votre appel ou de n'importe quelle application Windows tout en laissant passer les clics vers la fenêtre dessous. Elle mémorise sa position pour chaque configuration d'écrans, se rouvre exactement où vous l'avez laissée, et un clic suffit pour passer à l'une de vos six positions nommées. Captez l'audio qui vous intéresse : un microphone de salle, l'audio système de votre PC, une application précise, ou le micro et l'audio système ensemble. En réunion Zoom, vous pouvez aussi envoyer une langue de sous-titres directement dans la barre de sous-titres intégrée de Zoom avec le jeton d'API copié par l'organisateur : les participants activent simplement les sous-titres dans Zoom, sans rien installer. Pour suivre le chat vocal d'un jeu en ligne dans une autre langue, lancez le jeu en mode fenêtré ou sans bordure : la surimpression est une fenêtre Windows indépendante qui n'injecte rien dans le jeu.

Pour les sous-titres hors ligne, choisissez un modèle Whisper multilingue et l'une des 99 langues parlées, ou laissez la détection automatique faire le travail. Téléchargez Tiny (31 Mio), Base (57 Mio), Small (182 Mio) ou Large v3 Turbo (547 Mio) une fois ; la reconnaissance tourne ensuite sur votre PC, sur la carte graphique si elle convient ou sur le processeur sinon, sans connexion Internet ni clé API. Dans 14 de ces langues (anglais, français, allemand, italien, espagnol, portugais, grec, néerlandais, polonais, chinois, japonais, coréen, vietnamien et arabe), Cohere Transcribe Nano (503 Mio) ou 2B (1 340 Mio) donne des sous-titres plus précis et tourne bien plus vite sur le processeur ; il se limite à la transcription. La détection de la parole intégrée ignore les silences et la musique pour éviter que Whisper n'invente du texte dans une salle calme. Vitesse et précision dépendent de votre PC, du modèle et de la langue. Whisper sous-titre dans la langue parlée ou traduit vers l'anglais : privilégiez Small pour traduire, car Tiny et Base traduisent mal et Large v3 Turbo se limite à la transcription. Pour toute autre langue cible, passez à la traduction cloud.

Pour un public multilingue, traduisez en direct vers 78 langues avec Gemini, 60 avec Qwen LiveTranslate (Alibaba Cloud), 42 avec DeepL ou 13 avec OpenAI. DeepL porte la mention expérimental car il n'a pas encore été testé en séance réelle, et les clés API DeepL gratuites sont refusées. Affichez deux langues simultanément, ou le texte original sous la traduction en mode Adapter à la fenêtre ou Compact quand le moteur le fournit (une seconde langue ouvre une session cloud supplémentaire par source audio et augmente la consommation facturée). Gemini, Mistral et OpenAI proposent aussi des sous-titres cloud dans la langue parlée avec votre propre clé API, OpenAI réutilisant sa clé de traduction. Une liste personnalisée pouvant compter jusqu'à 1 000 noms et termes, saisis, collés ou importés d'un fichier texte ou CSV, aide Gemini, Mistral, OpenAI, Qwen et Whisper à orthographier correctement noms d'intervenants, institutions et sigles. Si un moteur cloud s'arrête en cours de séance et qu'un modèle Whisper ou Cohere est installé, un clic bascule cette source sur ce modèle, hors ligne, sans interrompre votre session.

Adaptez l'affichage à la salle : police, taille, couleurs, fond, durée d'affichage et rythme de mise à jour, en mode Adapter à la fenêtre, Compact ou Lecture stable, avec prise en charge des écritures de droite à gauche. Masquez les hésitations à l'écran grâce à un filtre modifiable tout en conservant la transcription brute intacte. Enregistrez des profils de réunion pour vos salles habituelles, mettez en pause sans scinder la session et affichez un message de pause tel que « Reprise dans un instant » sur la surimpression. Des raccourcis système facultatifs permettent de mettre en pause ou de masquer la surimpression pendant que vos diapositives ou votre appel restent au premier plan. Avec un moteur cloud, un garde-fou de dépenses facultatif met automatiquement en pause une session silencieuse et vous avertit dès que le coût estimé ou la durée dépasse votre limite.

Pendant la séance, l'onglet Transcription permet de relire, de chercher un mot et de poser des repères (début d'intervention, nom d'orateur, changement de partie), conservés dans les exports et l'historique. Copier place les 5, 10 ou 30 dernières minutes, ou toute la transcription, dans le presse-papiers en texte brut ; exportez sinon en texte, Markdown, SRT ou WebVTT. Besoin d'une note rapide hors réunion ? Cliquez sur Dicter (Ctrl+Maj+D) pour parler au micro avec le moteur local ou cloud choisi — y compris en traduction — et copier un texte propre dans le presse-papiers avec Arrêter et copier, sans rien afficher sur la surimpression ni toucher à la transcription. Activez l'historique local facultatif pour enregistrer les sous-titres finalisés au fil de l'eau, puis renommez, cherchez, rouvrez, copiez, exportez ou supprimez vos séances passées. L'historique et la copie de récupération restent désactivés tant que vous ne les activez pas. Avec Whisper ou Cohere, Arrêter laisse l'audio en file d'attente se terminer pour que la transcription soit complète.

Avec Whisper ou Cohere, l'audio ne quitte jamais votre PC ; la parole en attente de décodage passe par un fichier temporaire supprimé automatiquement. Les moteurs cloud envoient l'audio directement au fournisseur choisi, et l'application demande votre accord avant tout premier envoi vers chaque fournisseur. Le partage avec Zoom ne démarre qu'à votre demande et n'envoie que le texte des sous-titres, jamais l'audio. Les clés API sont stockées dans le Gestionnaire d'informations d'identification Windows. Le développeur ne reçoit ni audio, ni clé, ni transcription, ni télémétrie, et l'application ne vend ni abonnement, ni crédits, ni accès API. Un lien facultatif Buy Me a Coffee permet de soutenir le développement sans débloquer aucune fonction supplémentaire.

Utilisez l'interface en français, anglais ou allemand quelle que soit la langue des sous-titres. La fenêtre de contrôle se pilote au clavier et avec le Narrateur, et respecte la taille du texte et les thèmes de contraste de Windows, avec sa propre taille de texte dans les paramètres. Une démo facultative en français et en anglais permet d'essayer l'affichage sans configuration ; elle lit un texte préparé et ne reconnaît pas la parole.

Nécessite Windows 11 et Microsoft Edge WebView2 Runtime, avec paquets natifs x64 et ARM64. Sur x64, Whisper et Cohere exigent un processeur compatible AVX2 ; les moteurs cloud fonctionnent sans. Téléchargez un modèle avant toute utilisation hors ligne et autorisez l'accès à la source audio choisie. La capture d'une application inclut ses processus enfants et ses notifications, et peut englober plusieurs onglets de navigateur. Le partage avec Zoom exige une réunion dont l'organisateur a activé le sous-titrage manuel et autorisé les jetons d'API tiers.

Zoom est une marque de Zoom Communications, Inc. Live Translation & Subtitles n'est ni affiliée à Zoom ni approuvée par Zoom.
```

### Nouveautés de cette version — 2.6.0

```text
Une fenêtre plus claire. Quand Démarrer est grisé, la raison s'affiche à côté, par exemple « Téléchargez un modèle pour démarrer », et seules les vérifications requises sont en orange. Chaque moteur tient sur une ligne tant qu'il n'est pas choisi. Pendant une séance, enregistrer et effacer la transcription passent dans un seul menu Exporter, chaque source audio a une seule ligne avec son état et son niveau, et les sous-titres passent en premier dans une fenêtre étroite. Avec deux intervenants et deux langues, la surimpression nomme chacun une fois et garde ses deux langues ensemble.

Dictée et séances plus stables. La dictée continue quand vous réessayez après la perte du micro, copie vos derniers mots, et l'application demande confirmation avant de quitter si du texte dicté allait être perdu. Si une connexion cloud tombe, la reconnexion et sa raison s'affichent aussitôt. Les sous-titres Mistral utilisent Voxtral Realtime 3.1, ceux d'OpenAI terminent chaque phrase pendant que l'orateur continue, la traduction Gemini garde les derniers mots à l'arrêt et Qwen réessaie après une limite de débit. Les longues transcriptions et l'historique répondent plus vite, et si Windows ne peut pas lire une clé API enregistrée, l'application le dit au lieu de la redemander.
```

Nouveautés de la 2.5.0, pour mémoire :

```text
Nouveau : dictée rapide vers le presse-papiers et barre d'outils de transcription harmonisée. Cliquez sur Dicter (Ctrl+Maj+D) à côté de Répéter pour parler au micro avec votre moteur local (Whisper ou Cohere Transcribe 2) ou cloud — y compris en traduction — et copier un texte brut propre avec Arrêter et copier. La dictée reste privée dans la fenêtre principale, hors surimpression, Zoom et historique. Le menu de format d'export s'aligne désormais sur les autres boutons de la barre d'outils.

Inclut aussi les 2.3.2 et 2.3.1 : la bannière de récupération s'affiche proprement si une application se ferme ou qu'un périphérique disparaît, et l'état de reconnexion s'efface au retour. L'écho du micro n'est plus envoyé à Zoom, les sous-titres OpenAI comptent l'audio facturé et se mettent en pause sans attente, la durée dans l'historique se fige après l'arrêt et les points-virgules ne coupent plus les phrases Cohere. Whisper et Cohere gardent les derniers mots avant une pause et calent les temps exportés, le micro par défaut ne se rouvre plus en boucle, la surimpression reste traversable aux clics et le pachto comme le yiddish s'affichent de droite à gauche.
```

Nouveautés de la 2.4.0, pour mémoire :

```text
Nouveau : dictée rapide vers le presse-papiers. Cliquez sur Dicter (Ctrl+Maj+D) à côté de Répéter pour parler au micro avec votre moteur local (Whisper ou Cohere Transcribe 2) ou cloud — y compris en traduction vers une autre langue — et copier directement un texte brut propre avec Arrêter et copier. La dictée reste privée dans la fenêtre principale : rien n'apparaît sur la surimpression, dans Zoom ni dans votre transcription ou historique de réunion.

Inclut aussi les 2.3.2 et 2.3.1 : la bannière de récupération s'affiche proprement si une application se ferme ou qu'un périphérique disparaît, et l'état de reconnexion s'efface au retour. L'écho du micro n'est plus envoyé à Zoom, les sous-titres OpenAI comptent l'audio facturé et se mettent en pause sans attente, la durée dans l'historique se fige après l'arrêt et les points-virgules ne coupent plus les phrases Cohere. Whisper et Cohere gardent les derniers mots avant une pause et calent les temps exportés, le micro par défaut ne se rouvre plus en boucle, la surimpression reste traversable aux clics et le pachto comme le yiddish s'affichent de droite à gauche.
```

Nouveautés de la 2.3.2, pour mémoire :

```text
Des correctifs pour des séances plus stables et une récupération plus claire. Lorsqu'une application capturée se ferme, qu'une sortie audio se déconnecte ou qu'un microphone disparaît, la bannière de récupération s'affiche pour relancer ou basculer proprement, et l'état de reconnexion disparaît dès que toutes les pistes sont rétablies. En partageant les sous-titres vers Zoom avec le micro de la salle et l'audio distant sur haut-parleurs, l'écho du micro n'est plus envoyé à Zoom. Les sous-titres OpenAI comptent désormais l'audio facturé par complétion, la durée d'une séance terminée reste figée dans l'historique et les points-virgules ne coupent plus les phrases avec Cohere Transcribe.

Inclut aussi la 2.3.1 : les sous-titres hors ligne Whisper et Cohere gardent les derniers mots avant une pause et calent les temps exportés sur la parole, le micro par défaut ne se rouvre plus en boucle sur certains PC, un changement de moteur en séance charge le modèle choisi, la surimpression reste transparente aux clics, les sous-titres OpenAI se mettent en pause sans attente et le pachto comme le yiddish s'affichent de droite à gauche.
```

Nouveautés de la 2.3.1, pour mémoire :

```text
Des correctifs pour des séances plus stables. Les sous-titres hors ligne avec Whisper et Cohere conservent les derniers mots avant une pause, et les sous-titres exportés suivent la parole au lieu de s'étirer sur les silences. Sur certains PC, le microphone n'est plus rouvert toutes les quelques secondes et, si un périphérique de lecture est perdu, la vraie raison s'affiche. Changer de moteur pendant une séance charge le modèle choisi, et supprimer un modèle ne peut plus gêner une séance qui démarre.

La surimpression continue de laisser passer les clics quand vous changez vite plusieurs réglages d'affichage. Les sous-titres OpenAI se mettent en pause et s'arrêtent sans attente quand personne ne parle. Le coût en cours garde son estimation pour le temps que le fournisseur n'a pas déclaré. Les sous-titres en pachto et en yiddish se lisent désormais de droite à gauche.
```

Nouveautés de la 2.3.0, pour mémoire :

```text
Des séances et téléchargements hors ligne plus fiables : brancher un casque Bluetooth ou changer de microphone ou de haut-parleurs par défaut en cours de réunion se rétablit désormais sur place sans couper la séance, corrigeant l'erreur Windows de mode thread du micro. Les téléchargements interrompus de modèles Whisper et Cohere reprennent là où ils s'étaient arrêtés après vérification de l'espace disque libre, le PC reste éveillé pendant une séance en direct et les séances locales consécutives redémarrent aussitôt grâce à un cache de 3 minutes.

Sous-titres cloud et suivi des coûts plus précis : les sous-titres Mistral (Voxtral Realtime 3) acceptent désormais un indice de langue parlée parmi 98 langues, les sous-titres Gemini affichent la langue détectée et passent automatiquement de droite à gauche pour l'arabe, l'hébreu, le persan et l'ourdou, Gemini et Mistral remontent l'usage réel au compteur de coût, et les reconnexions respectent le délai Retry-After du fournisseur.
```

Nouveautés de la 2.2.0, pour mémoire :

```text
Nouveau : une fenêtre de configuration et un panneau en direct plus clairs et intuitifs. Enregistrez jusqu'à six positions nommées pour la surimpression (par exemple Projecteur bas et Portable haut) et passez d'un écran à l'autre en un clic. Les profils de réunion se chargent en un clic et se mettent à jour sur place, les réglages secondaires se replient tant qu'ils ne servent pas, et le lien Zoom dispose d'un bouton Afficher le lien.

Sous-titres et traductions Google Gemini améliorés : Gemini 4 Live Translate lit désormais les 100 premières entrées de votre liste Noms et termes pour orthographier fidèlement intervenants, institutions et sigles, et finalise la parole continue phrase par phrase. Les sous-titres Gemini (Gemini Transcribe Live 1) s'appuient sur la détection locale de la parole pour découper aux vraies pauses sans perdre de mots.

Inclut également les correctifs 2.1.1 : maintien des sessions cloud sur audio système calme, relais automatique pour les longues séances Mistral, réinitialisation de Cohere Transcribe, filtre d'écho amélioré et import CSV entre guillemets.
```

Nouveautés de la 2.1.1, pour mémoire :

```text
Corrections : les sessions cloud (Gemini, OpenAI, Qwen, Mistral et DeepL) gèrent désormais mieux les silences de l'audio système et les longues réunions. Les appels calmes restent ouverts au lieu d'expirer, les fins de phrase se terminent à la pause ou au silence, les sous-titres OpenAI réduisent le bruit du microphone et conservent la langue parlée choisie lorsque vous changez de moteur, et les longues séances Mistral passent le relais à une nouvelle session quand la fenêtre de contexte est pleine.

Hors ligne et configuration : Cohere Transcribe se réinitialise entre chaque énoncé, la vérification des modèles locaux consomme moins de mémoire, le filtre d'écho ignore les virgules, et l'import CSV de Noms et termes lit les points-virgules et tabulations entre guillemets.
```

Nouveautés de la 2.1.0, pour mémoire :

```text
Nouveau : votre liste de noms et termes accueille désormais jusqu'à 1 000 entrées. Collez une liste entière d'un coup, importez-la depuis un fichier texte ou CSV, exportez-la pour votre prochain événement ou effacez-la en une fois, et cherchez dans une longue liste au fil de la frappe. Les sous-titres Gemini lisent toutes les entrées ; Mistral, OpenAI et Qwen les 100 premières, alors placez les plus importantes en tête. Les sous-titres Gemini utilisent désormais le nouveau modèle Gemini Transcribe Live 1 de Google, qui selon Google suit mieux les salles bruyantes et les réponses brèves, pour moins cher : environ 0,23 à 0,38 $ de l'heure en frais fournisseur.

Correction : pour les sous-titres, Répéter joue désormais son enregistrement dans la langue parlée que vous avez choisie, français ou anglais.
```

Nouveautés de la 2.0.0, pour mémoire :

```text
Nouveau : Cohere Transcribe 2 rejoint Whisper sur votre PC. Sous Sur cet ordinateur, choisissez Cohere Nano (503 Mio) ou Cohere 2B (1 340 Mio) pour des sous-titres hors ligne plus précis et bien plus rapides que ceux de Whisper dans 14 langues : anglais, français, allemand, italien, espagnol, portugais, grec, néerlandais, polonais, chinois, japonais, coréen, vietnamien et arabe. Comme avec Whisper, ni compte, ni clé, ni frais une fois le modèle téléchargé, et l'audio ne quitte jamais votre PC. Cohere transcrit seulement : pour traduire vers l'anglais, gardez Whisper Small. Si un moteur cloud s'arrête en cours de séance, l'application propose désormais de continuer avec Cohere quand il connaît la langue parlée.
```

Nouveautés de la 1.18.2, pour mémoire :

```text
Corrections : la fenêtre principale s'adapte désormais aux petits écrans. Sur un portable ou un projecteur trop bas pour elle, elle s'ouvre plus petite et centrée, avec sa barre de titre et ses commandes à portée de main. Une répétition ne coche plus la vérification audio avant séance, qui attend désormais un vrai son du micro de la salle ou de l'ordinateur. Tant que vous ne l'avez pas placée, la fenêtre des sous-titres s'ouvre en bandeau au bas de l'écran principal, là où se lisent les sous-titres, et non plus au milieu de l'écran. Les transcriptions enregistrées nomment leurs intervenants Salle et Distant, comme la fenêtre et les sous-titres.

Depuis la 1.18.0 : Qwen LiveTranslate d'Alibaba Cloud rejoint Gemini, OpenAI et DeepL pour la traduction en direct.
```

Nouveautés de la 1.18.1, pour mémoire :

```text
Corrections : une répétition ne coche plus la vérification audio avant séance, qui attend désormais un vrai son du micro de la salle ou de l'ordinateur. Tant que vous ne l'avez pas placée, la fenêtre des sous-titres s'ouvre en bandeau au bas de l'écran principal, là où se lisent les sous-titres, et non plus au milieu de l'écran. Les transcriptions enregistrées nomment leurs intervenants Salle et Distant, comme la fenêtre et les sous-titres.

Depuis la 1.18.0 : Qwen LiveTranslate d'Alibaba Cloud rejoint Gemini, OpenAI et DeepL pour la traduction en direct.
```

Nouveautés de la 1.18.0, pour mémoire :

```text
Nouveau : Qwen LiveTranslate d'Alibaba Cloud rejoint Gemini, OpenAI et DeepL pour la traduction en direct. Avec votre propre clé Alibaba Cloud Model Studio (région Singapour), il sous-titre vers 60 langues, dont le chinois, le cantonais, le japonais, le coréen, le thaï, le vietnamien, l'indonésien, l'hindi et l'ourdou, détecte seul la langue parlée et coûte environ 0,30 à 0,51 $ de l'heure en frais fournisseur. Votre liste de noms et termes l'aide à garder cohérents les noms d'intervenants et les sigles, et le texte original peut s'afficher sous la traduction.

Comme pour tout moteur cloud, l'application demande votre accord avant le premier envoi d'audio à Alibaba Cloud, et si Qwen s'arrête en cours de séance, elle propose de continuer avec Whisper hors ligne.
```

### Fonctionnalités — une fonctionnalité par ligne

```text
Sous-titres Whisper hors ligne en 99 langues ou détection auto, sur carte graphique si disponible ; prend le relais en un clic si un moteur cloud s'arrête
Téléchargez une fois Tiny, Base, Small ou Large v3 Turbo de Whisper, ou Cohere Transcribe pour 14 langues, puis transcrivez hors ligne sans compte, clé API ni Internet
Traduction hors ligne vers l'anglais avec Whisper depuis ses 99 langues, sans clé API
Traduction cloud avec votre clé Gemini, OpenAI, DeepL ou Qwen (DeepL : forfait API payant, expérimental) ; frais fournisseur possibles ; garde-fou de dépenses
Sous-titres cloud avec votre clé Gemini, Mistral ou OpenAI (même clé que la traduction) ; jusqu'à 1 000 noms et termes, importables d'un fichier, pour Gemini, Mistral, OpenAI et Whisper
Deux langues de traduction simultanées et affichage facultatif du texte original quand le moteur le fournit
Captez un microphone, l'audio système, une application précise, ou le micro et l'audio système ensemble
Surimpression transparente, toujours au premier plan et traversable par les clics, sur vos diapositives et appels
Suivez le chat vocal des jeux en ligne dans une autre langue, dans une fenêtre indépendante sans rien injecter dans le jeu
La surimpression mémorise sa position pour chaque configuration d'écrans et se rouvre où vous l'avez laissée
Modes Adapter à la fenêtre, Compact et Lecture stable ; apparence réglable et écritures de droite à gauche
Pause et reprise, annonce de pause sur la surimpression, raccourcis système facultatifs, profils de réunion, recherche de langues et favoris
Filtre d'hésitations modifiable pour la surimpression tout en conservant la transcription brute intacte
Relecture, recherche et repères en direct ; copie des dernières minutes ou dictée rapide (Ctrl+Maj+D) directement dans le presse-papiers
Export en texte brut, Markdown, SRT et WebVTT, avec le texte original lorsqu'il est disponible
Historique local facultatif avec titres, recherche, réouverture, export groupé et suppression
Pilotage complet au clavier et avec le Narrateur ; suit la taille du texte et les thèmes de contraste de Windows, avec sa propre taille de texte
Fenêtre de contrôle claire ou sombre, ou calée automatiquement sur le thème de Windows
Interface en français, anglais et allemand ; paquets Windows natifs x64 et ARM64
Envoi d'une langue de sous-titres directement dans la barre de sous-titres d'une réunion Zoom avec le jeton de l'organisateur
```

### Description courte

```text
Sous-titres en direct gratuits sur vos réunions, appels et diapositives. Transcrivez hors ligne avec Whisper en 99 langues, traduisez vers l'anglais en local, ou utilisez votre clé API cloud pour d'autres langues. Captez micro ou app et exportez la transcription.
```

### Mots clés — 7 au maximum

```text
sous-titres en direct
transcription Whisper
traduction vocale en jeu
traduction instantanée
transcription vocale
réunions accessibles
reconnaissance vocale hors ligne
```

## Deutsch (Deutschland)

### Beschreibung — vollständiger Text

```text
Verfolgen Sie Besprechungen, Vorträge, Videoanrufe und Präsentationen mit Live-Untertiteln direkt dort, wo alle hinschauen. Live Translation & Subtitles transkribiert Sprache lokal auf Ihrem PC mit Whisper oder Cohere Transcribe: Laden Sie einmal ein Modell herunter und nutzen Sie Untertitel komplett offline, ohne Konto und ohne Abo. Whisper übersetzt außerdem offline ins Englische. Wenn Ihr Publikum eine andere Sprache liest, nutzen Sie einfach Ihren eigenen API-Schlüssel von Google Gemini, OpenAI, DeepL oder Qwen (Alibaba Cloud) für Live-Übersetzungen (beim Anbieter können nutzungsabhängige Kosten anfallen; DeepL erfordert einen kostenpflichtigen DeepL-API-Tarif).

Die Untertitel erscheinen in einem transparenten Overlay, das über Folien, Videoanrufen oder jeder anderen Windows-App bleibt und Mausklicks direkt zur darunterliegenden Anwendung durchlässt. Das Overlay merkt sich seine Position für jede Bildschirmanordnung und öffnet sich wieder genau dort; bis zu sechs benannte Positionen erreichen Sie mit einem Klick. Wählen Sie genau die richtige Audioquelle: ein Raummikrofon, das Windows-Systemaudio, eine einzelne Anwendung oder Mikrofon und Systemaudio gemeinsam. In Zoom-Meetings können Sie zudem eine Untertitelsprache direkt in Zooms eigene Untertitelleiste senden – über den Untertitel-Link des Hosts; Teilnehmende schalten die Untertitel einfach in Zoom ein und müssen nichts installieren. Auch für Sprachchat in Onlinespielen eignet sich das Overlay: Starten Sie das Spiel im Fenstermodus oder randlosen Fenstermodus, damit das eigenständige Untertitelfenster sauber darüber liegt, ohne in das Spiel einzugreifen.

Für Offline-Untertitel wählen Sie ein mehrsprachiges Whisper-Modell und eine von 99 gesprochenen Sprachen oder die automatische Erkennung. Laden Sie Tiny (31 MiB), Base (57 MiB), Small (182 MiB) oder Large v3 Turbo (547 MiB) einmal herunter; danach läuft die Erkennung lokal auf Ihrer Grafikkarte (falls geeignet) oder auf der CPU, ohne Internetverbindung und ohne API-Schlüssel. In 14 dieser Sprachen (Englisch, Französisch, Deutsch, Italienisch, Spanisch, Portugiesisch, Griechisch, Niederländisch, Polnisch, Chinesisch, Japanisch, Koreanisch, Vietnamesisch und Arabisch) liefert Cohere Transcribe Nano (503 MiB) oder 2B (1.340 MiB) genauere Untertitel und läuft auf dem Prozessor deutlich schneller; es transkribiert nur. Die eingebaute Spracherkennung überspringt Stille und Musik, damit Whisper in einem ruhigen Raum keine Untertitel erfindet. Tempo und Genauigkeit hängen von PC, Modell und Sprache ab. Whisper untertitelt in der gesprochenen Sprache oder übersetzt ins Englische; wählen Sie zum Übersetzen Small, da Tiny und Base schwach übersetzen und Large v3 Turbo nur transkribiert. Für andere Zielsprachen wechseln Sie zur Cloud-Übersetzung.

Für ein mehrsprachiges Publikum übersetzen Sie live in 78 Sprachen mit Gemini, 60 mit Qwen LiveTranslate (Alibaba Cloud), 42 mit DeepL oder 13 mit OpenAI. DeepL ist als experimentell gekennzeichnet, da es noch nicht in einer echten Sitzung erprobt wurde; kostenlose DeepL-API-Schlüssel werden abgelehnt. Zeigen Sie zwei Sprachen gleichzeitig an oder blenden Sie den Originaltext unter der Übersetzung ein (in An Fenster anpassen oder Kompakt, sofern die Engine ihn liefert; eine zweite Sprache öffnet eine zusätzliche Cloud-Sitzung pro Audioquelle und erhöht die Anbieternutzung). Gemini, Mistral und OpenAI bieten mit eigenem API-Schlüssel auch Cloud-Untertitel in der gesprochenen Sprache – OpenAI nutzt dafür denselben Schlüssel wie für die Übersetzung. Eine eigene Liste mit bis zu 1.000 Namen und Begriffen, eingetippt, eingefügt oder aus einer Text- oder CSV-Datei importiert, hilft Gemini, Mistral, OpenAI, Qwen und Whisper bei Namen von Vortragenden, Institutionen und Abkürzungen. Stoppt eine Cloud-Engine mitten in einer Sitzung und ist ein Whisper- oder Cohere-Modell installiert, wechseln Sie mit einem Klick zu diesem Offline-Modell, ohne die Sitzung zu beenden.

Passen Sie die Darstellung an den Raum an: Schriftart, Größe, Farben, Hintergrund, Anzeigedauer und Aktualisierungstempo in den Modi An Fenster anpassen, Kompakt oder Ruhiger Lesemodus, auch für Rechts-nach-links-Schriften. Ein bearbeitbarer Füllwortfilter blendet Zögerlaute im Overlay aus, während das Originaltranskript unberührt bleibt. Speichern Sie Besprechungsprofile für wiederkehrende Räume, pausieren Sie in Pausen ohne Sitzungsbruch und zeigen Sie im Overlay einen Pausenhinweis wie „Gleich geht es weiter“. Optionale systemweite Tastenkombinationen pausieren Untertitel oder blenden das Overlay ein und aus, während Folien oder Meeting-App im Vordergrund bleiben. Bei Cloud-Engines pausiert eine optionale Kostenbremse ruhige Sitzungen automatisch und warnt, sobald geschätzte Kosten oder Sitzungsdauer Ihr Limit überschreiten.

Während der Sitzung zeigt der Tab Transkript den gesamten Verlauf: Durchsuchen Sie ihn und setzen Sie Marken für Vortragsbeginn, Sprecherwechsel oder Abschnitte, die in Exporten und im Verlauf erhalten bleiben. Kopieren legt die letzten 5, 10 oder 30 Minuten oder das ganze Transkript als reinen Text in die Zwischenablage; für Dateien stehen Text, Markdown, SRT und WebVTT bereit. Für schnelle Notizen außerhalb eines Meetings klicken Sie auf Diktieren (Strg+Umschalt+D), sprechen mit jeder lokalen oder Cloud-Engine – auch mit Übersetzung – ins Mikrofon und kopieren den fertigen Text per Stoppen & kopieren direkt in die Zwischenablage, ohne Overlay oder Sitzungstranskript zu berühren. Aktivieren Sie optional den lokalen Verlauf, um abgeschlossene Untertitel fortlaufend zu sichern und Sitzungen später zu benennen, zu durchsuchen, erneut zu öffnen, zu exportieren oder zu löschen. Verlauf und Wiederherstellungskopie bleiben deaktiviert, bis Sie sie einschalten. Bei Whisper und Cohere wird beim Beenden noch wartendes Audio zu Ende verarbeitet, damit nichts fehlt.

Bei Whisper und Cohere verlässt kein Audio Ihren PC; wartende Sprache liegt nur in einer automatisch gelöschten temporären Datei. Cloud-Engines streamen Audio direkt an den gewählten Anbieter, und vor dem allerersten Versand an jeden Anbieter fragt die App ausdrücklich um Erlaubnis. Das Teilen mit Zoom startet nur auf Ihren Wunsch und überträgt ausschließlich Untertiteltext, niemals Audio. API-Schlüssel bleiben in der Windows-Anmeldeinformationsverwaltung. Der Entwickler erhält weder Audio noch Schlüssel, Transkripte oder Telemetrie, und die App verkauft keine Abos, Guthaben oder API-Zugänge. Ein freiwilliger Buy-Me-a-Coffee-Link unterstützt die Entwicklung, schaltet aber keine Zusatzfunktionen frei.

Nutzen Sie die Oberfläche auf Deutsch, Englisch oder Französisch, unabhängig von der Untertitelsprache. Das Bedienfenster funktioniert vollständig per Tastatur und mit der Sprachausgabe und folgt der Windows-Textgröße sowie Kontrastdesigns, mit einer eigenen Textgröße in den Einstellungen. Eine optionale Demo auf Englisch und Französisch zeigt das Overlay ohne Einrichtung; sie spielt einen vorbereiteten Text ab und erkennt keine Sprache.

Erfordert Windows 11 und die Microsoft Edge WebView2-Runtime, mit nativen Paketen für x64 und ARM64. Auf x64 benötigen Whisper und Cohere einen Prozessor mit AVX2; die Cloud-Engines laufen auch ohne. Laden Sie vor der Offline-Nutzung ein Modell herunter und erlauben Sie den Zugriff auf Ihre gewählte Audioquelle. Die Aufnahme einer einzelnen Anwendung umfasst deren Unterprozesse und Benachrichtigungen und kann mehrere Browser-Tabs einschließen. Für das Teilen mit Zoom muss der Host manuelle Untertitel aktivieren und API-Token für Drittanbieter erlauben.

Zoom ist eine Marke von Zoom Communications, Inc. Live Translation & Subtitles ist nicht mit Zoom verbunden und wird nicht von Zoom unterstützt.
```

### Neu in dieser Version — 2.6.0

```text
Ein übersichtlicheres Fenster. Ist Starten ausgegraut, steht der Grund jetzt daneben, etwa „Zum Starten Modell herunterladen“, und nur erforderliche Prüfungen sind orange. Jede Engine belegt eine Zeile, bis Sie sie wählen. Während einer Sitzung liegen Speichern und Leeren des Transkripts in einem Menü Exportieren, jede Audioquelle hat eine einzige Zeile mit Status und Pegel, und in einem schmalen Fenster stehen die Untertitel zuerst. Bei zwei Sprechenden und zwei Sprachen nennt das Overlay jede Person einmal und hält ihre beiden Sprachen zusammen.

Stabileres Diktat und stabilere Sitzungen. Das Diktat läuft weiter, wenn Sie es nach einem Mikrofonausfall erneut versuchen, kopiert Ihre letzten Wörter, und die App fragt vor dem Beenden, falls diktierter Text verloren ginge. Bricht eine Cloud-Verbindung ab, sehen Sie sofort, dass sie neu aufgebaut wird und warum. Mistral-Untertitel nutzen Voxtral Realtime 3.1, OpenAI-Untertitel schließen jeden Satz ab, während weitergesprochen wird, Gemini-Übersetzungen behalten beim Stoppen die letzten Wörter, und Qwen versucht es nach einem Ratenlimit erneut. Lange Transkripte und der Verlauf reagieren schneller, und kann Windows einen gespeicherten API-Schlüssel nicht lesen, sagt die App das, statt erneut danach zu fragen.
```

Neu in 2.5.0, zur Erinnerung:

```text
Neu: Schnelldiktat in die Zwischenablage und einheitliche Transkript-Symbolleiste. Klicken Sie neben Probelauf auf Diktieren (Strg+Umschalt+D), um mit Ihrer lokalen (Whisper oder Cohere Transcribe 2) oder Cloud-Engine – auch mit Live-Übersetzung – ins Mikrofon zu sprechen und reinen Text per Stopp & kopieren direkt in die Zwischenablage zu übernehmen. Das Diktat bleibt privat im Hauptfenster, außerhalb von Overlay, Zoom und Verlauf. Das Auswahlfeld für das Exportformat passt nun einheitlich zu den übrigen Schaltflächen.

Ebenfalls aus 2.3.2 und 2.3.1 enthalten: Schließt sich eine aufgenommene App oder fällt ein Audiogerät aus, erscheint das Wiederherstellungsbanner und der Verbindungsstatus verschwindet nach der Rückkehr. Saalmikrofon-Echo bleibt aus Zoom heraus, OpenAI-Untertitel messen die abgerechnete Audiodauer und pausieren sofort, gespeicherte Sitzungsdauern laufen nicht mehr weiter und lateinische Semikolons trennen keine Cohere-Sätze. Whisper und Cohere behalten die letzten Wörter vor Pausen und richten Exportzeiten an der Sprache aus, Standardmikrofone öffnen sich nicht mehr wiederholt neu, das Overlay bleibt klickdurchlässig und Paschtu sowie Jiddisch laufen von rechts nach links.
```

Neu in 2.4.0, zur Erinnerung:

```text
Neu: Schnelldiktat in die Zwischenablage. Klicken Sie neben Probelauf auf Diktieren (Strg+Umschalt+D), um mit Ihrer gewählten lokalen Engine (Whisper oder Cohere Transcribe 2) oder Cloud-Engine – auch mit Live-Übersetzung in eine andere Sprache – ins Mikrofon zu sprechen und den reinen Text mit Stopp & kopieren direkt in die Zwischenablage zu übernehmen. Das Diktat bleibt privat im Hauptfenster und erscheint weder im Overlay noch in Zoom, im Sitzungstranskript oder im Verlauf.

Ebenfalls aus 2.3.2 und 2.3.1 enthalten: Schließt sich eine aufgenommene App oder fällt ein Audiogerät aus, erscheint das Wiederherstellungsbanner und der Verbindungsstatus verschwindet nach der Rückkehr. Saalmikrofon-Echo bleibt aus Zoom heraus, OpenAI-Untertitel messen die abgerechnete Audiodauer und pausieren sofort, gespeicherte Sitzungsdauern laufen nicht mehr weiter und lateinische Semikolons trennen keine Cohere-Sätze. Whisper und Cohere behalten die letzten Wörter vor Pausen und richten Exportzeiten an der Sprache aus, Standardmikrofone öffnen sich nicht mehr wiederholt neu, das Overlay bleibt klickdurchlässig und Paschtu sowie Jiddisch laufen von rechts nach links.
```

Neu in 2.3.2, zur Erinnerung:

```text
Korrekturen für stabilere Sitzungen und klarere Wiederherstellung. Wenn sich eine aufgenommene Anwendung schließt, ein Wiedergabegerät getrennt wird oder ein Mikrofon verschwindet, erscheint das Wiederherstellungsbanner zum sauberen Neustart oder Wechsel, und der Verbindungsstatus verschwindet, sobald alle Spuren wieder laufen. Beim Teilen von Untertiteln in Zoom mit Saalmikrofon und Remote-Audio über Lautsprecher bleibt das Echo des Saalmikrofons aus Zoom heraus. OpenAI-Untertitel messen die tatsächlich abgerechnete Audiodauer, gespeicherte Sitzungsdauern im Verlauf laufen nach Sitzungsende nicht mehr weiter und lateinische Semikolons trennen bei Cohere Transcribe keine Sätze mehr.

Ebenfalls aus 2.3.1 enthalten: Offline-Untertitel mit Whisper und Cohere behalten die letzten Wörter vor Pausen und richten Exportzeiten an der Sprache aus, Standardmikrofone öffnen sich auf manchen PCs nicht mehr wiederholt neu, Engine-Wechsel laden das gewählte Modell, das Overlay bleibt klickdurchlässig, inaktive OpenAI-Untertitel pausieren sofort und Paschtu sowie Jiddisch laufen von rechts nach links.
```

Neu in 2.3.1, zur Erinnerung:

```text
Korrekturen für stabilere Sitzungen. Offline-Untertitel mit Whisper und Cohere behalten die letzten Wörter vor einer Pause, und exportierte Untertitel folgen der Sprache, statt sich über Stille zu erstrecken. Auf manchen PCs wird das Mikrofon nicht mehr alle paar Sekunden neu geöffnet, und wenn ein Wiedergabegerät verloren geht, sehen Sie den wirklichen Grund. Ein Engine-Wechsel während der Sitzung lädt das gewählte Modell, und das Entfernen eines Modells kann eine startende Sitzung nicht mehr stören.

Das Overlay bleibt für Klicks durchlässig, auch wenn Sie mehrere Anzeigeeinstellungen schnell ändern. OpenAI-Untertitel pausieren und stoppen ohne Wartezeit, wenn niemand spricht. Die laufenden Kosten behalten ihre Schätzung für Zeiten, die der Anbieter nicht gemeldet hat. Untertitel auf Paschtu und Jiddisch werden jetzt von rechts nach links angezeigt.
```

Neu in 2.3.0, zur Erinnerung:

```text
Zuverlässigere Sitzungen und Offline-Downloads: Beim Verbinden von Bluetooth-Kopfhörern oder beim Wechsel des Standard-Mikrofons bzw. -Ausgabegeräts mitten im Meeting stellt die App die Aufnahme jetzt ohne Sitzungsabbruch wieder her und behebt den Windows-Mikrofon-Threadfehler. Unterbrochene Whisper- und Cohere-Downloads setzen nach einer Speicherplatzprüfung an der letzten Stelle fort, der PC bleibt während laufender Sitzungen wach, und aufeinanderfolgende lokale Sitzungen starten dank 3-Minuten-Modellcache sofort.

Genauere Cloud-Untertitel und Kostenerfassung: Mistral-Untertitel (Voxtral Realtime 3) unterstützen jetzt einen optionalen Hinweis auf die gesprochene Sprache (98 Sprachen), Gemini-Untertitel zeigen die erkannte Sprache an und wechseln bei Arabisch, Hebräisch, Persisch und Urdu automatisch auf Rechts-nach-links, Gemini und Mistral melden die tatsächliche Nutzung an die Kostenanzeige, und bei Ratenlimits gilt die Retry-After-Wartezeit des Anbieters.
```

Neu in 2.2.0, zur Erinnerung:

```text
Neu: eine ruhigere, klarere Einrichtung und Live-Steuerung. Speichern Sie bis zu sechs benannte Overlay-Positionen (etwa Beamer unten und Laptop oben) und wechseln Sie mit einem Klick zwischen Bildschirmen. Besprechungsprofile laden jetzt mit einem Klick und lassen sich direkt aktualisieren, optionale Bereiche klappen bei Bedarf auf, und der Zoom-Untertitellink erhält eine Schaltfläche zum Einblenden.

Bessere Google-Gemini-Untertitel: Gemini 4 Live Translate nutzt nun die ersten 100 Einträge Ihrer Liste Namen und Begriffe für korrekte Namen, Institutionen und Abkürzungen und schließt fortlaufende Rede sauber Satz für Satz ab. Gemini-Untertitel (Gemini Transcribe Live 1) nutzen die integrierte lokale Spracherkennung für natürliche Pausen ohne Wortverlust.

Ebenfalls enthalten aus 2.1.1: zuverlässigere Cloud-Sitzungen bei stillem Systemaudio, automatische Übergabe bei langen Mistral-Sitzungen, Cohere-Transcribe-Reset, verbesserter Echofilter und CSV-Import mit Anführungszeichen.
```

Neu in 2.1.1, zur Erinnerung:

```text
Korrekturen: Cloud-Sitzungen mit Gemini, OpenAI, Qwen, Mistral und DeepL kommen jetzt zuverlässiger mit stillem Systemaudio und langen Besprechungen zurecht. Ruhige Anrufe bleiben offen statt abzubrechen, Satzenden schließen bei Pause oder Stille ab, OpenAI-Untertitel nutzen die Rauschunterdrückung für Mikrofone und behalten beim Engine-Wechsel die gewählte gesprochene Sprache, und lange Mistral-Sitzungen wechseln bei vollem Kontextfenster auf eine neue Sitzung.

Offline und Einrichtung: Cohere Transcribe setzt zwischen Abschnitten zurück, die lokale Modellprüfung liest Dateien schrittweise statt ganz im Arbeitsspeicher, der Echofilter ignoriert Kommas, und der CSV-Import für Namen und Begriffe liest Semikolons und Tabulatoren in Anführungszeichen.
```

Neu in 2.1.0, zur Erinnerung:

```text
Neu: Ihre Liste mit Namen und Begriffen fasst jetzt bis zu 1.000 Einträge. Fügen Sie eine ganze Liste auf einmal ein, importieren Sie sie aus einer Text- oder CSV-Datei, exportieren Sie sie für Ihre nächste Veranstaltung oder leeren Sie sie in einem Schritt, und durchsuchen Sie lange Listen beim Tippen. Gemini-Untertitel lesen alle Einträge, Mistral, OpenAI und Qwen die ersten 100: Stellen Sie die wichtigsten an den Anfang. Gemini-Untertitel nutzen jetzt Googles neues Modell Gemini Transcribe Live 1, das laut Google laute Räume und kurze Antworten besser erfasst und weniger kostet: etwa 0,23 bis 0,38 $ pro Stunde beim Anbieter.

Korrektur: Bei Untertiteln spielt Probelauf seine Aufnahme jetzt in der gewählten gesprochenen Sprache ab, Französisch oder Englisch.
```

Neu in 2.0.0, zur Erinnerung:

```text
Neu: Cohere Transcribe 2 ergänzt Whisper auf Ihrem PC. Wählen Sie unter Auf diesem Computer Cohere Nano (503 MiB) oder Cohere 2B (1.340 MiB) für Offline-Untertitel, die in 14 Sprachen genauer und deutlich schneller sind als die von Whisper: Englisch, Französisch, Deutsch, Italienisch, Spanisch, Portugiesisch, Griechisch, Niederländisch, Polnisch, Chinesisch, Japanisch, Koreanisch, Vietnamesisch und Arabisch. Wie bei Whisper brauchen Sie nach dem Herunterladen weder Konto noch Schlüssel, es entstehen keine Kosten, und kein Audio verlässt Ihren PC. Cohere transkribiert nur: Für die Übersetzung ins Englische bleiben Sie bei Whisper Small. Stoppt eine Cloud-Engine mitten in einer Sitzung, bietet die App jetzt an, mit Cohere fortzusetzen, wenn es die gesprochene Sprache kennt.
```

Neu in 1.18.2, zur Erinnerung:

```text
Korrekturen: Das Hauptfenster passt jetzt auf kleine Bildschirme. Auf einem Laptop oder Projektor, der dafür zu niedrig ist, öffnet es sich kleiner und zentriert, mit Titelleiste und Bedienelementen in Reichweite. Eine Probe hakt die Audioprüfung vor der Sitzung nicht mehr ab; sie wartet jetzt auf echten Ton vom Raummikrofon oder vom Computer. Solange Sie es nicht platziert haben, öffnet sich das Untertitelfenster als Streifen am unteren Rand des Hauptbildschirms, wo Untertitel gelesen werden, statt in der Bildschirmmitte. Gespeicherte Transkripte benennen die Sprecher mit Raum und Remote, wie das Fenster und die Untertitel.

Seit 1.18.0: Qwen LiveTranslate von Alibaba Cloud ergänzt Gemini, OpenAI und DeepL für Live-Übersetzungen.
```

Neu in 1.18.1, zur Erinnerung:

```text
Korrekturen: Eine Probe hakt die Audioprüfung vor der Sitzung nicht mehr ab; sie wartet jetzt auf echten Ton vom Raummikrofon oder vom Computer. Solange Sie es nicht platziert haben, öffnet sich das Untertitelfenster als Streifen am unteren Rand des Hauptbildschirms, wo Untertitel gelesen werden, statt in der Bildschirmmitte. Gespeicherte Transkripte benennen die Sprecher mit Raum und Remote, wie das Fenster und die Untertitel.

Seit 1.18.0: Qwen LiveTranslate von Alibaba Cloud ergänzt Gemini, OpenAI und DeepL für Live-Übersetzungen.
```

Neu in 1.18.0, zur Erinnerung:

```text
Neu: Qwen LiveTranslate von Alibaba Cloud ergänzt Gemini, OpenAI und DeepL für Live-Übersetzungen. Mit Ihrem eigenen Schlüssel für Alibaba Cloud Model Studio (Region Singapur) untertitelt es in 60 Sprachen, darunter Chinesisch, Kantonesisch, Japanisch, Koreanisch, Thai, Vietnamesisch, Indonesisch, Hindi und Urdu, erkennt die gesprochene Sprache selbst und kostet beim Anbieter etwa 0,30 bis 0,51 $ pro Stunde. Ihre Liste mit Namen und Begriffen hilft, Namen von Vortragenden und Abkürzungen einheitlich zu halten, und der Originaltext kann unter der Übersetzung erscheinen.

Wie bei jeder Cloud-Engine fragt die App, bevor zum ersten Mal Audio an Alibaba Cloud geht, und stoppt Qwen mitten in einer Sitzung, bietet sie an, mit Offline-Whisper fortzusetzen.
```

### Funktionen — eine Funktion pro Zeile

```text
Offline-Untertitel mit Whisper in 99 Sprachen oder automatischer Erkennung, per GPU falls verfügbar; übernimmt mit einem Klick, wenn eine Cloud-Engine stoppt
Whispers Tiny, Base, Small oder Large v3 Turbo oder Cohere Transcribe für 14 Sprachen einmal laden und danach offline ohne Konto, API-Schlüssel oder Internet transkribieren
Offline-Übersetzung ins Englische mit Whisper aus allen 99 Sprachen, ganz ohne API-Schlüssel
Cloud-Übersetzung mit eigenem Gemini-, OpenAI-, DeepL- oder Qwen-Schlüssel (DeepL: kostenpflichtiger API-Tarif, experimentell); Kosten möglich; optionale Kostenbremse
Cloud-Untertitel mit eigenem Gemini-, Mistral- oder OpenAI-Schlüssel (wie Übersetzung); bis zu 1.000 Namen und Begriffe, auch aus Datei, für Gemini, Mistral, OpenAI und Whisper
Zwei Übersetzungssprachen gleichzeitig und optional den Originaltext darunter, sofern die Engine ihn liefert
Mikrofon, Systemaudio, eine einzelne Anwendung oder Mikrofon und Systemaudio gemeinsam erfassen
Transparentes, durchklickbares Untertitel-Overlay immer im Vordergrund über Folien, Videoanrufen und jeder Windows-App
Sprachchat in Onlinespielen in einer anderen Sprache verfolgen, in einem eigenen Fenster ohne Eingriff ins Spiel
Das Overlay merkt sich seine Position für jede Bildschirmanordnung und öffnet sich wieder genau dort
Modi An Fenster anpassen, Kompakt und Ruhiger Lesemodus; anpassbare Darstellung und Rechts-nach-links-Schriften
Pause und Fortsetzen, Pausenhinweis im Overlay, optionale systemweite Tasten, Besprechungsprofile, Sprachsuche und Favoriten
Bearbeitbarer Füllwortfilter für das Overlay, während das Originaltranskript unverändert bleibt
Transkript live lesen, durchsuchen und mit Marken versehen; Abschnitte kopieren oder per Schnelldiktat (Strg+Umschalt+D) direkt in die Zwischenablage diktieren
Export als reiner Text, Markdown, SRT und WebVTT, auf Wunsch mit Originaltext
Optionaler lokaler Transkriptverlauf mit Titeln, Suche, erneutem Öffnen, Sammelexport und Löschen
Vollständige Tastaturbedienung und Sprachausgabe; folgt Windows-Textgröße und Kontrastdesigns, mit eigener Textgröße
Bedienfenster hell oder dunkel oder automatisch passend zum Windows-App-Modus
Oberfläche auf Deutsch, Englisch und Französisch; native Windows-Pakete für x64 und ARM64
Eine Untertitelsprache direkt in der Untertitelleiste eines Zoom-Meetings teilen, über den API-Link des Hosts
```

### Kurzbeschreibung

```text
Kostenlose Live-Untertitel über Meetings, Anrufen und Folien. Mit Whisper offline in 99 Sprachen transkribieren oder ins Englische übersetzen, andere Sprachen per Cloud mit eigenem API-Schlüssel. Mikrofon oder App erfassen, zwei Sprachen anzeigen und exportieren.
```

### Suchbegriffe — höchstens 7

```text
Live-Untertitel
Offline-Transkription mit Whisper
Sprachchat-Übersetzung für Spiele
Echtzeit-Übersetzung
Sprache zu Text
barrierefreie Meetings
Offline-Spracherkennung
```

## Additional system requirements

Enter each line as a separate requirement (under 200 characters):

```text
Windows 11 with Microsoft Edge WebView2 Runtime; native x64 and ARM64 packages
Whisper: internet for the initial model download (31–547 MiB), then offline transcription or translation into English on the processor or a suitable graphics processor
Cohere Transcribe: internet for the initial model download (503 or 1,340 MiB), then offline transcription on the processor
Whisper and Cohere on x64 need a processor with AVX2, which some budget Celeron and Pentium Silver PCs lack
Cloud engines: internet, your own compatible provider account and API key; usage charges may apply
Audio-source access required for speech recognition; a microphone is needed only for microphone capture
```

Recommended memory: 8 GB; Large v3 Turbo takes about 1 GB more while it runs. Whisper speed
depends on the processor, the graphics processor and the model; this is not a guarantee of
real-time processing on all supported hardware. Localized requirements:

### Configuration supplémentaire — français

```text
Windows 11 et Microsoft Edge WebView2 Runtime ; paquets x64 et ARM64 natifs
Whisper : Internet pour télécharger le modèle (31–547 Mio), puis transcription ou traduction vers l'anglais hors ligne sur le processeur ou un processeur graphique adapté
Cohere Transcribe : Internet pour télécharger le modèle (503 ou 1 340 Mio), puis transcription hors ligne sur le processeur
Whisper et Cohere sur x64 nécessitent un processeur compatible AVX2, absent de certains PC Celeron et Pentium Silver d'entrée de gamme
Moteurs cloud : Internet, votre compte et clé API compatibles ; des frais d'utilisation peuvent s'appliquer
Accès à la source audio pour la reconnaissance ; microphone nécessaire uniquement pour la capture du micro
```

### Zusätzliche Systemanforderungen — deutsch

```text
Windows 11 mit Microsoft Edge WebView2-Runtime; native Pakete für x64 und ARM64
Whisper: Internet für den Modelldownload (31–547 MiB), danach Offline-Transkription oder Übersetzung ins Englische auf der CPU oder einem geeigneten Grafikprozessor
Cohere Transcribe: Internet für den Modelldownload (503 oder 1.340 MiB), danach Offline-Transkription auf der CPU
Whisper und Cohere auf x64 erfordern einen Prozessor mit AVX2; manche günstigen Celeron- und Pentium-Silver-PCs haben keinen
Cloud-Engines: Internet, eigenes kompatibles Konto und API-Schlüssel; nutzungsabhängige Kosten möglich
Zugriff auf die Audioquelle für Spracherkennung; ein Mikrofon ist nur für Mikrofonaufnahme erforderlich
```

## Notes for certification

```text
Product: Live Translation & Subtitles. Product ID: 9PFB8LR3RR9X. Version: 2.6.0.0, native x64 and ARM64. Windows 11 with Edge WebView2 Runtime. Since 2.4.0, this update makes the operator window clearer and fixes reliability faults. Interface: a disabled Start button shows the one thing it waits for, and only checks marked Required hold it back; engines take one line until chosen; while captions run, saving, the file format and clearing the transcript are under Export in the transcript toolbar, and each audio source has one row with its state and level; with two speakers and two caption languages the overlay names each speaker once. Reliability: quick dictation carries on when retried after a lost microphone, copies the last words and is settled before the app quits; a lost cloud connection is reported at once with its reason; a saved API key that Windows cannot read is reported as such. Mistral subtitles use Voxtral Realtime 3.1. No new network recipient, MSIX capability or product declaration is added, and the privacy policy, effective 22 December 2026, only describes existing behaviour more completely (Gemini subtitles receive the chosen spoken language, and Dictate writes to the clipboard). Nine of the ten Store screenshots per language (EN/FR/DE) are new. The test routes below are unchanged except for where Export is during a session.

Optional Captions in Zoom (off until the user starts it): the Zoom captions button in the operator window's toolbar opens a dialog where the user pastes the caption link (API token) that a Zoom meeting's host copies with Show Captions > Set up manual captioner > Copy the API token, and chooses Start sharing. From then until Stop sharing or the app quits, the app posts finished caption text in one caption language over HTTPS directly to that zoom.us or zoomgov.com address, and Zoom shows it in the meeting's caption bar. This includes captions made offline with Whisper or by the built-in demo; no audio, API key or device information is sent, and nothing passes through a developer server. The dialog says that caption text is sent to Zoom above its Start sharing button, and the privacy policy describes the flow. The link is held in memory only and never saved. To exercise it, host a Zoom meeting (a free Basic account is enough) on an account whose settings have Manual captions on and the third-party caption API token allowed, copy the API token in the meeting, paste it, start sharing, choose Send test caption, then run the built-in demo or Whisper: attendees see the captions after choosing Show Captions. Without a Zoom meeting, open the dialog and paste any https address outside Zoom: it is refused locally with an explanation and nothing is sent. The rest of the app works the same whether or not Zoom is used. Zoom is named descriptively only; the app uses no Zoom logo and is not affiliated with Zoom Communications, Inc.

Voluntary support link (Store Policy 10.8.2): the Support development section at the end of Settings › App, and the credit line at the foot of the start screen while no session runs, open https://buymeacoffee.com/fmadore in the user's default browser. Buy Me a Coffee, a third-party service, identifies itself, authenticates the supporter and takes any payment on its own site. The app has no in-app purchase and collects no payment or financial information. A donation gives nothing in return: every feature stays free, and nothing is unlocked, removed or changed. The link is never shown during a session and the app never prompts for support. The Product declaration "This product allows users to make purchases, but does not use the Microsoft Store commerce system" is ticked for this link.

Real speech recognition without a paid account or API key:
1. A clean install opens on Subtitles / On this computer / Base / Detect automatically, with the default microphone selected. No download or capture starts automatically. On an x64 processor without AVX2, On this computer is listed as unavailable with the reason and a clean install opens on Built-in demo instead; use the setup-free check below. Choose the microphone or system audio source. Grant microphone access if using a microphone. Existing saved setups are preserved on upgrade.
2. Choose the spoken language or Detect automatically. Download Tiny (about 31 MiB) for the lightest setup, or Base (about 57 MiB). The initial HTTPS model download needs internet access; the model is not bundled. No account or key is needed.
3. Start captioning and speak a few sentences or play speech on the selected output. Allow for processing time; on a PC with a suitable graphics processor, captions arrive sooner. The Use the graphics processor switch under the model turns this off. Verify captions in the operator window and overlay, elapsed time and input levels. Then select the Transcript tab to read the session so far, choose Last 5 minutes beside Copy, click Copy and paste into Notepad: the captions arrive as plain text.
4. Use Move overlay to place it, lock it back to click-through, and try Fit window, Compact and Stable reading. After a restart, the overlay reopens where it was placed. Pause blocks new speech entering recognition; existing pending audio can still finish.
5. Stop and let Finishing the transcript complete. Export text or Markdown, then SRT or WebVTT. Disconnect the network and repeat with the installed model to verify offline operation.
6. In Settings, optionally enable transcript history; run a disposable session and reopen, rename, export and delete it. History and recovery are disabled by default. Test the editable filler-word list: it changes only the overlay.
7. Optional offline translation: choose Translation, then On this computer, keep English as the caption language, choose the spoken language or Detect automatically, and download Small (about 182 MiB). Speak or play non-English speech, or click Rehearse to play a bundled French recording with no microphone: English captions appear with no account or key. Tiny and Base also work but translate poorly.

Setup-free display check if capture hardware or model downloads are unavailable:
In Subtitles, select Built-in demo in the engine list, choose English and click Start demo subtitles. The bundled English/French script exercises status, meter animation, timer, overlay, Stop and export without devices, network or credentials. Repeat with French. It is explicitly a scripted demo and does not recognize speech; Whisper above is the first-launch local speech engine.

Optional cloud features:
Gemini/OpenAI/DeepL/Qwen translation and Gemini/Mistral/OpenAI subtitles require the user's compatible third-party account and API key and may incur provider charges. The app supplies no cloud account or credits. Keys are entered in the app and kept in Windows Credential Manager. Cloud testing requires suitable test credentials to be arranged separately before submission. Never place a personal key in public listing fields or screenshots. Choose two supported translation targets to check bilingual output; this creates a second provider session per audio source. Original speech is shown only when the provider supplies it. Mistral subtitles use Voxtral Realtime 3.1 (voxtral-mini-transcribe-realtime-3-1), which Mistral lists as a public preview, and also send the user's optional spoken-language hint when set (as Gemini and OpenAI subtitles do). DeepL translation (DeepL Voice API, by DeepL SE), which the app marks as experimental because it has not yet run in a live session, needs a key from a paid DeepL API plan: the Voice API is not on DeepL's free API. Without one, saving a free DeepL API key (one ending in :fx) for DeepL shows the app's refusal, with its reason, and no request is made. Qwen translation needs an Alibaba Cloud Model Studio API key created in the Singapore region; a key from another region is refused by the service. Before the first session or rehearsal with Gemini, OpenAI, Mistral, DeepL or Qwen, the app asks once for that provider: it names the provider, says that the captured audio goes to it under the user's own account, key and terms, and gives the privacy policy's address. Choose Send to (the provider's name) to continue; Cancel, which has the focus, starts nothing. Both Gemini engines share one answer, and so do both OpenAI engines. Entries in the optional Names and terms list, shown in the setup for Gemini translation, Gemini subtitles, Mistral, OpenAI subtitles, Qwen and Whisper, are sent to Gemini, Mistral, OpenAI or Alibaba Cloud (Qwen) with the session (the whole list of up to 1,000 entries to Gemini subtitles; the first 100 entries to Gemini translation via systemInstruction, Mistral, OpenAI subtitles and Qwen); Whisper keeps them on the PC, and OpenAI and DeepL translation are not sent them. Gemini subtitles also run the bundled local Silero voice-activity model on the PC to mark natural speech pauses.

The full-trust desktop process performs WASAPI/microphone capture, Whisper transcription and translation (on the processor, or on the graphics processor through the bundled whisper-vulkan.exe helper it starts), Cohere transcription (on the processor, through the bundled transcribe-helper.exe it starts), speech detection with a bundled model, user-requested verified model downloads, Credential Manager access, window/overlay management and explicit transcript export. Whisper and Cohere buffer pending audio in an automatically deleted local temporary file. Cloud engines send audio directly to the selected provider. Captions in Zoom, when the user starts it, sends caption text directly to the Zoom address the user pasted. There is no developer relay, telemetry, driver, service, auto-start task, Windows AI component or required speech language pack.
```

Resolve cloud test credentials or Microsoft reviewer access requirements before submission;
the credential-free Whisper and demo routes do not establish acceptance of cloud features.

## Screenshots

One caption per image in [`store-screenshots/`](store-screenshots/README.md), in each
listing language (`1920×1080`, Dark theme). Nine of the ten were retaken on 22 December 2026 for
2.6.0; until it ships, the Store keeps the set of 2.2.0. The captions fit both sets, and each is
under 200 characters.

| Image | English | Français | Deutsch |
| --- | --- | --- | --- |
| 1 — Offline subtitles | Free offline subtitles on your PC with Whisper or Cohere Transcribe: pick an audio source, check pre-flight, and start. | Sous-titres hors ligne gratuits sur votre PC avec Whisper ou Cohere Transcribe : choisissez la source, vérifiez et démarrez. | Kostenlose Offline-Untertitel auf Ihrem PC mit Whisper oder Cohere Transcribe: Quelle wählen, prüfen und starten. |
| 2 — Overlay | Keep captions visible over your slides or video call in a transparent, click-through overlay. | Gardez les sous-titres visibles sur vos diapositives ou appels, dans une surimpression traversable par les clics. | Untertitel bleiben über Folien oder Videoanrufen sichtbar, in einem transparenten, durchklickbaren Overlay. |
| 3 — Bilingual & positions | Show two translation languages with original speech, live cost estimate, and one-click saved overlay positions. | Affichez deux langues de traduction avec le texte original, le coût estimé et vos positions enregistrées en un clic. | Zwei Übersetzungssprachen mit Originaltext, Kostenschätzung und gespeicherten Overlay-Positionen per Klick anzeigen. |
| 4 — Engines & glossary | Choose Gemini, OpenAI, DeepL, Qwen or offline Whisper, and add custom names and terms for accurate spelling. | Choisissez Gemini, OpenAI, DeepL, Qwen ou Whisper hors ligne, et ajoutez vos noms et termes pour une orthographe fidèle. | Gemini, OpenAI, DeepL, Qwen oder Offline-Whisper wählen und eigene Namen und Begriffe für exakte Schreibweisen nutzen. |
| 5 — Transcript & notices | Search the live transcript, drop timestamped markers, export SRT or Markdown, and show break notices on the overlay. | Cherchez dans la transcription en direct, posez des repères minutés, exportez en SRT et affichez une annonce de pause. | Live-Transkript durchsuchen, Zeitmarken setzen, als SRT exportieren und Pausenhinweise im Overlay einblenden. |
| 6 — Captions in Zoom | Send one caption language directly into a Zoom meeting's built-in caption bar using the host's API token. | Envoyez une langue de sous-titres directement dans la barre de sous-titres de Zoom avec le jeton d'API de l'organisateur. | Eine Untertitelsprache direkt in Zooms eigene Untertitelleiste senden – einfach über den API-Link des Hosts. |
| 7 — Appearance | Choose caption size, typeface and colours, with presets previewed on both a bright and a dark slide. | Choisissez la taille, la police et les couleurs, avec des préréglages prévisualisés sur une diapositive claire et une sombre. | Größe, Schrift und Farben wählen, mit Voreinstellungen in der Vorschau auf einer hellen und einer dunklen Folie. |
| 8 — Reading | Set the reading pace: Stable reading holds captions still, and your own filler-word list hides “um” and “uh”. | Réglez le rythme de lecture : la lecture stable fige les sous-titres, et votre liste masque les « euh ». | Lesetempo einstellen: Der ruhige Lesemodus hält Untertitel still, und eine eigene Füllwortliste blendet Verzögerungslaute aus. |
| 9 — History | Browse saved sessions, search past transcripts, rename meetings and export plain text, Markdown or timed subtitles. | Parcourez vos séances enregistrées, cherchez dans les transcriptions, renommez et exportez en texte ou sous-titres minutés. | Gespeicherte Sitzungen durchsuchen, Transkripte lesen, umbenennen und als Text, Markdown oder Untertitel exportieren. |
| 10 — Spending guard & app | Guard cloud spending with idle auto-pause and cost or duration alerts, keep running in the tray, and use keyboard shortcuts. | Maîtrisez vos coûts cloud avec la pause automatique et les alertes de budget ou de durée, la zone de notification et les raccourcis. | Cloud-Kosten mit automatischer Pause und Budget- oder Zeitwarnungen steuern, im Infobereich nutzen und per Tastatur bedienen. |
