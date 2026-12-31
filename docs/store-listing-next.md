# Next Store submission — 2.8.1

**2.8.1** is prepared for GitHub ([release notes](release-2.8.1.md)): notarised outer macOS `.dmg`
([#440](https://github.com/fmadore/Live-translation/issues/440)), default overlay placement inside
the work area, immediate keyboard focus on **Move overlay**, macOS/Linux graphics-note cleanup and
quiet Cohere auto-detect logs ([#441](https://github.com/fmadore/Live-translation/issues/441)),
plus Linux AppImage and security dependency fixes. Both Stores still have 2.7.0 in review:
[what 2.8.1 and 2.8.0 change for Windows and Mac](#what-281-changes) can go once they are through.

**2.8.0** was published on GitHub on 29 December 2026 ([release notes](release-2.8.0.md)). Most of it is for Linux, which is in
neither Store.

**2.7.0** was published on GitHub on 28 December 2026 ([release notes](release-2.7.0.md)) and
submitted the same day to both the **Microsoft Store** (`Live.Translation_2.7.0.msixbundle`, MSIX
`2.7.0.0`) and the **Mac App Store** (build `47.3` together with the three consumable tip products
`Small tip`, `Medium tip`, and `Large tip`, *Waiting for Review*, with English (U.K.), French and
German listings, App Information subtitles, Review Notes and all 30 screenshots). All 2.7.0 Store listing texts — including the Windows ARM64 Qualcomm AI Stack License and trademark
disclosures, *Copyright and trademark info*, *Additional license terms*, updated certification
notes, and refreshed 28 December 2026 screenshots — are in
[store-listing.md](store-listing.md) for Microsoft Store and
[mac-app-store.md](mac-app-store.md) for the Mac App Store. What 2.7.0 adds is recorded
[below](#what-270-adds).

2.6.0 was published on GitHub on 22 December 2026 ([release notes](release-2.6.0.md),
[handoff](store-updates.md#release-260-handoff)), submitted to both Stores, and went live on the
**Mac App Store on 23 December 2026**.

2.5.0 was tagged on 21 December 2026 ([release notes](release-2.5.0.md)) and its Mac build uploaded;
whether either Store received it as a submission is not recorded. Its optional StoreKit 2 tip jar was
verified on TestFlight build 33
([run 50811677430](https://github.com/fmadore/Live-translation/actions/runs/50811677430)).

For **2.4.0** (published and submitted to both Stores on 21 December 2026), Microsoft Store used
`Live.Translation_2.4.0.msixbundle` (MSIX 2.4.0.0) and Mac App Store build **30** was uploaded from
tag `v2.4.0` via *Mac App Store*
[run 50755969233](https://github.com/fmadore/Live-translation/actions/runs/50755969233).
For Microsoft Store users upgrading from **2.3.0**, 2.4.0/2.5.0 roll in **2.3.1** (15 December 2026) and
**2.3.2** (18 December 2026, neither submitted separately). What's new (all three languages), the
sixth description paragraph, the fourteenth feature line and the certification notes' first
paragraph updated for quick dictation ([store-listing.md](store-listing.md),
[release notes](release-2.4.0.md)).

2.3.0 was live in the Microsoft Store from 15 to 21 December 2026, and 1.16.0 in the Mac App Store
from 21 to 22 December 2026, so 2.4.0 brought Mac App Store users every release from 1.17.0 on.

For 2.3.0, What's new (in all three languages) and the certification notes (first paragraph and *Optional
cloud features*) changed ([store-listing.md](store-listing.md), [release notes](release-2.3.0.md)).
The descriptions, feature lines, short descriptions, keywords and 10-screenshot set stayed as 2.2.0
left them.

For 2.2.0, What's new (in all three languages), the certification notes (first paragraph and
*Optional cloud features*) and the **10-screenshot set in EN, FR and DE** (`1920×1080`, Dark theme)
changed ([release notes](release-2.2.0.md), [screenshot notes](store-screenshots/README.md)).

For 2.1.1 (tagged on GitHub, rolled into 2.2.0 for the Store), What's new covered the 2.1.1
cloud-session, offline-engine, echo-filter, CSV-import and OpenAI spoken-language fixes
([release notes](release-2.1.1.md)).

For 2.0.0, What's new was replaced in all three languages with one paragraph on Cohere
Transcribe 2. The description's first and third paragraphs and the second feature line named
Cohere Transcribe beside Whisper, and the certification notes said what changed since 1.18.2,
followed the engine's new name in test steps 1 and 7 and named `transcribe-helper.exe`
([release notes](release-2.0.0.md)). The screenshots, taken with 1.16.1, show the engine's old
name, *Local Whisper*; retaking them can wait for a later release.

For 1.18.2, What's new kept 1.18.1's paragraph in all three languages, opened by the window that now fits
small screens, and the certification notes' first paragraph said what changed since 1.18.0
([store-listing.md](store-listing.md), [release notes](release-1.18.2.md)). Nothing else in the
listing changes; the Linux packages new in 1.18.2 do not concern the Store.

For 1.18.1, What's new was replaced in all three languages with one paragraph on the three fixes
Windows users see, and the certification notes' first paragraph says what changed since 1.18.0
([store-listing.md](store-listing.md), [release notes](release-1.18.1.md)). Nothing else in the
listing changes.

For 1.18.0, What's new was replaced in all three languages with two paragraphs on Qwen
LiveTranslate. The descriptions and the cloud translation feature line name Qwen beside the other translation
engines, and the certification notes say what changed since 1.17.1 and add Qwen to *Optional
cloud features* ([store-listing.md](store-listing.md), [release notes](release-1.18.0.md)). The
short descriptions, keywords and screenshots stay as they are.

The positioning is unchanged. Lead the listing with offline Whisper captions, the transparent
overlay and optional cloud translation; the scripted demo is a secondary way to try the display
controls. New installations open on Whisper / Base / automatic detection, and existing saved
setups are preserved. Model download and capture remain explicit user actions. The Store
listing is for Windows: 1.13 and later also ship a Mac app, which the listing does not mention.

## What 2.8.1 changes

- **Default overlay placement clears the Dock and taskbar**
  ([#441](https://github.com/fmadore/Live-translation/issues/441)): on first launch, the caption
  strip anchors to the monitor's usable work area rather than full display bounds.
- **Move overlay focuses the overlay immediately**
  ([#441](https://github.com/fmadore/Live-translation/issues/441)): Arrow keys, Enter and Escape
  work right away without switching windows, and leaving move mode returns focus to the main
  window.
- **macOS polish** ([#440](https://github.com/fmadore/Live-translation/issues/440),
  [#441](https://github.com/fmadore/Live-translation/issues/441)): the direct `.dmg` is notarised
  and stapled, the graphics switch note no longer mentions Hexagon NPU on macOS or Linux, and
  Cohere auto-detect logs stay quiet.
- **Privacy policy:** unchanged; the 29 December 2026 privacy policy stands.

## What 2.8.0 changes

- **Whisper Tiny, Base and Small write fewer words that nobody said in a language that was chosen**
  ([#415](https://github.com/fmadore/Live-translation/issues/415)), such as "Thank you." over noise. Their
  check for silence acted only where the language was detected; Large v3 Turbo has none.
- The level meters empty when a sound test ends.
- The rest is for Linux and does not concern the Stores.
- **Privacy policy:** effective 29 December 2026, for the Linux app alone. No new network recipient,
  capability or product declaration.

## What 2.7.0 adds

From the [23 December review](app-review-2026-12-23.md): its fixes and its new features. Nothing here
has run on Windows or on a Mac yet, nor with a provider's key.

### New features

These change the description and the feature lines as well as What's new.

- **Transcribe a recording** ([guide](recordings.md)): an audio or video file becomes a transcript with
  times, by Whisper or Cohere on the computer, with no key, no cost and nothing sent. Offline captions
  stay the lead. The listing has twenty feature lines, the most Partner Center takes, so this one
  needs two others joined: the two about offline models, say.
- **Word export** ([guide](transcript-export.md)): a `.docx` file with headings and styles, in which a
  session in two languages is a table with one beside the other. Word joins the formats in the
  description, the fifteenth feature line and the captions of pictures 5 and 9.
- **Captions on a second display** ([guide](caption-layout.md#captions-on-a-second-display)): a second
  overlay, off by default, with the same captions, or with one of two caption languages on each display.
- **Offline words as they are spoken** ([guide](local-whisper.md#what-to-expect-of-the-captions)): with
  Whisper or Cohere on the computer, words appear within a few seconds and are corrected as the
  sentence goes on, where a caption used to come whole, ten seconds later or more. On by default, with a
  switch under the model. It is the main thing the cloud engines had and the offline ones did not, so it
  can lead What's new.
- **Whisper on Snapdragon's Hexagon NPU** ([guide](local-whisper.md#graphics-processor)): on
  Windows ARM64 laptops with a Snapdragon X Hexagon NPU, Whisper Tiny, Base and Small run
  automatically on the NPU through the bundled `whisper-npu.exe` helper when *Use the graphics
  processor* is on, falling back cleanly to the processor for Large v3 Turbo or on error.
- **Test this computer** ([guide](local-whisper.md#test-this-computer)): a button under the model times
  the downloaded models on a recording that comes with the app, offline, and names the best one for live
  captions and for recordings on this computer. It answers the question that the choice between six models
  raises, so the description can say so after naming them.
- **Times in the transcript:** each paragraph shows when it began, and Word, Markdown and text can
  carry the times.
- **DeepL** translates into 48 languages in place of 42, and follows a glossary and spoken terms kept
  in the DeepL account. It is still marked experimental.
- **A lost microphone or output** is named, with a button for the system's default device and, on
  Windows and macOS, one that opens the right page of the system's settings.

### Fixes people will notice

One sentence each, for What's new (1,500 characters, so choose) and for the release notes.

**Captions**

- Captions stay readable over a white slide: the backing is even behind every row.
- Offline captions no longer fall far behind while another program, such as a video call, keeps the
  processor busy.
- On the stage, live captions use the width of the window, and two languages stand under one speaker.
- With Mistral and OpenAI, a speaker who does not pause gets a new line every two or three sentences.
- On Windows, the last words before a call goes quiet are captioned at once with Gemini, Mistral,
  DeepL and Qwen.
- Gemini captions no longer repeat a line when Google's answer stalls for a few seconds.
- With OpenAI translation, a sentence translated after speech already in the caption language is
  timed when it was said, and shows only its own original.
- A full stop that arrives late is no longer a line of its own.
- On Windows, showing hidden captions again no longer takes the keyboard from the slides, which then
  did not answer the clicker.
- On a Mac and on Linux, the last row of the first caption is no longer cut off, and *Stable reading*
  no longer cuts through its lines in a long session.

**Sessions**

- F5 and Ctrl+R no longer reload the window, which lost the transcript. A window that is loaded again
  all the same, as macOS does when its web process fails, finds the session: Stop, the clock and the
  new captions are back.
- Markers, the clock and the running cost start with the captions, also when a local model takes a while
  to load.
- A network that stands still for a moment delays the captions instead of losing words. If it stays
  too slow, the source says so and reconnects.
- If a cloud engine fails, the app offers to go on with offline Whisper even when it was opened on that
  engine, and says once why it stopped.
- A session whose sources have all ended is finished at once, last words included. A device that fails
  after Stop is no longer reported.
- The running cost of a Gemini session is the published price times the time, instead of a figure that
  could be far too low; that of a Qwen session uses what Alibaba reports.
- The rates say on which day each was checked, with a link to today's.
- The spending guard counts silence only while a cloud engine is running, and a dictation it has paused
  can be resumed.
- Two sources with Whisper on the processor, or on a Mac, take about half the memory.
- Stop, Discard and quitting no longer hang when a graphics driver does.

**Dictation, history and keys**

- Dictated text the clipboard refused stays until it is copied or dismissed. Quitting a dictation in
  which nothing was heard leaves the clipboard alone.
- With session history on, the app quits, and lets the computer sign out, without asking once every
  caption is in the history.
- *Save and close* writes every caption on screen: with Whisper or Cohere far behind, one that came while
  the file was being chosen could be missing. The question now says how much sound is left to transcribe.
- The app says when a file in SRT would leave out the markers.
- The history keeps the spoken language chosen for subtitles, so its language filter finds them.
- An API key saved while the keychain was slow to answer is no longer shown as missing.
- Only a key saved in the app counts: one set in the environment for another tool is no longer used, nor
  billed.

**The window**

- The toolbar stays on one line, in German too. A model is downloaded in one place. Each caption layout
  has a drawing and a sentence.
- Two animations that kept the processor busy are gone.
- *Get a key* and the other links open in the browser.
- The overlay's move controls fit a small overlay.
- With enlarged text, a question opens at its beginning instead of at its buttons.

**Windows only:** the app says when the chosen output is unplugged. A small log of the app's own
problems stays on the computer ([privacy](privacy.md#problem-log-windows)). **macOS only:** capturing one
application no longer ends because another program began to play. **Linux only** (GitHub, not the
Stores): captions no longer stop after about three minutes; a headset plugged in during a session no
longer takes the place of system audio, which now follows a new default output; on X11 captions stay
in front of a full-screen presentation; an idle app wakes the processor a third as often; the `.rpm`
installs on openSUSE.

### Certification, privacy and packages

- **No new capability, entitlement or price; one new model-download host and third-party NPU
  runtime licence on Snapdragon ARM64.** *Transcribe a recording* opens the system's file dialog
  and reads the one file chosen, which the packages could already do for the list of names. No file
  type is registered, so nothing opens the app from Explorer or the Finder. The ARM64 MSIX bundles
  `whisper-npu.exe` and its ONNX Runtime 1.30.0 (MIT) + Qualcomm QNN 2.7.0 runtime libraries under
  `npu-runtime/` (telemetry disabled; x64 packages are unchanged), together with
  `Qualcomm_LICENSE.pdf` and all upstream third-party notice files. Downloading Whisper Tiny, Base
  or Small on a Snapdragon laptop with a Hexagon NPU fetches Qualcomm AI Hub's precompiled archives
  (Apache 2.0) from `qaihub-public-assets.s3.us-west-2.amazonaws.com` alongside Hugging Face's GGML
  file.
- **Qualcomm AI Stack License and trademarks (Windows ARM64):** the Qualcomm QNN HTP runtime
  binaries (`QnnHtp.dll`, `QnnSystem.dll`, `QnnHtpV73Stub.dll`, `libQnnHtpV73Skel.so`,
  `libqnnhtpv73.cat`) are proprietary software of Qualcomm Technologies, Inc. distributed solely as
  object code incorporated in the Windows ARM64 package under Qualcomm's AI Stack License
  ([summary](https://github.com/fmadore/Live-translation/blob/main/src-tauri/resources/licenses/onnxruntime-qnn.txt);
  full text in `npu-runtime/Qualcomm_LICENSE.pdf`). For 2.7.0, update each language's description
  closing line, Partner Center's **Copyright and trademark info** and **Additional license terms**
  fields, and the certification notes with the copy [below](#qualcomm-licence-and-trademarks-270).
- **A test step** for the certification notes: under *Where the audio comes from*, click **Transcribe a
  recording…**, choose any audio file, click **Download**, then **Transcribe**.
- **Consent:** before the first session with Gemini or Mistral, the app now says what the company may do
  with the audio beyond the captions. *Generative AI* in Partner Center can point to it.
- **Privacy policy:** effective **27 December 2026**, for the problem log, what Google and Mistral may do
  with the audio, recordings, the DeepL glossary's id, the spoken language the history keeps, and
  `whisper-npu` / Qualcomm AI Hub model downloads on Snapdragon laptops.
- **Languages:** the packages now declare English, French and German. Partner Center then asks for a
  listing in each, which all three have; the Mac App Store shows them under *Languages*.
- **Screenshots:** the setup, the running rail, the transcript and *Settings → Captions* and *→ Reading*
  look different from 2.6.0's, so all but the Windows overlay were retaken on 28 December 2026 with
  `npm run screenshots:store`: replace them in both Stores.

### Qualcomm licence and trademarks (2.7.0)

Paste these into Partner Center (and into [store-listing.md](store-listing.md) before tagging
2.7.0) in all three listing languages. Every paragraph is one unwrapped line.

#### Description closing line (replaces the Zoom-only final line)

**English (United States):**

```text
Zoom is a trademark of Zoom Communications, Inc. Qualcomm, Snapdragon and Hexagon are trademarks or registered trademarks of Qualcomm Incorporated. Live Translation & Subtitles is not affiliated with or endorsed by Zoom or Qualcomm. The Windows ARM64 package includes Qualcomm QNN runtime components distributed solely as incorporated in this app under Qualcomm's AI Stack License (full terms and third-party notices are included in the package; turning off Use the graphics processor runs Whisper on the CPU without them).
```

**Français (France):**

```text
Zoom est une marque de Zoom Communications, Inc. Qualcomm, Snapdragon et Hexagon sont des marques ou des marques déposées de Qualcomm Incorporated. Live Translation & Subtitles n'est ni affiliée à Zoom ou Qualcomm, ni approuvée par eux. Le paquet Windows ARM64 inclut des composants d'exécution Qualcomm QNN distribués uniquement en tant que composants intégrés à cette application sous la licence Qualcomm AI Stack License (les conditions complètes et avis tiers sont fournis dans le paquet ; désactiver Utiliser le processeur graphique exécute Whisper sur le processeur sans les charger).
```

**Deutsch (Deutschland):**

```text
Zoom ist eine Marke von Zoom Communications, Inc. Qualcomm, Snapdragon und Hexagon sind Marken oder eingetragene Marken von Qualcomm Incorporated. Live Translation & Subtitles ist weder mit Zoom noch mit Qualcomm verbunden und wird von keinem der beiden unterstützt. Das Windows-ARM64-Paket enthält Qualcomm-QNN-Laufzeitkomponenten, die ausschließlich als Bestandteil dieser App unter der Qualcomm AI Stack License bereitgestellt werden (vollständige Bedingungen und Drittanbieterhinweise liegen im Paket bei; das Ausschalten von Grafikprozessor verwenden führt Whisper ohne sie auf der CPU aus).
```

#### Copyright and trademark info (Partner Center)

**English (United States):**

```text
© 2026 Frédérick Madore (MIT License). Third-party notices included in the package. Zoom is a trademark of Zoom Communications, Inc. Qualcomm, Snapdragon and Hexagon are trademarks or registered trademarks of Qualcomm Incorporated.
```

**Français (France):**

```text
© 2026 Frédérick Madore (licence MIT). Avis tiers inclus dans le paquet. Zoom est une marque de Zoom Communications, Inc. Qualcomm, Snapdragon et Hexagon sont des marques ou des marques déposées de Qualcomm Incorporated.
```

**Deutsch (Deutschland):**

```text
© 2026 Frédérick Madore (MIT-Lizenz). Drittanbieterhinweise im Paket enthalten. Zoom ist eine Marke von Zoom Communications, Inc. Qualcomm, Snapdragon und Hexagon sind Marken oder eingetragene Marken von Qualcomm Incorporated.
```

#### Additional license terms (Partner Center)

**English (United States):**

```text
Live Translation & Subtitles is open-source software licensed under the MIT License (https://github.com/fmadore/Live-translation/blob/main/LICENSE). Third-party open-source licence notices are included in the app under licenses/.

The Windows ARM64 package additionally includes proprietary Qualcomm AI Engine Direct (QNN) HTP runtime libraries (QnnHtp.dll, QnnSystem.dll, QnnHtpV73Stub.dll, libQnnHtpV73Skel.so and libqnnhtpv73.cat) under npu-runtime/, distributed solely in object code format as incorporated in this app under Qualcomm's AI Stack License. The complete Qualcomm AI Stack License (npu-runtime/Qualcomm_LICENSE.pdf) and upstream notice files (npu-runtime/onnxruntime-qnn-ThirdPartyNotices.txt, npu-runtime/onnxruntime-ThirdPartyNotices.txt) are included in the Windows ARM64 package and must not be removed or altered. Under Qualcomm's AI Stack License, those Qualcomm QNN runtime libraries may not be redistributed standalone, reverse engineered, decompiled or disassembled; are subject to U.S. export control and economic sanctions laws; may not be used for prohibited ("Unacceptable Risk") applications listed in Section 2(d) of Qualcomm_LICENSE.pdf; and Qualcomm advises against using them in connection with high-risk applications listed in Section 2(e) (such as education and vocational training, employment, essential private or public services, law enforcement, migration/asylum/border control, administration of justice, democratic processes or consequential decision-making). Turning off "Use the graphics processor" in Settings runs Whisper on the CPU without loading the Qualcomm QNN runtime.

Optional precompiled Whisper NPU models downloaded on demand on Snapdragon PCs are distributed by Qualcomm AI Hub under the Apache License, Version 2.0 (converted from OpenAI Whisper, MIT License).
```

**Français (France):**

```text
Live Translation & Subtitles est un logiciel open source sous licence MIT (https://github.com/fmadore/Live-translation/blob/main/LICENSE). Les avis de licences open source tiers figurent dans l'application sous licenses/.

Le paquet Windows ARM64 inclut en outre des bibliothèques d'exécution propriétaires Qualcomm AI Engine Direct (QNN) HTP (QnnHtp.dll, QnnSystem.dll, QnnHtpV73Stub.dll, libQnnHtpV73Skel.so et libqnnhtpv73.cat) sous npu-runtime/, distribuées uniquement sous forme de code objet intégré à cette application selon la licence Qualcomm AI Stack License. Le texte complet (npu-runtime/Qualcomm_LICENSE.pdf) et les avis tiers d'origine (npu-runtime/onnxruntime-qnn-ThirdPartyNotices.txt, npu-runtime/onnxruntime-ThirdPartyNotices.txt) sont inclus dans le paquet Windows ARM64 et ne doivent pas être supprimés ni modifiés. Selon cette licence, ces bibliothèques Qualcomm QNN ne peuvent pas être redistribuées séparément ni faire l'objet d'ingénierie inverse, de décompilation ou de désassemblage ; elles sont soumises aux lois américaines sur le contrôle des exportations et les sanctions économiques ; elles ne peuvent pas être utilisées pour les usages interdits (« Unacceptable Risk ») de la section 2(d) de Qualcomm_LICENSE.pdf ; et Qualcomm déconseille leur usage dans les applications à haut risque de la section 2(e) (notamment éducation et formation professionnelle, emploi, services publics ou privés essentiels, forces de l'ordre, migration/asile/frontières, justice, processus démocratiques ou décisions à conséquences majeures). Désactiver « Utiliser le processeur graphique » exécute Whisper sur le processeur sans charger l'exécution Qualcomm QNN.

Les modèles Whisper NPU précompilés téléchargés à la demande sur PC Snapdragon sont distribués par Qualcomm AI Hub sous licence Apache 2.0 (convertis depuis OpenAI Whisper, licence MIT).
```

**Deutsch (Deutschland):**

```text
Live Translation & Subtitles ist Open-Source-Software unter der MIT-Lizenz (https://github.com/fmadore/Live-translation/blob/main/LICENSE). Lizenzhinweise zu Open-Source-Komponenten Dritter liegen in der App unter licenses/ bei.

Das Windows-ARM64-Paket enthält zusätzlich proprietäre Laufzeitbibliotheken für Qualcomm AI Engine Direct (QNN) HTP (QnnHtp.dll, QnnSystem.dll, QnnHtpV73Stub.dll, libQnnHtpV73Skel.so und libqnnhtpv73.cat) unter npu-runtime/, die ausschließlich als Bestandteil dieser App im Objektcodeformat unter der Qualcomm AI Stack License bereitgestellt werden. Der vollständige Lizenztext (npu-runtime/Qualcomm_LICENSE.pdf) sowie die zugehörigen Drittanbieterhinweise (npu-runtime/onnxruntime-qnn-ThirdPartyNotices.txt, npu-runtime/onnxruntime-ThirdPartyNotices.txt) sind im Windows-ARM64-Paket enthalten und dürfen nicht entfernt oder verändert werden. Nach der Qualcomm AI Stack License dürfen diese Qualcomm-QNN-Bibliotheken nicht eigenständig weitergegeben, zurückentwickelt, dekompiliert oder disassembliert werden; sie unterliegen den US-Exportkontroll- und Sanktionsgesetzen; sie dürfen nicht für die in Abschnitt 2(d) von Qualcomm_LICENSE.pdf untersagten Anwendungen („Unacceptable Risk“) verwendet werden; und Qualcomm rät von der Verwendung für Hochrisikoanwendungen nach Abschnitt 2(e) ab (u. a. Bildung und Berufsbildung, Beschäftigung, wesentliche private oder öffentliche Dienste, Strafverfolgung, Migration/Asyl/Grenzkontrolle, Rechtspflege, demokratische Prozesse oder folgenreiche Entscheidungen). Durch Ausschalten von „Grafikprozessor verwenden“ läuft Whisper auf der CPU, ohne die Qualcomm-QNN-Laufzeit zu laden.

Optionale vorkompilierte Whisper-NPU-Modelle, die auf Snapdragon-PCs auf Abruf geladen werden, stammen von Qualcomm AI Hub unter der Apache-Lizenz 2.0 (konvertiert aus OpenAI Whisper, MIT-Lizenz).
```

#### Certification notes additions (for 2.7.0)

- In the final full-trust summary paragraph of [store-listing.md](store-listing.md#notes-for-certification),
  add `whisper-npu.exe` (and its local `npu-runtime/` ONNX Runtime 1.30.0 + Qualcomm QNN 2.7.0
  libraries, telemetry disabled, bundled in the ARM64 package only with `Qualcomm_LICENSE.pdf` and
  third-party notices) beside `whisper-vulkan.exe` and `transcribe-helper.exe`, and note that on
  Snapdragon ARM64 laptops downloading Whisper Tiny, Base or Small also fetches Qualcomm AI Hub's
  verified Apache 2.0 archives from `qaihub-public-assets.s3.us-west-2.amazonaws.com`.
- In Additional system requirements (EN/FR/DE), note that on Snapdragon ARM64 laptops Whisper Tiny,
  Base and Small can also run on the Hexagon NPU (larger initial download for the precompiled NPU
  model files).

## What 2.6.0 adds

The fixes of the [21 December review](app-review-2026-12-21.md) and a clearer window. No new feature
line, price, permission or network recipient. The privacy policy, effective 22 December 2026, now
describes two existing behaviours it had left out. What's new and
the certification notes cover:

- **Mistral subtitles** run on Voxtral Realtime 3.1 (`voxtral-mini-transcribe-realtime-3-1`), at
  the same $0.48 an hour. Try a live session first
  ([what to check](mistral-realtime-api.md#live-check-pending-on-31)).
- **Dictation** carries on after a lost microphone, copies the last words and is settled before
  the app quits.
- **Reconnection** says that it is reconnecting, and why, from the moment the connection is lost.
- **Audio:** system audio on macOS and Linux is reopened after a short interruption, as on Windows.
- **macOS:** Quit in the Dock and a log-out ask about unsaved lines, and the application menu
  follows the interface language. Neither has been seen on a Mac yet.
- **Interface:** captions first in a stacked window, a regrouped transcript toolbar and a roomier
  history. A credential store that is locked says so instead of asking for the key again.
- **Setup and live view:** a disabled Start says what it is waiting for, and only required checks are
  amber; engines take one line until chosen; during a session, saving and clearing the transcript are
  under **Export**, and each source shows its state and level together. In
  Settings → Captions the bright and dark samples are in view together.
- **Two caption languages with two speakers.** The overlay names each speaker once and holds their
  two languages together.
- **Screenshots:** nine of the ten are retaken in English, French and German
  ([how, and what each shows](store-screenshots/README.md)); replace them in Partner Center with this
  submission. The captions stay. The Mac App Store set is retaken too, now in all three
  languages; compare it with the app on a Mac before uploading it.

## What 2.5.0 adds

- **Optional StoreKit 2 tip jar for Mac App Store ([#203](https://github.com/fmadore/Live-translation/issues/203), [#406](https://github.com/fmadore/Live-translation/pull/406)):**
  Adds three voluntary consumable in-app purchases (`io.github.fmadore.live_translation.tip.small`,
  `.medium`, `.large`) under *Settings → App → Support development* (plus the idle footer link
  *Leave a tip…*, hidden during sessions) exclusively in the Mac App Store build. Verified live
  on TestFlight build 33 on macOS 27.2. Does not affect Windows, Linux or the notarised macOS disk
  image.
- **Consistent compact transcript export-format dropdown & macOS tap-start stall hint ([#407](https://github.com/fmadore/Live-translation/pull/407)):**
  Unifies `ExportFormatSelect` (`compact`) onto `<Select compact>` so the export-format dropdown
  matches `Last 10 minutes` and the toolbar buttons on every platform (fixing WebKit's smaller
  native popup pill on macOS), adds a five-second Core Audio `Tap::start` stall watchdog on macOS,
  and refreshes all 10 Mac App Store screenshots (`1280 × 800`, Light theme) plus EN/FR/DE Mac App
  Store listings.
- **Privacy policy & Store capabilities:** [privacy.md](privacy.md) updated effective 21 December
  2026 for optional Mac App Store StoreKit tips (processed strictly by Apple with no developer
  server or analytics). No new Windows/MSIX capability, App Sandbox entitlement, network recipient
  or Microsoft Store product declaration.

## What 2.4.0 adds

- **Quick dictation to clipboard ([#404](https://github.com/fmadore/Live-translation/pull/404)):** Adds a Store-safe **Dictate** button (`Ctrl+Shift+D` / `⇧⌘D`)
  beside Rehearse. Captures the microphone only using the chosen local (Whisper / Cohere
  Transcribe 2) or cloud engine — including translation into another language — and writes clean
  plain text directly to the system clipboard on **Stop & copy** (`write_clipboard`, operator
  window only, no synthetic typing, no keyboard hook and no Accessibility permission). Captions
  are routed to the operator window alone so dictation never reaches the presentation overlay,
  Zoom sharing, meeting transcript or history.
- **Homebrew cask automation ([#400](https://github.com/fmadore/Live-translation/pull/400)) & Mac App Store live:**
  `release.yml` updates `Casks/live-translation.rb` in `fmadore/homebrew-tap` after publishing;
  Mac App Store 1.16.0 passed review on 21 December 2026 and the README, website and
  [mac-app-store.md](mac-app-store.md) are updated for 2.4.0. Neither affects the Microsoft Store
  package.
- **Privacy policy & Store capabilities:** Unchanged (effective 14 December 2026). No new network
  recipient, MSIX capability, App Sandbox entitlement or product declaration.

## What 2.3.2 changes

- **Fixes only**, on top of 2.3.1 ([#394](https://github.com/fmadore/Live-translation/pull/394),
  [#397](https://github.com/fmadore/Live-translation/pull/397),
  [#398](https://github.com/fmadore/Live-translation/pull/398)). On Windows: the recovery banner now
  appears when a captured app closes, an output disconnects or a microphone disappears; a saved
  output missing at Start reports as a disconnected output consistently; the reconnecting status
  clears once every track recovers; room-microphone echo is kept out of Zoom captions; OpenAI
  subtitles meter by billed completion audio; saved history durations stop advancing after stop;
  and Latin semicolons no longer split Cohere Transcribe sentences.
- Linux logging hooks (`whisper_rs::install_logging_hooks()`), `helper-common` crate extraction,
  `whisper/helper.rs` rename and Node 26 CI/tooling do not change Store-visible capabilities.
- **Privacy policy:** unchanged, effective 14 December 2026. No new network recipient, MSIX
  capability or product declaration.

## What 2.3.1 changes

- **Fixes only**, from the audit of 2.3.0
  ([#380](https://github.com/fmadore/Live-translation/pull/380)). On Windows: the last words of a
  passage and true caption times with Whisper and Cohere, a microphone that no longer reopens every
  few seconds, the real reason when a playback device is lost, the chosen model after an engine
  switch, an overlay that stays click-through, quicker Pause and Stop with OpenAI subtitles, the
  running cost, and right-to-left Pashto and Yiddish.
- The Linux fixes (helpers, keep-awake) do not concern the Store.
- **Privacy policy:** unchanged, effective 14 December 2026. No new network recipient, MSIX
  capability or product declaration.

## What 2.3.0 adds

- **Mid-session Bluetooth and default-device recovery ([#366](https://github.com/fmadore/Live-translation/pull/366)):**
  Resolves the Windows STA-thread `RPC_E_CHANGED_MODE` (`os error -2147417850`) microphone error
  and rebinds default microphone and Windows WASAPI loopback streams in place when Bluetooth
  headphones connect/switch profiles (A2DP ↔ HFP) or the OS default device changes mid-session,
  without interrupting the other audio source.
- **Offline engine resilience ([#364](https://github.com/fmadore/Live-translation/issues/364), [#365](https://github.com/fmadore/Live-translation/pull/365)):**
  Resumable Whisper/Cohere model downloads via HTTP `Range` with a 256 MiB free-space check;
  multi-stretch local Silero speech detection; session keep-awake (`PowerCreateRequest` on
  Windows, released on stop or exit); a 180 s idle local model cache for instant restarts; and
  clean helper shutdown on exit.
- **Cloud subtitles, usage metering and rate-limit handling ([#365](https://github.com/fmadore/Live-translation/pull/365)):**
  Mistral subtitles (Voxtral Realtime 3) accept an optional spoken-language hint across 98 ISO
  639-1 codes; Gemini and Mistral report actual provider usage to the live cost meter; Gemini
  subtitles show the detected language on the live rail and apply automatic RTL layout for Arabic,
  Hebrew, Persian and Urdu; and WebSocket handshakes plus DeepL REST calls honour server
  `Retry-After` delays.
- **Privacy policy:** effective **14 December 2026**, covering Mistral's optional spoken-language
  hint and resumable `.part` files kept locally while a model download is incomplete. No new
  network recipient, MSIX capability or product declaration.

## What 2.2.0 adds

- **Gemini Live Translate — Names and terms ([#348](https://github.com/fmadore/Live-translation/issues/348)):**
  Gemini translation (`gemini-4-live-translate`) now receives the first 100 entries of the
  **Names and terms** list at session start via `setup.systemInstruction`. Reflected in
  *Optional cloud features* and the 11 December 2026 privacy policy.
- **Gemini subtitles — Silero Hybrid VAD pause cuts ([#281](https://github.com/fmadore/Live-translation/issues/281)):**
  Gemini subtitles (`gemini-transcribe-live-1`) now use the bundled local Silero speech-detection
  model to send `audioStreamEnd: true` at real pauses (400 ms after ≥ 1.5 s of speech, tightening
  to 200 ms after 7 s, plus an idle flush for quiet Windows WASAPI loopback), producing cleaner
  sentence-shaped captions without losing words. No new capability or network recipient.
- **Gemini Live Translate — sentence-end and idle turn finalization:**
  `gemini-4-live-translate` now finalizes turns cleanly on sentence-ending translation punctuation
  with a 2.5 s idle fallback, instead of leaving continuous speech stuck in a single interim turn.
- **UI intuitiveness overhaul & saved overlay positions:**
  Reordered setup rail (`01 Mode → 02 Source → 03 Engine → 04 Language`) with collapsible **Second
  caption language**, **Names and terms**, and live-rail **Caption style**; one-click **Saved
  positions** (`overlay.presets`) for multi-monitor switching; one-click profile loading and
  in-place **Update with current setup**; high-salience recovery, fallback and top-of-stage status
  banners; coherent pre-flight heading (**Before you start** vs **Ready when you are**) with
  language-blocker row; preserved audio test across live engine switches; reveal toggle on the
  Zoom caption link; and plain-language copy (System audio, MB). No privacy or capability change.
- **Refreshed Store screenshots (10 per language in EN/FR/DE, `1920×1080`):**
  Replaces the 6-image 1.16.1 set with 10 images covering offline subtitles, overlay, bilingual +
  saved positions, translation engines + Names and terms, live transcript search/markers/break
  notices, Captions in Zoom, appearance, reading, history, and the cloud spending guard.

## What 2.1.1 adds

- **Cloud sessions on quiet system audio and long meetings:** silence keepalives for Gemini (60 s),
  OpenAI (30 s, 24 kHz) and Qwen (15 s); post-speech idle commit for OpenAI Subtitles and 600 ms
  200 ms-aligned silence flush for OpenAI Translate; `noise_reduction` parity on OpenAI Subtitles;
  DashScope idle-timeout and throttling recovery; Mistral mid-session context-window handover;
  paced DeepL handover replay (60 ms / ~1.67× real time); `TurnTimer` disarm and setup-uptime
  accounting ([#349](https://github.com/fmadore/Live-translation/pull/349),
  [#350](https://github.com/fmadore/Live-translation/pull/350)).
- **Offline engines, echo filter and setup:** streaming SHA-256 checks for helper models, Cohere
  helper per-request reset, comma-insensitive echo matching, quoted-delimiter CSV import, bounded
  pastes, clear-confirmation reset and preserved spoken language when switching to OpenAI Subtitles
  ([#349](https://github.com/fmadore/Live-translation/pull/349)).
- **No Store capability, declaration or privacy change:** the 11 December 2026 privacy policy
  stands.

## What 2.1.0 adds

- **Gemini subtitles** move to Google's `gemini-transcribe-live-1` (stable, 10 December 2026), a
  drop-in replacement for `gemini-3.5-transcribe-live`: same languages, cheaper ($0.23–0.38 an
  hour instead of $0.30–0.54). What's new names the model and the rate; the description names
  neither, so it is unchanged there.
- **Rehearse** plays the recording in the spoken language for subtitles
  ([#329](https://github.com/fmadore/Live-translation/pull/329)): one line in What's new.
- **Names and terms** hold up to 1,000 entries (Gemini subtitles take all of them; Mistral,
  OpenAI and Qwen the first 100), added one at a time, pasted as several lines or imported from a
  `.txt` or `.csv` file, and exported to a text file. What's new, the description's
  names-and-terms sentence and the fifth feature line say so.
- **Privacy policy:** effective **11 December 2026**, saying how many entries each engine
  receives and that the files stay on the computer. No new recipient, capability or product
  declaration.

## What 2.0.0 adds

Cohere Transcribe 2 as a second local engine beside Whisper
([#326](https://github.com/fmadore/Live-translation/pull/326)). The listing changes as follows.

- **What's new**, the description and the offline feature line: Cohere Transcribe 2 joins Whisper as a local
  model, more accurate than Whisper's and faster on the processor in 14 languages (English,
  French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean,
  Vietnamese and Arabic). It transcribes only, offline once downloaded, at no cost. The local
  engine is now called *On this computer*.
- **Certification notes:** the package carries a second helper, `transcribe-helper.exe`, beside
  `whisper-vulkan.exe`; the app starts it when a session uses a Cohere model and talks to it over
  its standard input and output. Cohere models download from Hugging Face
  (`handy-computer/cohere-transcribe-2.0-nano-gguf` and `handy-computer/cohere-transcribe-2.0-gguf`)
  only when the user clicks **Download model**, verified like Whisper's.
- **Privacy policy:** effective **9 December 2026**, naming the helper and the downloads.

## What 1.18.2 changes

- The operator window fits small screens at launch, on every system
  ([#321](https://github.com/fmadore/Live-translation/pull/321)). The Linux packages and the
  Linux overlay fix ([#321](https://github.com/fmadore/Live-translation/pull/321),
  [#322](https://github.com/fmadore/Live-translation/pull/322)) do not concern the Microsoft
  Store.

## What 1.18.1 changes

- A rehearsal no longer ticks the pre-flight audio check; the overlay starts along the bottom of
  the primary display until placed; exports say Room and Remote
  ([#318](https://github.com/fmadore/Live-translation/pull/318)). The Mac's overlay over
  full-screen apps ([#317](https://github.com/fmadore/Live-translation/pull/317)) and Settings…
  (⌘,) do not concern the Microsoft Store.

## What 1.18.0 adds

- **Qwen LiveTranslate** ([#302](https://github.com/fmadore/Live-translation/issues/302),
  [#303](https://github.com/fmadore/Live-translation/pull/303),
  [#304](https://github.com/fmadore/Live-translation/pull/304)): Alibaba Cloud Model Studio's
  `qwen3.8-livetranslate-flash-realtime` (Singapore endpoint `dashscope-intl.aliyuncs.com`, text
  captions only, $0.30–0.51/hr confirmed on a live session) joins Gemini, OpenAI, DeepL and
  Whisper under Live translation, covering 60 languages including Chinese, Cantonese, Japanese,
  Korean, Thai, Vietnamese, Indonesian, Malay, Filipino, Hindi, Bengali and Urdu. It needs a
  Singapore Model Studio API key (stored in Credential Manager / Keychain) and sends entered
  names and terms as `translation.corpus.phrases`.

The privacy policy's effective date is **3 December 2026**: it names Alibaba Cloud Model Studio
(Singapore) as a recipient of the audio, the caption language and the names and terms. No
capability, product declaration, MSIX template or `bundle.config.json` change.

### Qwen in the Store copy

Drafted with #304 and applied in the 1.18.0 copy of [store-listing.md](store-listing.md):

- **Descriptions** (English, French, German): the opening paragraph names Qwen (Alibaba Cloud)
  among the keys for live translation; the translation paragraph opens with *78 languages with
  Gemini, 60 with Qwen LiveTranslate (Alibaba Cloud), 42 with DeepL or 13 with OpenAI*, and its
  names-and-terms sentence adds Qwen after OpenAI.
- **Features, cloud translation line** (157, 158 and 166 characters of 200): Gemini, OpenAI,
  DeepL or Qwen.
- **Notes for certification:** *Gemini/OpenAI/DeepL/Qwen translation*; Qwen's Singapore key;
  Qwen among the providers the app asks about once before the first session; and *Qwen receives
  them too; the other translation engines are not sent them* for the names and terms.
- **Partner Center** ([walkthrough](partner-center-walkthrough.md)): *Generative AI* names Qwen
  among the translation engines, and *Personal-information transmission* adds Qwen to the engines
  that receive the names and terms.
- **Screenshots:** none shows the engine list's new Qwen card; no change is needed for the
  submission.

Still to apply, with the first Mac App Store upload that carries Qwen
([mac-app-store.md](mac-app-store.md) keeps the text submitted with 1.16.0, still in review):
the promotional text becomes *Live captions over your slides, calls and videos. Transcribe
offline with Whisper on Apple silicon, or use your own Gemini, OpenAI, DeepL or Qwen key to
translate live.* (168 characters of 170); the description's opening and translation paragraphs
change as on Windows; and the review note's *Google Gemini, OpenAI and DeepL for translation*
adds Qwen.

## What 1.17.1 adds

In the Store since 1.17.1, which also carried 1.17.0:

- **Gemini 4 Live Translate** ([#300](https://github.com/fmadore/Live-translation/pull/300)):
  Gemini translation moves from `gemini-3.5-live-translate-preview` to the stable
  `gemini-4-live-translate`, which Google released on 2 December 2026 as a drop-in upgrade. The
  languages (78), the price ($1.25–2.21 an hour) and the setup do not change, and Google says the
  first translation arrives about twice as fast.
- **Remove asks first** ([#299](https://github.com/fmadore/Live-translation/pull/299)): Remove
  beside a saved API key opens a confirmation; Keep key has the focus.
- **The documentation site** ([#297](https://github.com/fmadore/Live-translation/pull/297)): the
  privacy policy and Zoom guide links open https://live-translation.frederickmadore.com/.

Nothing changed in what is sent or to whom. No capability, product declaration, MSIX template or
`bundle.config.json` change.

## What 1.17.0 adds

- **Text size** ([#283](https://github.com/fmadore/Live-translation/issues/283)): Settings ›
  App › Text size sets the operator window's text at 90, 100, 115, 130 or 150% of Windows'
  own text size, up to 225% in all; the caption overlay keeps its own size.
- **Loudspeakers? in the pre-flight** ([#284](https://github.com/fmadore/Live-translation/pull/284)):
  under Both sources, a reminder row whose button turns on *Leave out the call heard by the room
  mic*, so a call on the room's loudspeakers is not captioned twice. It never blocks Start.

Nothing changes in what is sent or to whom, so the privacy policy keeps its date. No capability,
product declaration, MSIX template or `bundle.config.json` change.

## What 1.16.0 adds

From the [release notes](release-1.16.0.md), user-visible:

- **OpenAI subtitles** ([#251](https://github.com/fmadore/Live-translation/issues/251),
  [#266](https://github.com/fmadore/Live-translation/pull/266)): OpenAI's `gpt-live-transcribe`
  (Realtime transcription) joins Whisper, Mistral (Voxtral) and Gemini under Live subtitles, on
  the same OpenAI key as its translation (no second key), at $0.017 a minute, **$1.02 an hour**
  (OpenAI's pricing, read 23 November 2026). It takes the names and terms (as `keywords`) and the
  chosen spoken language as hints. Sessions last 60 minutes and hand over. Both OpenAI engines
  share one answer to the question asked before audio first goes to a provider.
- **Continue with offline Whisper** ([#248](https://github.com/fmadore/Live-translation/issues/248),
  [#271](https://github.com/fmadore/Live-translation/pull/271)): when a cloud engine ends a source
  mid-session on a key, quota or billing error, or has been reconnecting for 30 seconds, a banner
  offers **Continue with offline Whisper** (or **Continue in the spoken language** when the
  installed model cannot translate or the caption language is not English). The same session
  goes on: same clock, transcript and history entry, with an automatic marker at the switch. One
  click continues every waiting source; **Not now** leaves them. It needs an installed Whisper
  model and a processor that can run Whisper, and is not offered in a rehearsal, the demo or with
  two caption languages. Whisper time costs nothing in the estimate, and nothing new is sent
  anywhere.
- **Gemini subtitles fixed** ([#268](https://github.com/fmadore/Live-translation/pull/268)):
  since 1.4.0, every Gemini Transcribe caption after the first repeated everything said before
  it, because Google's SMART mode sends cumulative finals. The app now uses VERBATIM (from 1.16.1): each
  caption arrives about a second after the speaker pauses, word for word, fillers included (the
  app's own optional filler filter can still hide them on the overlay). Gemini subtitles now take
  a **spoken language** (71 languages, default Detect automatically).
- **OpenAI noise reduction by source** ([#249](https://github.com/fmadore/Live-translation/issues/249)):
  far-field for the microphone, none for system audio, with the OpenAI translation engine.
- **The first words at Start or Resume** are no longer lost on cloud engines: audio captured
  while the connection opens is buffered and sent
  ([#266](https://github.com/fmadore/Live-translation/pull/266)).
- **Fixes** from the 20 November audit and
  [#272](https://github.com/fmadore/Live-translation/pull/272): the echo filter catches
  microphone echoes that only have source text; DeepL (experimental) sends a finished
  sentence's last words without waiting for the next one; Mistral's Pause and Stop no longer
  wait after a forced close; Whisper removes overlaps and loops in Chinese, Japanese and Thai; a
  crashed graphics-processor helper is reported with its cause; an unplugged microphone says so;
  a driver crash in Test audio no longer leaves the test stuck; the overlay comes back when an
  unplugged projector leaves most of it off screen; History restores sessions whose delete
  failed; Stop no longer waits for a Whisper model to finish loading; transcripts holding only
  markers can be saved, recovered and kept in history; the cost estimate stops counting a paused
  track; the overlay uses each track's own caption language (right-to-left included) after a
  switch; reduced motion is fully respected; the German interface says "Overlay" throughout.
- **Security updates**: `url` 2.5.9 and `cookie` 0.18.3 (RustSec advisories).

[store-listing.md](store-listing.md) replaces What's new in each language (OpenAI subtitles
and the offline Whisper fallback first, then the Gemini fix, the first words, and a short list of
fixes) and the certification notes' first paragraph. Each description changes in its fourth
paragraph only: Gemini, Mistral and OpenAI offer cloud subtitles, OpenAI on the same key as its
translation; OpenAI joins the engines that take names and terms; and one new sentence says the
app offers to carry on with offline Whisper in the same session when a cloud engine stops. Two
feature lines change in place, the first (offline Whisper can carry on a session) and the fifth
(cloud subtitles with OpenAI), so the list stays at twenty. The certification notes'
*Optional cloud features* paragraph adds OpenAI subtitles, the consent answer both OpenAI engines
share and the names and terms sent to OpenAI. No capability or product declaration changes: the
MSIX capabilities are still `runFullTrust` and `microphone`, and `AppxManifest.xml.template` and
`bundle.config.json` are unchanged since `v1.15.0`. The privacy policy's effective date is
**23 November 2026**: it names OpenAI as a recipient of subtitle audio, names and terms and the
chosen spoken language, and corrects where names and terms go (Mistral `context_bias`, Gemini
Transcribe `customVocabulary`, OpenAI subtitles `keywords`, local Whisper on the device). The
fallback to offline Whisper sends nothing new.

## What 1.15.0 adds

From the [release notes](release-1.15.0.md) and the
[16 November app review](app-review-2026-11-16.md)
([#227](https://github.com/fmadore/Live-translation/pull/227)), user-visible:

- **Spending guard for cloud engines** (Settings › App › Cloud spending, all off by default):
  pause a session nothing has been captioned in for 5–30 minutes, through the ordinary Pause,
  and say once when the estimated cost or the session's length passes a chosen value. Never
  stops a session.
- **Markers in the transcript**: Add marker (Ctrl+Shift+M) puts a talk's start, a speaker's
  name or a numbered section break into the transcript, its exports and history. Not shown on
  the overlay.
- **Find in the live transcript** (Ctrl+F on the Transcript tab), with highlighted matches and
  the History search's matching.
- **A notice on the overlay for breaks** ("Back soon"), in place of the captions until cleared
  or until captions resume after a pause.
- **System-wide Pause and Show/hide overlay keys** (Settings › App, off by default):
  Ctrl+Alt+Shift+P and Ctrl+Alt+Shift+O work with slides or a meeting app in front, only while
  a session runs. No Start or Stop key. `RegisterHotKey` needs no MSIX capability.
- **Several saved sessions at once** in Transcript history
  ([#231](https://github.com/fmadore/Live-translation/pull/231)): select sessions (or every one
  the search shows), then save them all to a folder or delete them after one confirmation.
  Files go only to the folder the user picks; nothing new is sent or kept, so the privacy
  policy is unchanged.
- **The review's fixes**: four overlay rows that each show a line, with a notice when captions
  are drawn smaller than chosen; DeepL keeping concluded text; the echo filter by session time;
  the pre-flight counting both sources, with a Download button on a first run; and smaller ones
  listed in the release notes.

Not for the Store listing: the **new-version notice** ([#217](https://github.com/fmadore/Live-translation/issues/217))
is for copies installed from GitHub only. Every MSIX has package identity, and the core never
checks from a copy that has one (`src-tauri/src/update.rs`), so a Store copy never shows the
question and never contacts GitHub. The certification notes say so in one sentence, because the
privacy policy describes the check.

[store-listing.md](store-listing.md) replaces What's new in each language and the certification
notes' first paragraph, adds the operator tools to the descriptions' fifth and sixth paragraphs,
and changes three feature lines in place (the fourth, twelfth and fourteenth), so the list stays
at twenty. No capability or product declaration changes: the MSIX capabilities are still
`runFullTrust` and `microphone`, pinned by `src/lib/msixIdentity.test.ts`, and
`AppxManifest.xml.template` and `bundle.config.json` are unchanged since `v1.14.0`. The privacy
policy's effective date is **23 November 2026**. The 16 November version added the check for
new versions (GitHub copies only), the system-wide keys (the app is told of these two
combinations only) and the markers kept with the transcript; the 23 November one only corrects
where the names and terms are used (Gemini Transcribe and local Whisper as well as Mistral),
with nothing new sent, so the listing needs no matching line. 1.14.0 was in the Store before that change was published,
which is harmless: the policy describes features the Store copy either lacks or does not yet have.

## What 1.14.0 adds

From the [release notes](release-1.14.0.md):

- **DeepL** (DeepL Voice API, by DeepL SE, Cologne) as a fourth cloud engine, beside Google
  Gemini, OpenAI and Mistral ([#220](https://github.com/fmadore/Live-translation/pull/220),
  [DeepL notes](deepl-voice-api.md)). It serves live translation only: DeepL hears which
  language is spoken and writes the caption language the operator chooses, in 42 of the app's
  caption languages ([coverage](language-coverage.md)). It needs a paid DeepL API plan, and the
  app refuses a free key (`error.deeplPaidPlan`). The engine picker marks it **experimental**:
  it has not yet run in a live session.
- **Mistral reconnects after a transcription timeout** (code 3804) instead of ending the
  session.
- **The overlay with both sources** in a strip sized for one shows a line in every row instead
  of the Room and Remote labels over empty rows
  ([#221](https://github.com/fmadore/Live-translation/pull/221)), reported from a real Zoom
  meeting with Mistral subtitles.

[store-listing.md](store-listing.md) replaces What's new in each language and the certification
notes' first paragraph, and adds DeepL as planned below. No capability or product declaration
changes: the MSIX capabilities are still `runFullTrust` and `microphone`, and
`AppxManifest.xml.template` and `bundle.config.json` are unchanged since `v1.13.1`.

### DeepL in the listing

Planned with #220, done in the 1.14.0 copy and in the Store since 1.14.0:

- **Descriptions.** The opening paragraph names DeepL with Gemini and OpenAI, under the user's
  own DeepL API key, and says DeepL needs a **paid DeepL API plan**: Voice is not on DeepL's free
  API, and the app refuses a free key (one ending in `:fx`) with its own message. The cloud
  paragraph gives DeepL's 42 languages and says it is experimental. Nothing in the copy suggests
  a free DeepL tier.
- **Features.** The fourth line, on cloud translation, is replaced by one naming Gemini, OpenAI
  or DeepL with the user's own key, with DeepL's paid plan and experimental status; the list
  stays at Partner Center's maximum of twenty.
- **Privacy policy.** Its effective date is **11 November 2026**: DeepL is named as a
  recipient (the audio of the chosen sources while a DeepL session runs, and the caption
  language), with DeepL's privacy policy linked. The question before audio first goes to a
  provider asks about DeepL on its own. 1.13.1 was in the Store before this change was
  published, so the published page names DeepL a few days before the Store package contains it;
  that is harmless.
- **Certification notes.** The first paragraph and the *Optional cloud features* paragraph add
  DeepL: a tester needs a key from a paid DeepL API plan to exercise it, and can see the refusal
  of a free key without one.
- **Keywords.** Not changed: all seven slots are taken. "DeepL" would be named descriptively, as
  the other providers are, if a slot is freed later.

## What 1.13.1 adds

From the [release notes](release-1.13.1.md): mostly the Mac app's fixes from its first run on a
real Mac, which the Windows listing does not mention. Two reach Windows: Stop no longer waits on
local Whisper when an audio device stops answering, and a closed application, an unplugged
output or a missing microphone each get a plain message (`error.applicationClosed`,
`error.outputDisconnected`, `error.micNone`). [store-listing.md](store-listing.md) adds one
sentence on them to the end of What's new in each language and to the certification notes' first
paragraph, and changes the version there to 1.13.1.0. No other field, capability or declaration
changes.

## What 1.13.0 adds

From the [release notes](release-1.13.0.md): Whisper on the graphics processor (a Vulkan helper
on Windows), bundled speech detection, loop and credit filters and Large v3 Turbo
([#208](https://github.com/fmadore/Live-translation/pull/208),
[local Whisper notes](local-whisper.md#graphics-processor)); names and terms for Gemini
Transcribe and Whisper ([#193](https://github.com/fmadore/Live-translation/pull/193)); a
question asked once for each cloud provider before audio is first sent to it (in
[#202](https://github.com/fmadore/Live-translation/pull/202)); the switch that leaves out the
call heard by the room microphone with Both sources
([#212](https://github.com/fmadore/Live-translation/pull/212)); and the fixes of the
[10 November app review](app-review-2026-11-10.md)
([#213](https://github.com/fmadore/Live-translation/pull/213)). The macOS port in the same
release does not reach the Microsoft Store.

## What the submission needs

In the Store since 1.12.0, and kept:

- **Privacy policy (Store Policy 10.5, personal information).** Caption text can contain
  personal information, and Captions in Zoom sends it to Zoom once the user starts sharing. The
  published [privacy policy](privacy.md) describes that flow in *Optional captions in Zoom* and
  in the Zoom line under *Third-party processing*. Sharing is opt-in by construction: nothing is
  sent until the user pastes a link and chooses **Start sharing**, and the dialog says, before
  that button, that caption text goes to Zoom even when Whisper makes it.
- **Notes for certification.** The second paragraph of the notes in
  [store-listing.md](store-listing.md#notes-for-certification) says what Captions in Zoom sends
  and where, that it is off until the user starts it, and how a tester can exercise it (a Zoom
  meeting they host; a free Basic account is enough, confirmed by the maintainer on 27 October
  2026) or skip it (pasting a non-Zoom address, which the app refuses without sending anything).
- **Trademark (Policies 10.1 and 11.2).** Zoom is named only descriptively; the app shows no Zoom
  logo, and neither the screenshots nor the logo use Zoom's artwork. Each description ends with
  "Zoom is a trademark of Zoom Communications, Inc. Live Translation & Subtitles is not affiliated
  with or endorsed by Zoom." in its language. Zoom is not added to the keywords.
- **Descriptions and features.** The Zoom sentences in the overlay, privacy and requirements
  paragraphs, and the twentieth feature line, the most Partner Center allows.

In the Store since 1.13.1 (new in 1.13.0), and kept:

- **A second executable in the package.** `whisper-vulkan.exe` sits beside the app's
  executable. It is part of the same full-trust app, started and stopped only by it, opens no
  network connection, and needs no new capability: it reaches the graphics processor through
  the graphics driver already installed. The certification notes say so.
- **A bundled model.** `models/ggml-silero-v5.1.2.bin` (864 KiB, Silero VAD, MIT) ships in the
  package. The Whisper speech models are still downloaded only at the user's request; Large v3
  Turbo is a new one, about 547 MiB.
- **The question before audio first goes to a cloud provider.** It names the provider, says
  what is sent and under whose terms, gives the privacy policy's address and waits for **Send**;
  **Cancel**, which has the focus, starts nothing. The answer is kept on the device for that
  provider. A certification tester with cloud credentials meets it on the first cloud session,
  so the notes' *Optional cloud features* paragraph describes it.
- **Names and terms to Gemini.** The list now goes to Gemini Transcribe as well as Mistral;
  Whisper keeps it on the PC. The certification notes say so.
- **Privacy policy.** Its effective date was **5 November 2026** for 1.13.0 (now 11 November
  2026, for DeepL), and it covers the macOS
  app, the question before audio first goes to each provider, names and terms for Gemini, and
  the Vulkan helper, which uses only the computer's own memory. It also keeps 1.12.0's Zoom
  sections, so 1.13.0 changed nothing in it.
- **Screenshots.** Retaken from 1.16.1 on 24 November 2026 in all three languages, so they show
  the Live tab, *Zoom captions*, the graphics-processor switch and today's engine cards. See the
  [screenshot plan](store-screenshots/README.md).

No product declaration changes: the purchases-outside-Microsoft-commerce box ticked for 1.11.0
stays ticked, and neither Zoom captions nor anything in 1.13.0 involves a payment. The MSIX
capabilities are unchanged (`runFullTrust` and `microphone`); `AppxManifest.xml.template` and
`bundle.config.json` are unchanged since `v1.12.0`.

## The copy

[store-listing.md](store-listing.md) holds the **2.6.0** Microsoft Store copy in English, French
and German; its top lists what to replace in Partner Center.
[mac-app-store.md](mac-app-store.md) holds the **2.6.0** Mac App Store listing, What's new and App
Review notes.

- [EN/FR/DE Microsoft Store descriptions, What's new, screenshot captions and certification notes](store-listing.md)
- [Mac App Store listing, What's new and App Review notes](mac-app-store.md)
- [Release notes](release-2.6.0.md)
- [Build evidence and acceptance checklist](store-updates.md#release-260-handoff)
- [Names and terms guide](names-and-terms.md)
- [Captions in Zoom guide](zoom-captions.md), which the app's dialog opens
- [Screenshot plan](store-screenshots/README.md)
- [Partner Center walkthrough](partner-center-walkthrough.md)

The open checks from earlier handoffs carry over in [store-updates.md](store-updates.md#release-240-handoff).

Use the normal Store identity: the side-by-side Local Test installation is for feedback, not the
Store submission package.
