# Mac App Store submission

How Live Translation & Subtitles reaches the Mac App Store: what to set up once at Apple and on
GitHub, what to answer in App Store Connect, the listing and review notes, and the steps for each
version. The port itself is described in [macos.md](macos.md); the Microsoft Store's steps are in
[microsoft-store.md](microsoft-store.md). Kalamu went through the same steps first
(`docs/mac-app-store.md` in that repository), with the same team.

## Status

Which version the Mac App Store has, and since when, is in
[Releases](release-notes.md#published-releases). The first was 1.16.0, on 21 December 2026.

**2.7.0** is prepared on 28 December 2026 (replacing 2.6.0, uploaded 22 December 2026). The
What's New and review notes below cover 2.7.0 (including the optional tip jar of 2.5.0 where not
yet submitted, [#203](https://github.com/fmadore/Live-translation/issues/203)). From 2.7.0, the Mac
app declares English, French and German to macOS, so the App Store lists all three languages. What
to check when submitting 2.7.0:

- Attach the three consumable tip products, with their Settings → App review screenshot, if not
  already approved in 2.6.0.
- Ensure the French and German listings (below) are added in App Store Connect.
- Replace the 10 screenshots in each language with the 28 December 2026 set.
- Submit for App Review.

**The listing is in English only.** On 22 December 2026 the store's French and German pages showed
the English text. The French and German listings below are ready to add: in App Store Connect, add
both languages to the version page, then paste each one's texts and upload its screenshots. The
store also gives English as the app's only language, because the app declared no other to macOS up
to 2.6.0; 2.7.0 declares the three.

The listing's primary language is English (U.K.). The store build never checks for new versions;
only the disk image can. The screenshots of 2.7.0 (ten images at 2560 × 1600 in English, French and
German, Light theme, no alpha, retaken 28 December 2026) are in
[store-screenshots/mac](store-screenshots/README.md#mac-app-store). The Mac App Store version is
**free**, with every feature unlocked. From **2.5.0** the store build has an optional StoreKit 2 **tip
jar** of three consumable in-app purchases; the Paid Applications Agreement, App Store Small
Business Program enrolment and all three consumable products are set up in App Store Connect.

What is ready in the repository:

- the sandboxed build: its entitlements (`src-tauri/macos/AppStore.plist` for the app,
  `src-tauri/macos/Helper.plist` with `com.apple.security.inherit` for `transcribe-helper`), the
  store's configuration (`src-tauri/tauri.appstore.conf.json` + `src-tauri/tauri.cohere.conf.json`)
  and the container migration that moves the disk image's data folder into the sandbox
  (`src-tauri/macos/container-migration.plist`);
- a sandboxed variant built and started by the *macOS test build* workflow, on every change to
  `main` and on demand, to try on a Mac before the store build exists;
- the *Mac App Store* workflow's `sandbox` job, which builds the app and `transcribe-helper` with
  the store's configuration, starts it in the sandbox and checks its container and the moved data
  folder, when the store build's files change on `main` and before every upload;
- the question before audio first goes to each cloud provider (Guideline 5.1.2(i)), on every
  system ([decision](decisions/2026-11-05-mac-app-store.md));
- Store-safe quick dictation to clipboard (`write_clipboard` via AppKit `NSPasteboard`, App Sandbox
  safe, no Accessibility or Input Monitoring permission);
- the *Mac App Store* workflow's `upload` job, which signs the helper, the app that `sandbox` built
  and its installer package and uploads them to App Store Connect, without running anything that
  npm or Cargo installed beside the store's certificates;
- no external support link in the store build (App Review Guideline 3.1.1; see
  `src-tauri/src/support.rs`), replaced by an optional StoreKit 2 tip jar of three consumable
  in-app purchases (`src-tauri/src/tips.rs`, `src-tauri/macos/StoreKitBridge.swift`) shown only
  when idle and when StoreKit returns products;
- **US-storefront decision (#203):** the Mac App Store build uses StoreKit in-app tips everywhere
  and never shows the Buy Me a Coffee link, even on the US storefront — avoiding storefront-country
  branching and Apple 3.1.1(a) external-link review friction.
- the privacy policy's macOS, recordings, consent and tip-jar sections (effective 27 December 2026).

Every secret below and the `APPLE_APP_ID` variable (`6831243754`) were set on 5 November 2026.
Build **30** (`v2.4.0`, run `50755969233`) was uploaded and submitted for App Review on 21 December
2026. The same day, the sandboxed build was exercised on an Apple silicon Mac Studio (macOS 27.2) —
covering `transcribe-helper` (Cohere Nano), Whisper Base on Metal, system audio and single-app
capture (QuickTime Player), `.csv` Names and terms import, Markdown export in place, quick
dictation's no-microphone path, full-screen overlay, Gemini bilingual translation (with the
first-use consent dialog) and the 10 updated 1280 × 800 App Store screenshots — and **TestFlight
build 33** (`run 50811677430`) verified the StoreKit 2 tip jar (`$1.99` / `$4.99` / `$9.99`,
Sandbox purchase) and compact export dropdown live ([macos.md](macos.md#third-run-21-december-2026-240-sandboxed)).
The one question that was open, [system audio in the
sandbox](#the-open-question-system-audio-in-the-sandbox), is answered.

## The open question: system audio in the sandbox

**Answered on 11 November 2026: taps work in the App Sandbox.** The sandbox spike (the store's
entitlements, ad hoc signed) captured system audio on an M2 Mac mini on macOS 26 once *System
Audio Recording* was allowed, downloaded a model into its container, reached Gemini and wrote
exports in place ([macOS notes](macos.md#first-run-1011-november-2026)); one-application capture
was also verified inside the App Sandbox on 21 December 2026 (QuickTime Player with Cohere Nano).
What follows is the question as it stood.

System audio and one-application capture use Core Audio process taps
(`src-tauri/src/audio/tap.rs`). Apple documents no entitlement for them and says nothing about
the App Sandbox; developers report both that taps work sandboxed with the microphone
entitlement and that they deliver silence there. One-application capture also reads other
processes' start times (`proc_pidinfo`), which the sandbox may refuse. No runner can grant
*System Audio Recording*, so only a Mac can tell. If taps fail in the store build:

- ship it with microphone capture only, saying so in the listing, and keep system audio in the
  disk image; or
- capture system audio through ScreenCaptureKit, which sandboxed apps use, at the cost of the
  broader *Screen Recording* permission.

## Once: at Apple

In [Certificates, Identifiers & Profiles](https://developer.apple.com/account/resources), with
the team `3HMSG8WB7K`:

1. **Identifier**: an explicit App ID for macOS, bundle ID `io.github.fmadore.live-translation`.
   No capability to tick: the sandbox, the microphone and file access are entitlements.
2. **Certificates**: the *Apple Distribution* and *Mac Installer Distribution* certificates made
   for Kalamu belong to the team and sign any of its apps, so their `.p12` files and passwords
   (in the password manager) are reused. Only if they are lost, make new ones as Kalamu's
   `docs/mac-app-store.md` describes (OpenSSL on Windows, `.p12` with SHA-1/3DES).
3. **Profile**: a *Mac App Store Connect* distribution profile for this App ID and the Apple
   Distribution certificate. Download it; it expires with the certificate.

In [App Store Connect](https://appstoreconnect.apple.com):

4. **API key**: the team key made for Kalamu (*App Manager* role) works for every app of the
   team; reuse its `.p8`, key ID and issuer ID.
5. **Apps → New App**: platform macOS, name `Live Translation & Subtitles`, primary language
   English (U.S.), bundle ID `io.github.fmadore.live-translation`, SKU `live-translation`, full
   access. Then **App Information → General → Apple ID**: the number the upload needs.

Free apps with no in-app purchases need no paid-apps agreement, but enabling the optional tip jar
requires:

6. **Business → Agreements, Tax, and Banking**: sign the **Paid Applications Agreement** and
   complete the tax and banking forms.
7. **App Store Small Business Program**: enrol at
   [developer.apple.com/app-store/small-business-program](https://developer.apple.com/app-store/small-business-program/)
   so Apple's commission is 15% rather than 30%. Apple acts as merchant of record, handles VAT
   and sales tax, and pays out monthly.
8. **App → Monetization → In-App Purchases**: create three **Consumable** products (no extra
   entitlement is needed; In-App Purchase is enabled by default on explicit macOS App IDs; App
   Store Connect allows only alphanumerics, periods and underscores in product IDs, so
   `live_translation` uses an underscore). All three were created in App Store Connect on
   21 December 2026:

   | Tier | Product ID (permanent) | Apple ID | Reference Name | Base price |
   | --- | --- | --- | --- | --- |
   | Small | `io.github.fmadore.live_translation.tip.small` | `6850151942` | Small tip | US$1.99 |
   | Medium | `io.github.fmadore.live_translation.tip.medium` | `6850152843` | Medium tip | US$4.99 |
   | Large | `io.github.fmadore.live_translation.tip.large` | `6850153740` | Large tip | US$9.99 |

   Each product carries English (U.K.), French and German display names and descriptions stating
   the tip is optional and unlocks nothing; attach an App Review screenshot of Settings → App
   showing the tip jar (from TestFlight) to each product and attach all three products to the next
   app version when submitting for review (Apple reviews the first in-app purchases together with
   the app version).

## Once: on GitHub

**Repository secrets** of this repository (Settings → Secrets and variables → Actions), the same
names and, apart from the profile, the same values as Kalamu's:

| Secret | Value |
| --- | --- |
| `APPLE_DISTRIBUTION_CERTIFICATE` | `distribution.p12`, base64 (`base64 -w0 distribution.p12`) |
| `APPLE_DISTRIBUTION_CERTIFICATE_PASSWORD` | its password |
| `APPLE_DISTRIBUTION_IDENTITY` | `Apple Distribution: Frédérick Madore (3HMSG8WB7K)` |
| `APPLE_INSTALLER_CERTIFICATE` | `installer.p12`, base64 |
| `APPLE_INSTALLER_CERTIFICATE_PASSWORD` | its password |
| `APPLE_INSTALLER_IDENTITY` | `3rd Party Mac Developer Installer: Frédérick Madore (3HMSG8WB7K)` |
| `APPLE_PROVISIONING_PROFILE` | **this app's** `.provisionprofile` from step 3, base64 |
| `APPLE_API_KEY_ID` | the API key's ID |
| `APPLE_API_ISSUER` | the issuer ID |
| `APPLE_API_KEY` | the `.p8` file's text |

**Repository variable** (same page, *Variables*): `APPLE_APP_ID`, the app's Apple ID from step 5.
The upload job stops at its first step, naming what is missing.

The disk image in each GitHub release needs the six Developer ID secrets listed in
[macos.md](macos.md#developer-id-secrets).

## Once: in App Store Connect

**Pricing and Availability**: free, all countries and regions.

**App Privacy → Data Types**: *No, we do not collect data from this app.* Apple counts data as
collected when it leaves the device in a way that lets the developer or its partners access it
beyond serving the request. The developer receives nothing: with Whisper or the built-in demo
nothing leaves the Mac; with a cloud engine, audio goes from the Mac to the provider the user
chose, under the user's own account and API key and that provider's terms; caption text goes to
Zoom only when the user starts sharing with a meeting; and optional StoreKit 2 tip-jar purchases
are processed strictly by Apple with on-device verification and no developer backend or analytics
SDK, so *Purchase History* is not collected by the developer. If App Review asks for the providers to be
declared anyway, the cautious answer is *Audio Data* (and *Other User Content* for Zoom
captions), not linked to the user, not used for tracking, purpose *App Functionality*.
**Privacy Policy URL**: `https://live-translation.frederickmadore.com/privacy.html` (from 30 November
2026; the policy's page on GitHub before).

**Age Rating**: answer *None* or *No* to every question: no violence, sexual content, profanity,
drugs, gambling, horror or medical content of the app's own; no unrestricted web access (the
app's only pages are its own; links open in the browser); no user-generated content shared with
others, no messaging or chat; no advertising; no location; no dating. The app captions and
translates speech the user chooses to capture and has no conversational assistant; say so where a
question touches generated content. The expected rating is 4+.

**Export compliance**: answered by the build. `src-tauri/Info.plist` declares
`ITSAppUsesNonExemptEncryption` false (HTTPS and the system's own encryption only).

**Content rights**: *No*: the app contains, shows or accesses no third-party content of its own.

## The listing (English, U.K., for 2.7.0)

Every paragraph is one unwrapped line for pasting. Screenshots must show the Mac app
(Guideline 2.3.3), at one of App Store Connect's Mac sizes (1280 × 800, 1440 × 900, 2560 × 1600
or 2880 × 1800), with no alpha channel. The set for 2.7.0, ten images at 2560 × 1600 in each of
the three languages (retaken 28 December 2026), is in
[store-screenshots/mac](store-screenshots/README.md#mac-app-store): compare it with the app on a
Mac before uploading it.

**Name** (30 characters at most): `Live Translation & Subtitles`

**Subtitle** (30): `Live captions over any app`

**Category**: Productivity; secondary: Education.

**Keywords** (100 characters, commas, no spaces):

```text
captions,subtitles,translate,transcribe,whisper,offline,overlay,meeting,lecture,zoom,accessibility
```

**Promotional text** (170 characters at most):

```text
Live captions over calls, slides, videos and games. Transcribe live speech or recordings offline on Apple silicon, or translate with Gemini, OpenAI, DeepL or Qwen.
```

**What's New in This Version — 2.7.0** (4,000 characters at most):

```text
Offline words as they are spoken:
- With Whisper or Cohere on your Mac, words now appear within a few seconds and refine as each sentence finishes instead of waiting ten seconds or more (switchable under the model).

Recordings, Word export and second display:
- Transcribe local audio and video files (MP3, M4A, MP4, WAV, FLAC, Opus, WebM and more) into timestamped transcripts offline with Whisper or Cohere, with no account or key.
- Export transcripts as formatted Word (.docx) documents, with two caption languages laid out side by side.
- Show captions on a second display, with the same captions or one language on each display.

Test this computer and smoother sessions:
- Test this computer times your downloaded models offline and recommends the best fit for live captions and recordings on your Mac.
- Transcript paragraphs show start times, carried into Word, Markdown and plain-text exports when selected.
- DeepL translates into 48 languages (up from 42) and follows glossaries from your DeepL account (still marked experimental).
- Captions stay readable over white slides, two local Whisper sources take roughly half the memory, and a lost microphone or output offers a button to open System Settings.

On your Mac:
- Single-app capture no longer ends when another app starts playing sound.
- The last row of the first caption and lines in Stable reading are no longer clipped.
- The app now declares English, French and German to macOS.
```

**Description** (4,000 characters at most):

```text
Follow any meeting, lecture, video call or slide deck with live captions right where people look. Live Translation & Subtitles transcribes live speech — and local audio or video recordings — on your Mac with Whisper or Cohere Transcribe 2: download a model once and run offline, with no account or subscription. Whisper also translates into English offline. For other languages, use your own Google Gemini, OpenAI, DeepL or Qwen (Alibaba Cloud) API key for live cloud translation (provider charges may apply; DeepL needs a paid API plan).

Captions float in a transparent, click-through overlay over calls, slides, videos, games or full-screen apps across every Space, without injecting anything into the app underneath. Save up to six named positions to switch displays in one click, or show captions on a second display in the same language or a second language. Capture a microphone, system audio, a single app, or microphone and system audio together. In Zoom, send one language into Zoom's caption bar with the host's API token — nothing for attendees to install.

Offline, choose Whisper (Tiny 31 MiB, Base 57 MiB, Small 182 MiB or Large v3 Turbo 547 MiB) across 99 languages or auto-detection on your Mac's GPU via Metal, or Cohere Transcribe Nano (503 MiB) / 2B (1,340 MiB) on the CPU for higher transcription accuracy in 14 languages (English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese, Arabic). Words appear as they are spoken and refine as each sentence finishes, and Test this computer times your models offline to recommend the best fit. Resumable downloads, a 3-minute cache and local speech detection keep offline sessions responsive and quiet over silence. Whisper translates all 99 languages into English with Small (Large v3 Turbo transcribes only). Otherwise, translate live into 78 languages with Gemini, 60 with Qwen, 48 with DeepL (experimental, with account glossaries) or 13 with OpenAI, up to two languages at once. Gemini, Mistral and OpenAI also offer cloud subtitles. Add up to 1,000 names and terms (.txt/.csv import) for accurate spelling. If a cloud engine stops, one click switches to offline Whisper or Cohere in the same session.

Tailor the overlay to the room: typeface, size, colours, backing, duration and pace (Fit window, Compact or Stable reading), right-to-left scripts, meeting profiles, break notices ("Back soon"), operator text size, optional global shortcuts and a cloud spending guard.

Search the timestamped live transcript, drop markers, transcribe local recordings (MP3, M4A, MP4, WAV, FLAC, Opus, WebM), copy or export as Word (.docx, two languages side by side), Markdown, plain text, SRT or WebVTT, and keep optional local history. Need a quick note? Press Dictate (⇧⌘D) to speak with any local or cloud engine and copy clean plain text straight to the clipboard without touching the overlay or transcript.

With Whisper or Cohere, audio and recordings stay on your Mac. Cloud engines stream straight to your chosen provider after a per-provider permission prompt, and keys stay in the macOS Keychain. The developer receives no audio, keys, transcripts or telemetry. Every feature is free; optional tips in Settings support development and unlock nothing.

Interface in English, French or German regardless of caption language, plus a setup-free English/French demo.

Requires Apple silicon and macOS 15+. macOS asks for Microphone and System Audio Recording on first use; no screen content is ever recorded. Single-app capture includes helper processes and notifications. Zoom sharing requires host-enabled manual captions and third-party API tokens.

Zoom is a trademark of Zoom Communications, Inc. Live Translation & Subtitles is not affiliated with or endorsed by Zoom.
```

**Support URL**: `https://github.com/fmadore/Live-translation/issues`. **Marketing URL**:
`https://live-translation.frederickmadore.com/` (from 30 November 2026;
`https://fmadore.github.io/Live-translation/` from 1.16.0, the GitHub repository before). Both
URLs are changed in App Store Connect by hand; the old addresses redirect to the new domain.

### Français (France)

**Nom** (30 caractères max.) : `Live Translation & Subtitles`

**Sous-titre** (30 caractères max.) : `Sous-titres sur vos fenêtres`

**Mots-clés** (100 caractères max., virgules, sans espaces) :

```text
sous-titres,traduction,transcription,whisper,hors-ligne,réunion,conférence,zoom,accessibilité,micro
```

**Texte promotionnel** (170 caractères max.) :

```text
Sous-titres sur vos appels, diapos, vidéos et jeux. Transcrivez en direct ou un fichier hors ligne sur Apple Silicon, ou traduisez avec Gemini, OpenAI, DeepL ou Qwen.
```

**Nouveautés de cette version — 2.7.0** (4 000 caractères max.) :

```text
Mots hors ligne au fil de la parole :
- Avec Whisper ou Cohere sur votre Mac, les premiers mots apparaissent en quelques secondes et s’affinent pendant la phrase au lieu d’attendre dix secondes ou plus (désactivable sous le modèle).

Enregistrements, export Word et second écran :
- Transcrivez hors ligne vos fichiers audio et vidéo (MP3, M4A, MP4, WAV, FLAC, Opus, WebM et d’autres) en transcription horodatée avec Whisper ou Cohere, sans compte ni clé.
- Exportez vos transcriptions en document Word (.docx), avec deux langues côte à côte.
- Affichez les sous-titres sur un second écran, dans la même langue ou une langue par écran.

Tester cet ordinateur et fiabilité :
- Tester cet ordinateur chronomètre vos modèles téléchargés hors ligne et recommande le meilleur choix en direct et pour vos enregistrements.
- La transcription affiche les heures de début, conservées en Word, Markdown et texte brut.
- DeepL traduit vers 48 langues (contre 42) et suit les glossaires de votre compte DeepL (toujours expérimental).
- Les sous-titres restent lisibles sur diapositive blanche, deux sources Whisper consomment environ moitié moins de mémoire, et un micro ou une sortie perdue propose d’ouvrir Réglages Système.

Sur votre Mac :
- La capture d’une seule application ne s’arrête plus quand une autre commence à jouer du son.
- La dernière ligne du premier sous-titre et les lignes de Lecture stable ne sont plus coupées.
- L’application déclare désormais le français, l’anglais et l’allemand à macOS.
```

**Description** (4 000 caractères max.) :

```text
Suivez réunions, cours, appels vidéo et diaporamas avec des sous-titres en direct là où porte le regard. Live Translation & Subtitles transcrit la parole en direct — et vos enregistrements audio ou vidéo — sur votre Mac avec Whisper ou Cohere Transcribe 2 : téléchargez un modèle une fois, puis travaillez hors ligne, sans compte ni abonnement. Whisper traduit aussi vers l’anglais hors ligne. Pour d’autres langues, utilisez votre clé API Google Gemini, OpenAI, DeepL ou Qwen (Alibaba Cloud) ; les fournisseurs facturent l’usage et DeepL exige un forfait payant.

Les sous-titres flottent dans une surimpression transparente et traversable aux clics sur vos appels, diapos, vidéos, jeux ou apps plein écran dans tous les Spaces, sans rien injecter dans l’app. Enregistrez six positions pour changer d’écran en un clic, ou affichez les sous-titres sur un second écran (même langue ou seconde langue). Captez un micro, l’audio système, une seule app, ou micro et audio système ensemble. Dans Zoom, envoyez une langue dans la barre intégrée via le jeton d’API de l’organisateur, sans rien à installer pour les participants.

Hors ligne, choisissez Whisper (Tiny 31 Mio, Base 57 Mio, Small 182 Mio ou Large v3 Turbo 547 Mio) sur 99 langues ou détection auto sur GPU via Metal, ou Cohere Transcribe Nano (503 Mio) / 2B (1 340 Mio) sur processeur pour une précision accrue en 14 langues (allemand, anglais, arabe, chinois, coréen, espagnol, français, grec, italien, japonais, néerlandais, polonais, portugais, vietnamien ; transcription seule). Les mots s’affichent au fil de la parole puis s’affinent, et Tester cet ordinateur chronomètre vos modèles hors ligne. Reprise des téléchargements, cache de 3 min et détection vocale locale évitent le texte parasite. Whisper traduit ses 99 langues vers l’anglais avec Small (Large v3 Turbo transcrit seulement). Sinon, traduisez en direct vers 78 langues avec Gemini, 60 avec Qwen, 48 avec DeepL (expérimental, glossaires inclus) ou 13 avec OpenAI, jusqu’à deux langues à la fois. Gemini, Mistral et OpenAI offrent aussi des sous-titres cloud. Ajoutez jusqu’à 1 000 noms et termes (.txt/.csv) pour les noms propres. Si un moteur cloud s’arrête, un clic bascule sur Whisper ou Cohere hors ligne dans la même séance.

Réglez police, taille, couleurs, fond, durée et rythme (Adapter à la fenêtre, Compact, Lecture stable), écritures droite-gauche, profils, messages de pause, taille du texte, raccourcis globaux et garde-fou cloud.

Cherchez dans la transcription horodatée, posez des repères, transcrivez des enregistrements (MP3, M4A, MP4, WAV, FLAC, Opus, WebM), copiez ou exportez en Word (.docx, deux langues côte à côte), Markdown, texte, SRT ou WebVTT, avec historique local facultatif. Pour une note rapide, appuyez sur Dicter (⇧⌘D) afin de dicter avec tout moteur et copier le texte brut dans le presse-papiers sans toucher à la surimpression ni à la transcription.

Avec Whisper ou Cohere, audio et fichiers restent sur votre Mac. Les moteurs cloud demandent votre accord avant le premier envoi par fournisseur ; les clés restent dans le trousseau macOS. Aucun audio, clé, transcription ni télémétrie n’est envoyé au développeur. Tout est gratuit ; des pourboires facultatifs dans Réglages soutiennent le projet sans rien débloquer.

Interface en français, anglais ou allemand quelle que soit la langue des sous-titres, avec démo FR/EN sans configuration.

Nécessite Apple Silicon et macOS 15+. macOS demande Microphone et Enregistrement de l’audio du système, sans jamais enregistrer l’écran. La capture d’une app inclut ses processus auxiliaires et notifications. Le partage Zoom exige sous-titrage manuel et jetons tiers activés par l’organisateur.

Zoom est une marque de Zoom Communications, Inc. Live Translation & Subtitles n’est ni affiliée à Zoom ni approuvée par Zoom.
```

### Deutsch (Deutschland)

**Name** (maximal 30 Zeichen): `Live Translation & Subtitles`

**Untertitel** (maximal 30 Zeichen): `Live-Untertitel über jeder App`

**Schlüsselwörter** (maximal 100 Zeichen, Kommas, keine Leerzeichen):

```text
untertitel,übersetzung,transkription,whisper,offline,overlay,meeting,vortrag,zoom,barrierefreiheit
```

**Werbetext** (maximal 170 Zeichen):

```text
Live-Untertitel über Anrufen, Folien, Videos und Spielen. Live oder Aufnahmen offline auf Apple Silicon transkribieren, oder mit Gemini, OpenAI, DeepL oder Qwen.
```

**Neu in dieser Version — 2.7.0** (maximal 4.000 Zeichen):

```text
Offline-Wörter schon beim Sprechen:
- Mit Whisper oder Cohere auf Ihrem Mac erscheinen erste Wörter nach wenigen Sekunden und werden am Satzende verfeinert, statt zehn Sekunden oder länger zu warten (unter dem Modell abschaltbar).

Aufnahmen, Word-Export und zweiter Bildschirm:
- Transkribieren Sie lokale Audio- und Videodateien (MP3, M4A, MP4, WAV, FLAC, Opus, WebM u. a.) offline mit Whisper oder Cohere in zeitcodierte Transkripte, ohne Konto oder Schlüssel.
- Exportieren Sie Transkripte als formatierte Word-Dokumente (.docx) mit zweisprachiger Tabelle nebeneinander.
- Zeigen Sie Untertitel auf einem zweiten Bildschirm an – in derselben Sprache oder je Bildschirm eine Sprache.

Diesen Computer testen und stabilere Sitzungen:
- Diesen Computer testen misst Ihre geladenen Modelle offline und empfiehlt die beste Wahl für Live-Untertitel und Aufnahmen.
- Absätze im Transkript zeigen Startzeiten, die optional in Word, Markdown und Text übernommen werden.
- DeepL übersetzt jetzt in 48 Sprachen (statt 42) und nutzt Glossare aus Ihrem DeepL-Konto (weiterhin experimentell).
- Untertitel bleiben über weißen Folien lesbar, zwei lokale Whisper-Quellen brauchen etwa halb so viel Speicher, und ein verlorenes Audiogerät öffnet direkt die Systemeinstellungen.

Auf Ihrem Mac:
- Die Aufnahme einer einzelnen App endet nicht mehr, wenn eine andere App Ton abspielt.
- Die letzte Zeile des ersten Untertitels und Zeilen im Ruhigen Lesemodus werden nicht mehr abgeschnitten.
- Die App meldet macOS jetzt Deutsch, Englisch und Französisch als unterstützte Sprachen.
```

**Beschreibung** (maximal 4.000 Zeichen):

```text
Verfolgen Sie Meetings, Vorträge, Videoanrufe und Folien mit Live-Untertiteln direkt im Blickfeld. Live Translation & Subtitles transkribiert Live-Sprache – und lokale Audio- oder Videoaufnahmen – auf Ihrem Mac mit Whisper oder Cohere Transcribe 2: einmal laden und offline nutzen, ohne Konto oder Abo. Whisper übersetzt auch offline ins Englische. Für andere Sprachen nutzen Sie Ihren eigenen API-Schlüssel von Google Gemini, OpenAI, DeepL oder Qwen (Alibaba Cloud); es gelten Anbietertarife, und DeepL verlangt einen kostenpflichtigen Tarif.

Untertitel schweben in einem transparenten, klickdurchlässigen Overlay über Anrufen, Folien, Videos, Spielen oder Vollbild-Apps in allen Spaces, ohne in die App einzugreifen. Speichern Sie sechs Positionen für den Bildschirmwechsel per Klick oder zeigen Sie Untertitel auf einem zweiten Bildschirm an (dieselbe oder eine zweite Sprache). Erfassen Sie Mikrofon, Systemaudio, eine einzelne App oder beides zusammen. In Zoom senden Sie eine Sprache über den Host-API-Token direkt in Zooms Untertitelleiste – ohne Installation für Teilnehmende.

Offline wählen Sie Whisper (Tiny 31 MiB, Base 57 MiB, Small 182 MiB, Large v3 Turbo 547 MiB) für 99 Sprachen oder automatische Erkennung auf der Mac-GPU per Metal, oder Cohere Transcribe Nano (503 MiB) / 2B (1.340 MiB) auf der CPU für höhere Genauigkeit in 14 Sprachen (Arabisch, Chinesisch, Deutsch, Englisch, Französisch, Griechisch, Italienisch, Japanisch, Koreanisch, Niederländisch, Polnisch, Portugiesisch, Spanisch, Vietnamesisch; nur Transkription). Erste Wörter erscheinen beim Sprechen und werden verfeinert, und Diesen Computer testen misst Ihre Modelle offline. Fortsetzbare Downloads, 3-Minuten-Cache und lokale Spracherkennung halten Pausen ruhig. Whisper übersetzt alle 99 Sprachen ins Englische mit Small (Large v3 Turbo transkribiert nur). Sonst übersetzen Sie live in 78 Sprachen mit Gemini, 60 mit Qwen, 48 mit DeepL (experimentell, mit Kontoglossaren) oder 13 mit OpenAI, bis zu zwei Sprachen gleichzeitig. Gemini, Mistral und OpenAI bieten auch Cloud-Untertitel. Bis zu 1.000 eigene Namen und Begriffe (.txt/.csv) sichern Eigennamen. Stoppt eine Cloud-Engine, wechselt ein Klick in derselben Sitzung zu Offline-Whisper oder Cohere.

Anpassbar: Schrift, Größe, Farben, Hintergrund, Dauer und Tempo (An Fenster anpassen, Kompakt, Ruhiger Lesemodus), Rechts-nach-links-Schriften, Profile, Pausenhinweise, Textgröße, optionale globale Kürzel und Cloud-Kostenbremse.

Durchsuchen Sie das zeitcodierte Transkript, setzen Sie Marken, transkribieren Sie lokale Aufnahmen (MP3, M4A, MP4, WAV, FLAC, Opus, WebM), kopieren oder exportieren Sie als Word (.docx, zweisprachig nebeneinander), Markdown, Text, SRT oder WebVTT, mit optionalem lokalem Verlauf. Für schnelle Notizen drücken Sie Diktieren (⇧⌘D), sprechen mit beliebiger Engine ins Mikrofon und kopieren reinen Text direkt in die Zwischenablage, ohne Overlay oder Transkript zu berühren.

Mit Whisper oder Cohere verlassen weder Audio noch Aufnahmen Ihren Mac. Cloud-Engines fragen vor dem ersten Versand je Anbieter um Erlaubnis; Schlüssel bleiben im macOS-Schlüsselbund. Der Entwickler erhält weder Audio noch Schlüssel, Transkripte oder Telemetrie. Alle Funktionen sind kostenlos; freiwillige Trinkgelder in den Einstellungen schalten nichts frei.

Oberfläche auf Deutsch, Englisch oder Französisch unabhängig von der Untertitelsprache, plus einrichtungsfreie Demo auf Englisch und Französisch.

Erfordert Apple Silicon und macOS 15+. macOS fragt beim ersten Einsatz nach Mikrofon und Systemaudioaufnahme, niemals nach Bildschirminhalten. Einzel-App-Aufnahme umfasst Hilfsprozesse und Mitteilungen. Für Zoom muss der Host manuelle Untertitel und Drittanbieter-Token aktivieren.

Zoom ist eine Marke von Zoom Communications, Inc. Live Translation & Subtitles ist nicht mit Zoom verbunden und wird nicht von Zoom unterstützt.
```

## Review notes

Paste into *App Review Information → Notes* (4,000 characters at most). A test key with a low
spending cap may go in the review fields, never in the listing.

```text
Live Translation & Subtitles 2.7.0 puts live captions over other apps. Free, no account, no paywall; an optional StoreKit 2 tip jar in Settings unlocks nothing.

What changed in 2.7.0:
- Transcribe a recording: users can pick any local audio or video file via the standard open panel and transcribe it completely offline with Whisper or Cohere (no new entitlement; reads only the chosen file).
- Word (.docx) export with headings, timestamps and side-by-side bilingual tables; optional captions on a second display.
- Live early words as speech happens for offline Whisper and Cohere (switchable), plus Test this computer (offline benchmark on a bundled recording).
- DeepL supports 48 languages and optional account glossaries (still experimental).
- macOS fixes: single-app capture continues when other apps play sound, Stable reading / first-caption clipping fixed, app declares EN/FR/DE, and privacy policy updated effective 27 December 2026. No new permission, entitlement or network recipient.

Bundled helper: Cohere Transcribe 2 runs in Contents/MacOS/transcribe-helper, signed with app-sandbox and inherit, launched on demand over stdin/stdout only, with no network access.
Quick dictation (Dictate beside Rehearse, or Shift-Command-D) captures the microphone, keeps the text in the operator window and writes plain text on Stop & copy via AppKit NSPasteboard. It never reads the clipboard, simulates typing, or needs Accessibility or Input Monitoring.

Real speech recognition without any account or API key:
1. Open the app. Under Subtitles > On this computer, download Whisper Tiny (~31 MiB) or Base (~57 MiB) — or Cohere Nano (~503 MiB) to test transcribe-helper. Weights are data for built-in recognizers, downloaded over HTTPS from Hugging Face and SHA-256 verified; no code is downloaded. Whisper uses Metal (or CPU switch), Cohere uses CPU via transcribe-helper, and bundled Silero VAD skips silence.
2. Choose System audio and Start (or click Rehearse to play a bundled recording with no audio device). Allow System Audio Recording (sound only, never screen). Captions appear in the operator window and overlay.
3. Optional recording test: under Where the audio comes from, click Transcribe a recording…, choose any audio file, and click Transcribe.
4. Or choose a microphone (or click Dictate for clipboard dictation): macOS asks for microphone access.
5. Stop, then export as Word (.docx), text, Markdown, SRT or WebVTT with the Save panel.

Setup-free check without audio: choose Built-in demo and click Start demo subtitles. It plays a prepared English or French script through the overlay, timer, meter and export without capturing audio, and says so on screen.

Optional cloud engines (Gemini, OpenAI, DeepL and Qwen for translation; Gemini, Mistral and OpenAI for subtitles) use the user's own API key in the macOS Keychain; audio streams directly to that provider under the user's account. DeepL (experimental) requires a paid API plan; free keys (:fx) are refused locally. Qwen uses a Singapore Model Studio key. Before first use with each provider, the app asks permission, naming the provider, what is sent (including what Google or Mistral may do with audio), and https://live-translation.frederickmadore.com/privacy.html; Cancel sends nothing. If a cloud source fails mid-session, a banner offers switching to offline Whisper or Cohere (never automatic). The app sells no access and the developer receives nothing.

Optional system-wide keys (Settings > App, off by default): Control-Option-Shift-P pauses captions and Control-Option-Shift-O toggles the overlay via Carbon RegisterEventHotKey only while a session runs (no Accessibility or Input Monitoring permission).

Public AppKit overlay only (borderless transparent non-activating panel across every Space/full-screen app, click-through while captions run). No update checks and no external donation link.
```

## Each version

1. **Release it as usual** (the release workflow builds the Windows packages, the notarised disk
   image, the Homebrew cask update and the Linux packages). The store build reads the version from
   `src-tauri/tauri.conf.json`.
2. **Upload**: Actions → *Mac App Store* → *Run workflow*, on the tag (e.g. `v2.6.0`), with
   *upload* ticked. It builds the sandboxed app and `transcribe-helper` and checks that the app
   starts in its container, then signs that same build and its package, validates and uploads. The
   build number is the workflow's run number and attempt (`40.1`, then `40.2` if that run is started
   again), which always rises, as App Store Connect requires.
3. **Wait for processing**: the build appears under TestFlight within about an hour, or App Store
   Connect emails the reason it was refused.
4. **TestFlight on a real Mac** (recommended whenever sandboxed helpers, StoreKit or file/clipboard flows
   change), with the sandbox part of the checklist in
   [macos.md](macos.md#part-b-the-sandboxed-app), plus: Cohere `transcribe-helper`, `.txt`/`.csv`
   Names and terms import, quick dictation (`⇧⌘D`), the data folder moved from the disk image's
   version, no external Buy Me a Coffee link, and the StoreKit 2 tip jar with a Sandbox Apple
   Account (purchase completes and shows thank-you; cancelling leaves nothing changed; Ask to Buy
   stays pending and shows thank-you once approved; offline or restricted payments hides the
   section; and the direct disk image still shows Buy Me a Coffee with no tips).
5. **The version page**: in App Store Connect, create the new macOS version (e.g. **2.6.0**),
   choose the uploaded build, attach the three consumable tip products on the version page (first
   time IAPs are reviewed), paste the updated promotional text, What's New, description and review
   notes above, and confirm the 10 screenshots and URLs.
6. **Submit for review**, release once approved, and write the date in the version's row of
   [Releases](release-notes.md#published-releases) once the store's page shows it.

## What App Review may question

- **Downloaded models (2.4.5(iv), 2.5.2).** Whisper and Cohere models are downloaded from Settings:
  weights for the recognizers in the reviewed build, not code. The review notes say so. If refused,
  the fallback is to bundle the Tiny model in the store build. The speech-detection model (Silero
  VAD, 864 KiB) is already bundled, in `Contents/Resources/models/`.
- **Bundled helper (`transcribe-helper`, 2.4.5).** `Contents/MacOS/transcribe-helper` is signed
  with `src-tauri/macos/Helper.plist` (`com.apple.security.app-sandbox` and
  `com.apple.security.inherit`) so it inherits the app's sandbox, runs only while a Cohere session
  is active, exchanges audio/text over stdin/stdout and opens no network connection.
- **Quick dictation clipboard write (`write_clipboard`, 2.4.5).** Uses AppKit `NSPasteboard` to
  write plain UTF-8 text when the user clicks Stop & copy; never reads the clipboard, never
  simulates keystrokes and needs no Accessibility or Input Monitoring permission.
- **Bring-your-own keys and third-party AI (5.1.2(i)).** Before the first session or rehearsal
  with each provider, the app asks, names the provider and what is sent, and gives the privacy
  policy's address, as Kalamu does; the review notes point to it.
- **The overlay (2.4.5, 4).** Public AppKit only; it never takes focus while captions run.
- **System-wide shortcuts (2.4.5, 5.1.1).** The opt-in Pause and Show/hide overlay keys (⌃⌥⇧P,
  ⌃⌥⇧O; off by default, held only while a session runs) use Carbon's `RegisterEventHotKey`
  through `tauri-plugin-global-shortcut` 2.4 and `global-hotkey` 0.8, read in their source
  (`global-hotkey`'s `platform_impl/macos`): an application event handler and a registered hot
  key, which needs no entitlement, no Accessibility and no Input Monitoring permission, and is
  available in the App Sandbox. The crate's `CGEventTap`, which would need Input Monitoring, is
  used only for media keys, which the app never registers.
- **Screenshots (2.3.3)** must show the Mac app.
- **Privacy manifest** (`PrivacyInfo.xcprivacy`): not required for 1.16.0; the upload's validation
  names it if App Store Connect later adds one for a dependency.
