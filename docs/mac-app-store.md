# Mac App Store submission

How Live Translation & Subtitles reaches the Mac App Store: what to set up once at Apple and on
GitHub, what to answer in App Store Connect, the listing and review notes, and the steps for each
version. The port itself is described in [macos.md](macos.md); the Microsoft Store's steps are in
[microsoft-store.md](microsoft-store.md). Kalamu went through the same steps first
(`docs/mac-app-store.md` in that repository), with the same team.

## Status (21 December 2026)

**1.16.0 (build 9) passed App Review and is live on the
[Mac App Store](https://apps.apple.com/us/app/live-translation-subtitles/id6831243754)** as of
21 December 2026 (submitted 23 November 2026, replacing 1.13.1 which had waited unanswered since
11 November and was withdrawn). **2.4.0 (build 30) was submitted for App Review on 21 December 2026**
(uploaded from tag `v2.4.0` via *Mac App Store*
[run 50755969233](https://github.com/fmadore/Live-translation/actions/runs/50755969233)), and
**TestFlight build 33** (`main`, [run 50811677430](https://github.com/fmadore/Live-translation/actions/runs/50811677430))
verified the optional StoreKit 2 tip jar live on macOS 27.2 on 21 December 2026. **2.5.0 is now
prepared** to supersede or follow 2.4.0 on the Mac App Store, bringing every release from 1.17.0
through 2.5.0 to Mac App Store users: Cohere Transcribe 2 (Nano and 2B via the sandboxed
`transcribe-helper`), Qwen LiveTranslate (Alibaba Cloud, 60 languages), quick dictation to clipboard
(`⇧⌘D`), up to 1,000 Names and terms with file import/export, the redesigned operator interface with
one-click saved overlay positions and profile updates, Gemini 4 Live Translate and Gemini Transcribe
Live 1 with local Silero pause detection, resumable model downloads with free-space checks, session
keep-awake, operator window text size (`Settings → App → Text size`), `Settings…` (`⌘,`) in the
application menu, the macOS full-screen overlay fix (`tao` 0.37.3), device-loss recovery banners,
Zoom echo suppression, consistent compact transcript export-format dropdown styling, a five-second
System Audio Recording stall hint, and the optional StoreKit 2 tip jar
([#203](https://github.com/fmadore/Live-translation/issues/203)).

The listing's primary language is English (U.K.). The promotional text, What's New, description and
review notes below are updated for **2.5.0**. The store build never checks for new versions; only
the disk image can. The screenshots for the release after 2.5.0 (ten images at 2560 × 1600 in
English, French and German, Light theme, no alpha) are in
[store-screenshots/mac](store-screenshots/README.md#mac-app-store); a 2.5.0 submission takes the
English ones of 2.4.0, at the tag `v2.5.0`. The 5 November 2026
upload is a 1.12-era build: do not submit it. The Mac App Store version remains **free**, with
every feature unlocked. Starting in **2.5.0**, the store build includes an optional StoreKit 2 **tip
jar** of three consumable in-app purchases ([#203](https://github.com/fmadore/Live-translation/issues/203));
the Paid Applications Agreement, App Store Small Business Program enrolment and all three consumable
products are set up in App Store Connect.

What is ready in the repository:

- the sandboxed build: its entitlements (`src-tauri/macos/AppStore.plist` for the app,
  `src-tauri/macos/Helper.plist` with `com.apple.security.inherit` for `transcribe-helper`), the
  store's configuration (`src-tauri/tauri.appstore.conf.json` + `src-tauri/tauri.cohere.conf.json`)
  and the container migration that moves the disk image's data folder into the sandbox
  (`src-tauri/macos/container-migration.plist`);
- a sandboxed variant built and started on every push by the *macOS test build* workflow, to
  try on a Mac before the store build exists;
- the *Mac App Store* workflow's `sandbox` job, which builds the app and `transcribe-helper` with
  the store's configuration, starts it in the sandbox and checks its container and the moved data
  folder, on pull requests that touch the store build and before every upload;
- the question before audio first goes to each cloud provider (Guideline 5.1.2(i)), on every
  system ([decision](decisions/2026-11-05-mac-app-store.md));
- Store-safe quick dictation to clipboard (`write_clipboard` via AppKit `NSPasteboard`, App Sandbox
  safe, no Accessibility or Input Monitoring permission);
- the *Mac App Store* workflow, which signs the helper, the app and its installer package and
  uploads them to App Store Connect;
- no external support link in the store build (App Review Guideline 3.1.1; see
  `src-tauri/src/support.rs`), replaced by an optional StoreKit 2 tip jar of three consumable
  in-app purchases (`src-tauri/src/tips.rs`, `src-tauri/macos/StoreKitBridge.swift`) shown only
  when idle and when StoreKit returns products;
- **US-storefront decision (#203):** the Mac App Store build uses StoreKit in-app tips everywhere
  and never shows the Buy Me a Coffee link, even on the US storefront — avoiding storefront-country
  branching and Apple 3.1.1(a) external-link review friction.
- the privacy policy's macOS and tip-jar sections (updated 21 December 2026).

Every secret below and the `APPLE_APP_ID` variable (`6831243754`) were set on 5 November 2026.
Build **30** (`v2.4.0`, run `50755969233`) was uploaded and submitted for App Review on 21 December
2026. The same day, the sandboxed build was exercised on an Apple silicon Mac Studio (macOS 27.2) —
covering `transcribe-helper` (Cohere Nano), Whisper Base on Metal, system audio and single-app
capture (QuickTime Player), `.csv` Names and terms import, Markdown export in place, quick
dictation's no-microphone path, full-screen overlay, Gemini bilingual translation (with the
first-use consent dialog) and the 10 updated 1280 × 800 App Store screenshots — and **TestFlight
build 33** (`run 50811677430`) verified the StoreKit 2 tip jar (`$1.99` / `$4.99` / `$9.99`,
Sandbox purchase) and compact export dropdown live ([macos.md](macos.md#third-run-21-december-2026-240-sandboxed)).
What remains for **2.5.0**: upload from tag `v2.5.0`, attach the three consumable tip products
(with their Settings → App review screenshot) and the 10 refreshed screenshots in App Store Connect,
and submit for App Review. The one question that was open,
[system audio in the sandbox](#the-open-question-system-audio-in-the-sandbox), is answered.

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

## The listing (English, U.K., for 2.5.0)

Every paragraph is one unwrapped line for pasting. Screenshots must show the Mac app
(Guideline 2.3.3), at one of App Store Connect's Mac sizes (1280 × 800, 1440 × 900, 2560 × 1600
or 2880 × 1800), with no alpha channel. The set for the release after 2.5.0, ten images at 2560 × 1600 in each of
the three languages, is in [store-screenshots/mac](store-screenshots/README.md#mac-app-store):
compare it with the app on a Mac before uploading it.

**Name** (30 characters at most): `Live Translation & Subtitles`

**Subtitle** (30): `Live captions over any app`

**Category**: Productivity; secondary: Education.

**Keywords** (100 characters, commas, no spaces):

```text
captions,subtitles,translate,transcribe,whisper,offline,overlay,meeting,lecture,zoom,accessibility
```

**Promotional text** (170 characters at most; 169 used):

```text
Live captions over calls, slides, videos and games. Transcribe offline with Whisper or Cohere on Apple silicon, or translate with your Gemini, OpenAI, DeepL or Qwen key.
```

**What's New in This Version — 2.5.0** (4,000 characters at most; covers every release since 1.16.0):

```text
A major update bringing nine releases of improvements since 1.16.0:

Offline engines:
- Cohere Transcribe 2 joins Whisper under On this computer: download Cohere Nano (503 MiB) or Cohere 2B (1,340 MiB) once for faster, more accurate offline captions in 14 languages (English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic).
- Interrupted local model downloads now resume where they left off after checking for spare disk space, back-to-back local sessions restart instantly from a 3-minute model cache, and your Mac stays awake while captions run.

Quick dictation and smoother meetings:
- New Dictate button (⇧⌘D) beside Rehearse: speak into your microphone using any local or cloud engine — including live translation — and copy clean plain text straight to the clipboard on Stop & copy, without showing anything on the overlay, in Zoom or in your meeting history.
- Redesigned setup and live rail with collapsible optional panels, one-click meeting profile loading and in-place updates, and up to six named saved overlay positions for switching between displays without entering move mode.
- Names and terms now holds up to 1,000 entries with multi-line paste, .txt/.csv import, export and instant search.
- New Text size setting (90%–150%) for the operator window under Settings > App, Settings… (⌘,) in the Mac application menu, consistent transcript export dropdown styling, and a Loudspeakers? pre-flight reminder for Both sources.
- Optional tip jar under Settings > App > Support development: every feature remains free, and voluntary tips unlock nothing.

Cloud engines and reliability:
- Qwen LiveTranslate (Alibaba Cloud Model Studio, Singapore) adds 60 translation languages with your own API key.
- Google Gemini moves to stable Gemini 4 Live Translate (with Names and terms support and sentence-by-sentence finalisation) and Gemini Transcribe Live 1 (paired with local speech detection for cleaner pause cuts, live detected-language badge and automatic right-to-left layout).
- Mistral subtitles accept an optional spoken-language hint across 98 languages; Gemini, Mistral and OpenAI report actual billed usage to the live cost meter; and rate-limited sessions respect server Retry-After delays.
- Reliability fixes: the overlay stays over full-screen apps again, opens along the bottom of the primary display until placed and fits small screens; a five-second hint flags stalled System Audio Recording permission; recovery banners appear when a captured app closes or an audio device disconnects; room-microphone echo stays out of Zoom captions; and Pashto and Yiddish display right to left.
```

**Description** (4,000 characters at most):

```text
Follow any meeting, lecture, video call or slide deck with live captions floating right where people look. Live Translation & Subtitles transcribes speech locally on your Mac with Whisper or Cohere Transcribe 2: download a model once and run captions completely offline, with no account or subscription. Whisper also translates into English offline. When your audience reads another language, plug in your own Google Gemini, OpenAI, DeepL or Qwen (Alibaba Cloud) API key for live cloud translation (provider charges may apply; DeepL requires a paid API plan).

Captions float in a transparent, click-through overlay over calls, slides, videos, games or full-screen apps across every Space, without injecting anything into the app underneath. Save up to six named positions to switch displays in one click. Capture a room microphone, your Mac's system audio, a single app, or both together. In Zoom, send one language into Zoom's caption bar with the host's API token — nothing for attendees to install.

For offline subtitles, pick a multilingual Whisper model (Tiny 31 MiB, Base 57 MiB, Small 182 MiB or Large v3 Turbo 547 MiB) and one of 99 languages or auto-detection; recognition runs on your Mac's GPU via Metal with no internet connection. In 14 languages (English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic), Cohere Transcribe Nano (503 MiB) or 2B (1,340 MiB) runs fast on the CPU with higher accuracy (transcription only). Resumable downloads, a 3-minute cache and built-in speech detection keep offline sessions responsive and quiet over silence. Whisper translates any of its 99 languages into English (choose Small; Large v3 Turbo only transcribes). For other languages, translate live into 78 languages with Gemini, 60 with Qwen LiveTranslate, 42 with DeepL (experimental) or 13 with OpenAI, showing up to two languages at once. Gemini, Mistral and OpenAI also offer cloud subtitles with your own key. Add up to 1,000 custom names and terms — typed, pasted or imported from text or CSV — for accurate spelling. If a cloud engine stops mid-session, one click switches to offline Whisper or Cohere in the same session.

Shape captions to fit the room: adjust typeface, size, colours, backing, hold duration and pace across Fit window, Compact or Stable reading, with right-to-left support. Save meeting profiles, pause during breaks with a notice such as "Back soon", adjust the operator window's text size in Settings, and use optional system-wide shortcuts while slides stay in front. An optional spending guard pauses quiet cloud sessions and alerts you past your chosen limit.

Search the live transcript, drop markers, copy to the clipboard, export as plain text, Markdown, SRT or WebVTT, and enable optional local history. Need a quick note outside a meeting? Press Dictate (⇧⌘D) to speak into your microphone using any local or cloud engine and copy clean plain text straight to the clipboard without touching the overlay or transcript.

With Whisper or Cohere, audio never leaves your Mac. Cloud engines stream straight to your chosen provider, with a first-use permission prompt for each provider. API keys live in the macOS Keychain. The developer receives no audio, keys, transcripts or telemetry. Every feature is free; optional tips in Settings support development and unlock nothing.

Interface in English, French or German regardless of caption language, plus a setup-free English/French scripted demo.

Requires Apple silicon and macOS 15 or later. macOS asks for Microphone and System Audio Recording on first use; no screen content is ever recorded. Single-app capture includes helper processes and notifications. Zoom sharing requires host-enabled manual captions and third-party API tokens.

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
Sous-titres sur vos appels, diapos, vidéos et jeux. Transcrivez hors ligne avec Whisper ou Cohere sur Apple Silicon, ou traduisez avec Gemini, OpenAI, DeepL ou Qwen.
```

**Nouveautés de cette version — 2.5.0** (4 000 caractères max.) :

```text
Cette mise à jour réunit neuf versions d’améliorations depuis la 1.16.0 :

Moteurs hors ligne :
- Cohere Transcribe 2 rejoint Whisper sous Sur cet ordinateur. Téléchargez une fois Cohere Nano (503 Mio) ou Cohere 2B (1 340 Mio) pour obtenir des sous-titres hors ligne plus rapides et plus précis dans 14 langues (allemand, anglais, arabe, chinois, coréen, espagnol, français, grec, italien, japonais, néerlandais, polonais, portugais et vietnamien).
- Les téléchargements interrompus reprennent où ils s’étaient arrêtés après vérification de l’espace disque libre. Un cache de 3 minutes relance aussitôt les séances locales consécutives et votre Mac reste éveillé pendant le sous-titrage.

Dictée rapide et réunions :
- Nouveau bouton Dicter (⇧⌘D) à côté de Répéter : parlez au micro avec un moteur local ou cloud, y compris en traduction, puis copiez un texte brut dans le presse-papiers avec Arrêter et copier, sans rien afficher sur la surimpression, dans Zoom ni dans l’historique.
- Panneau de configuration et de suivi réorganisé avec sections repliables, profils de réunion chargés et mis à jour en un clic, et jusqu’à six positions nommées pour changer d’écran sans ouvrir le mode déplacement.
- Noms et termes accepte jusqu’à 1 000 entrées avec collage multiligne, import et export .txt/.csv et recherche instantanée.
- Nouveau réglage Taille du texte (90 % à 150 %) sous Réglages > App, entrée Réglages… (⌘,) dans le menu de l’application, menu de format d’export harmonisé et rappel Haut-parleurs ? avant séance avec Les deux sources.
- Pourboires facultatifs sous Réglages > App > Soutenir le développement : toutes les fonctions restent gratuites et les pourboires ne débloquent rien.

Moteurs cloud et fiabilité :
- Qwen LiveTranslate (Alibaba Cloud Model Studio, Singapour) ajoute 60 langues de traduction avec votre propre clé API.
- Google Gemini passe à Gemini 4 Live Translate (avec Noms et termes et finalisation phrase par phrase) et Gemini Transcribe Live 1 (détection locale de la parole, indicateur de langue détectée et affichage automatique de droite à gauche).
- Les sous-titres Mistral acceptent un indice de langue parlée parmi 98 langues. Gemini, Mistral et OpenAI remontent la consommation réelle au compteur de coût et les reconnexions respectent le délai Retry-After.
- Correctifs : la surimpression reste au-dessus des apps en plein écran, s’ouvre au bas de l’écran principal et s’adapte aux petits écrans. Un indice après 5 secondes signale une autorisation Enregistrement de l’audio du système bloquée, des bannières signalent la fermeture d’une app ou la perte d’un périphérique, l’écho du micro reste hors de Zoom, et le pachto comme le yiddish s’affichent de droite à gauche.
```

**Description** (4 000 caractères max.) :

```text
Suivez vos réunions, cours, appels vidéo et diaporamas avec des sous-titres en direct là où porte le regard. Live Translation & Subtitles transcrit la parole sur votre Mac avec Whisper ou Cohere Transcribe 2. Téléchargez un modèle une fois, puis sous-titrez hors ligne, sans compte ni abonnement. Whisper traduit aussi vers l’anglais hors ligne. Pour d’autres langues, utilisez votre clé API Google Gemini, OpenAI, DeepL ou Qwen (Alibaba Cloud) : les fournisseurs facturent leur usage, et DeepL exige un forfait payant.

Les sous-titres flottent dans une surimpression transparente et traversable aux clics sur vos appels, diapos, vidéos, jeux ou apps plein écran dans tous les Spaces. Pour suivre le chat vocal d’un jeu en ligne dans une autre langue, la fenêtre reste indépendante et n’injecte rien dans le jeu. Enregistrez six positions nommées pour changer d’écran en un clic. Captez un micro, l’audio système du Mac, une application précise ou les deux ensemble. Dans Zoom, envoyez une langue dans la barre intégrée via le jeton d’API de l’organisateur : les participants activent les sous-titres sans rien installer.

Hors ligne, choisissez un modèle Whisper (Tiny 31 Mio, Base 57 Mio, Small 182 Mio ou Large v3 Turbo 547 Mio) et l’une des 99 langues ou la détection automatique. La reconnaissance tourne sur le GPU via Metal, sans Internet. Dans 14 langues (allemand, anglais, arabe, chinois, coréen, espagnol, français, grec, italien, japonais, néerlandais, polonais, portugais et vietnamien), Cohere Transcribe Nano (503 Mio) ou 2B (1 340 Mio) tourne vite sur le processeur avec une précision accrue, en transcription seule. Reprise des téléchargements, cache de 3 minutes et détection vocale locale évitent le texte parasite pendant les silences. Whisper traduit ses 99 langues vers l’anglais avec Small (Large v3 Turbo transcrit seulement). Sinon, traduisez en direct vers 78 langues avec Gemini, 60 avec Qwen, 42 avec DeepL (expérimental) ou 13 avec OpenAI, jusqu’à deux langues à la fois. Gemini, Mistral et OpenAI offrent aussi des sous-titres cloud. Ajoutez jusqu’à 1 000 noms et termes (saisis, collés ou importés en .txt/.csv) pour les noms propres. Si un moteur cloud s’arrête, un clic bascule sur Whisper ou Cohere hors ligne dans la même séance.

Réglez l’affichage : police, taille, couleurs, fond, durée et rythme (Adapter à la fenêtre, Compact ou Lecture stable), écritures de droite à gauche, profils de réunion, messages de pause (« Reprise dans un instant »), taille du texte dans Réglages, raccourcis globaux facultatifs et garde-fou de dépenses cloud.

Cherchez dans la transcription, posez des repères, copiez, exportez en texte, Markdown, SRT ou WebVTT, ou activez l’historique local. Pour prendre une note hors réunion, appuyez sur Dicter (⇧⌘D) afin de dicter avec tout moteur local ou cloud et de copier un texte brut dans le presse-papiers sans toucher à la surimpression ni à la transcription.

Avec Whisper ou Cohere, l’audio reste sur votre Mac. Les moteurs cloud demandent votre accord avant le premier envoi par fournisseur, et les clés API restent dans le trousseau macOS. Le développeur ne reçoit ni audio, ni clé, ni transcription, ni télémétrie. Toutes les fonctions sont gratuites ; des pourboires facultatifs dans Réglages soutiennent le développement sans rien débloquer.

Interface en français, anglais ou allemand quelle que soit la langue des sous-titres, avec une démo français/anglais sans configuration.

Nécessite Apple Silicon et macOS 15+. macOS demande l’accès au Microphone et à l’Enregistrement de l’audio du système, sans jamais enregistrer l’écran. La capture d’une app inclut ses processus auxiliaires et notifications. Le partage Zoom exige le sous-titrage manuel activé par l’organisateur et les jetons tiers.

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
Live-Untertitel über Anrufen, Folien, Videos und Spielen. Offline mit Whisper oder Cohere auf Apple Silicon, oder mit Gemini-, OpenAI-, DeepL- oder Qwen-Schlüssel.
```

**Neu in dieser Version — 2.5.0** (maximal 4.000 Zeichen):

```text
Dieses Update bündelt neun Versionen seit 1.16.0:

Offline-Engines:
- Cohere Transcribe 2 ergänzt Whisper unter Auf diesem Computer. Laden Sie einmal Cohere Nano (503 MiB) oder Cohere 2B (1.340 MiB) für schnellere und genauere Offline-Untertitel in 14 Sprachen (Arabisch, Chinesisch, Deutsch, Englisch, Französisch, Griechisch, Italienisch, Japanisch, Koreanisch, Niederländisch, Polnisch, Portugiesisch, Spanisch und Vietnamesisch).
- Unterbrochene Modell-Downloads setzen nach einer Speicherplatzprüfung an der letzten Stelle fort. Ein 3-Minuten-Cache startet lokale Folgesitzungen ohne Wartezeit, und Ihr Mac bleibt während laufender Untertitel wach.

Schnelldiktat und Meetings:
- Neue Schaltfläche Diktieren (⇧⌘D) neben Probelauf: Sprechen Sie mit einer lokalen oder Cloud-Engine – auch mit Live-Übersetzung – ins Mikrofon und kopieren Sie reinen Text per Stopp & kopieren direkt in die Zwischenablage, ohne Overlay, Zoom oder Verlauf zu berühren.
- Überarbeitete Einrichtung und Live-Leiste mit einklappbaren Bereichen, Profilen zum Laden und Aktualisieren per Klick sowie bis zu sechs benannten Overlay-Positionen für den Bildschirmwechsel ohne Verschiebemodus.
- Namen und Begriffe fasst bis zu 1.000 Einträge mit mehrzeiligem Einfügen, Import und Export als .txt/.csv sowie Sofortsuche.
- Neue Textgröße (90 % bis 150 %) für das Bedienfenster unter Einstellungen > App, Einstellungen… (⌘,) im App-Menü, einheitliches Exportformat-Auswahlfeld und ein Lautsprecher?-Hinweis vor Sitzungen mit Beiden Quellen.
- Freiwilliges Trinkgeld unter Einstellungen > App > Entwicklung unterstützen: Alle Funktionen bleiben kostenlos, Trinkgelder schalten nichts frei.

Cloud-Engines und Zuverlässigkeit:
- Qwen LiveTranslate (Alibaba Cloud Model Studio, Singapur) ergänzt 60 Übersetzungssprachen mit eigenem API-Schlüssel.
- Google Gemini nutzt das stabile Gemini 4 Live Translate (mit Namen und Begriffen sowie satzweisem Abschluss) und Gemini Transcribe Live 1 (mit lokaler Spracherkennung für natürliche Pausen, Anzeige der erkannten Sprache und automatischer Rechts-nach-links-Darstellung).
- Mistral-Untertitel akzeptieren einen Hinweis auf die gesprochene Sprache (98 Sprachen). Gemini, Mistral und OpenAI melden den tatsächlichen Verbrauch an die Kostenanzeige, und Ratenlimits beachten Retry-After-Wartezeiten.
- Korrekturen: Das Overlay bleibt über Vollbild-Apps sichtbar, öffnet am unteren Rand des Hauptbildschirms und passt auf kleine Bildschirme. Ein Hinweis nach 5 Sekunden meldet eine blockierte Systemaudio-Berechtigung, Wiederherstellungsbanner erscheinen bei geschlossener App oder getrenntem Audiogerät, Saalmikrofon-Echo bleibt aus Zoom heraus, und Paschtu sowie Jiddisch laufen von rechts nach links.
```

**Beschreibung** (maximal 4.000 Zeichen):

```text
Verfolgen Sie Meetings, Vorträge, Videoanrufe und Folien mit Live-Untertiteln direkt im Blickfeld. Live Translation & Subtitles transkribiert lokal auf Ihrem Mac mit Whisper oder Cohere Transcribe 2. Laden Sie einmal ein Modell und untertiteln Sie offline, ohne Konto oder Abo. Whisper übersetzt auch offline ins Englische. Für andere Sprachen nutzen Sie Ihren eigenen API-Schlüssel von Google Gemini, OpenAI, DeepL oder Qwen (Alibaba Cloud); es gelten die Anbietertarife, und DeepL verlangt einen kostenpflichtigen Tarif.

Die Untertitel liegen in einem transparenten, klickdurchlässigen Overlay über Anrufen, Folien, Videos, Spielen oder Vollbild-Apps in allen Spaces. Auch für Sprachchat in Onlinespielen bleibt das Untertitelfenster eigenständig und greift nicht in das Spiel ein. Speichern Sie sechs benannte Positionen für den Bildschirmwechsel per Klick. Erfassen Sie Raummikrofon, macOS-Systemaudio, eine einzelne App oder beides zusammen. In Zoom senden Sie eine Sprache über den Host-API-Token direkt in Zooms Untertitelleiste; Teilnehmende schalten Untertitel ein, ohne etwas zu installieren.

Offline wählen Sie ein Whisper-Modell (Tiny 31 MiB, Base 57 MiB, Small 182 MiB oder Large v3 Turbo 547 MiB) und eine von 99 Sprachen oder die automatische Erkennung. Die Erkennung läuft lokal per Metal auf der Mac-GPU ohne Internet. In 14 Sprachen (Arabisch, Chinesisch, Deutsch, Englisch, Französisch, Griechisch, Italienisch, Japanisch, Koreanisch, Niederländisch, Polnisch, Portugiesisch, Spanisch und Vietnamesisch) liefert Cohere Transcribe Nano (503 MiB) oder 2B (1.340 MiB) auf der CPU höhere Genauigkeit, nur zur Transkription. Fortsetzbare Downloads, 3-Minuten-Cache und lokale Spracherkennung halten Sitzungen reaktionsschnell und unterdrücken Text in Pausen. Whisper übersetzt alle 99 Sprachen ins Englische mit Small (Large v3 Turbo transkribiert nur). Sonst übersetzen Sie live in 78 Sprachen mit Gemini, 60 mit Qwen, 42 mit DeepL (experimentell) oder 13 mit OpenAI, bis zu zwei Sprachen gleichzeitig. Gemini, Mistral und OpenAI bieten auch Cloud-Untertitel. Bis zu 1.000 eigene Namen und Begriffe (.txt/.csv-Import) sichern Eigennamen. Stoppt eine Cloud-Engine, wechselt ein Klick in derselben Sitzung zu Offline-Whisper oder Cohere.

Passen Sie das Overlay an: Schriftart, Größe, Farben, Hintergrund, Dauer und Tempo (An Fenster anpassen, Kompakt, Ruhiger Lesemodus), Rechts-nach-links-Schriften, Besprechungsprofile, Pausenhinweise („Gleich geht es weiter“), Fenster-Textgröße in den Einstellungen, optionale systemweite Kürzel und eine Cloud-Kostenbremse.

Durchsuchen Sie das Live-Transkript, setzen Sie Marken, kopieren oder exportieren Sie als Text, Markdown, SRT oder WebVTT und nutzen Sie optional den lokalen Verlauf. Für schnelle Notizen außerhalb eines Meetings drücken Sie Diktieren (⇧⌘D), sprechen mit einer lokalen oder Cloud-Engine ins Mikrofon und kopieren reinen Text direkt in die Zwischenablage, ohne Overlay oder Transkript zu berühren.

Mit Whisper oder Cohere verlässt kein Audio Ihren Mac. Cloud-Engines fragen vor dem ersten Versand je Anbieter um Erlaubnis, und API-Schlüssel bleiben im macOS-Schlüsselbund. Der Entwickler erhält weder Audio noch Schlüssel, Transkripte oder Telemetrie. Alle Funktionen sind kostenlos; freiwillige Trinkgelder in den Einstellungen unterstützen die Entwicklung und schalten nichts frei.

Oberfläche auf Deutsch, Englisch oder Französisch unabhängig von der Untertitelsprache, plus einrichtungsfreie Demo auf Englisch und Französisch.

Erfordert Apple Silicon und macOS 15+. macOS fragt beim ersten Einsatz nach Mikrofon und Systemaudioaufnahme und zeichnet niemals Bildschirminhalte auf. Einzel-App-Aufnahme umfasst Hilfsprozesse und Mitteilungen. Für Zoom muss der Host manuelle Untertitel und Drittanbieter-Token aktivieren.

Zoom ist eine Marke von Zoom Communications, Inc. Live Translation & Subtitles ist nicht mit Zoom verbunden und wird nicht von Zoom unterstützt.
```

## Review notes

Paste into *App Review Information → Notes* (4,000 characters at most). A test key with a low
spending cap may go in the review fields, never in the listing.

```text
Live Translation & Subtitles 2.5.0 puts live captions over other apps. Free, no account, no paywall; an optional StoreKit 2 tip jar in Settings unlocks nothing.

What changed since 1.16.0:
- Optional StoreKit 2 tip jar (#203): Settings > App > Support development (and idle-footer "Leave a tip…", hidden during sessions) offers three consumable tips (Small, Medium, Large) unlocking nothing; no Restore button, no external payment link, hides silently offline or when purchases are restricted.
- Cohere Transcribe 2 (Nano and 2B) beside Whisper under On this computer, via a bundled helper (Contents/MacOS/transcribe-helper) signed with app-sandbox and inherit. Launched on demand over stdin/stdout only (no network access in the helper). Model weights download from Hugging Face over HTTPS on user click and are SHA-256 verified; no code is downloaded.
- Quick dictation to clipboard (Dictate beside Rehearse, or Shift-Command-D): captures the microphone with any local or cloud engine, keeps text private in the operator window (never on the overlay or Zoom), and writes plain text on Stop & copy via AppKit NSPasteboard. Never reads the clipboard, simulates typing, or needs Accessibility or Input Monitoring.
- Added Qwen LiveTranslate (Alibaba Cloud, Singapore), Gemini 4 Live Translate and Gemini Transcribe Live 1 with local Silero VAD, 1,000 Names and terms (.txt/.csv via standard panels), saved overlay positions, Settings > App > Text size, resumable downloads, keep-awake, a 5-second System Audio Recording stall hint, and full-screen overlay, toolbar and recovery fixes.

Real speech recognition without any account or API key:
1. Open the app. Under Subtitles > On this computer, download Whisper Tiny (~31 MiB) or Base (~57 MiB) — or Cohere Nano (~503 MiB) to test transcribe-helper. Weights are data for built-in recognizers, downloaded over HTTPS from Hugging Face and SHA-256 verified; no code is downloaded. Whisper uses Metal (or CPU switch), Cohere uses CPU via transcribe-helper, and bundled Silero VAD skips silence.
2. Choose System audio and Start. Allow System Audio Recording (sound only, never screen). Play speech or /Applications/Live Translation.app/Contents/Resources/fixtures/rehearsal-en.wav. Captions appear in the operator window and overlay.
3. Or choose a microphone (or click Dictate for clipboard dictation): macOS asks for microphone access.
4. Stop, then export as text, Markdown, SRT or WebVTT with the Save panel.

Setup-free check without audio: choose Built-in demo and click Start demo subtitles. It plays a prepared English or French script through the overlay, timer, meter and export without capturing audio, and says so on screen.

Optional cloud engines (Gemini, OpenAI, DeepL and Qwen for translation; Gemini, Mistral and OpenAI for subtitles) use the user's own API key in the macOS Keychain; audio streams directly to that provider under the user's account. DeepL (experimental) requires a paid API plan; free keys (:fx) are refused locally. Qwen uses a Singapore Model Studio key. Before first use with each provider, the app asks permission, naming the provider, what is sent, and https://live-translation.frederickmadore.com/privacy.html; Cancel sends nothing. If a cloud source fails mid-session, a banner offers switching to offline Whisper or Cohere (never automatic). The app sells no access and the developer receives nothing.

Optional system-wide keys (Settings > App, off by default): Control-Option-Shift-P pauses captions and Control-Option-Shift-O toggles the overlay via Carbon RegisterEventHotKey only while a session runs (no Accessibility or Input Monitoring permission).

Public AppKit overlay only (borderless transparent non-activating panel across every Space/full-screen app, click-through while captions run). No update checks and no external donation link.
```

## Each version

1. **Release it as usual** (the release workflow builds the Windows packages, the notarised disk
   image, the Homebrew cask update and the Linux packages). The store build reads the version from
   `src-tauri/tauri.conf.json`.
2. **Upload**: Actions → *Mac App Store* → *Run workflow*, on the tag (e.g. `v2.5.0`), with
   *upload* ticked. It builds the sandboxed app and `transcribe-helper` and checks that the app
   starts in its container, then signs the helper, app and package, validates and uploads. The
   build number is the workflow's run number, which always rises, as App Store Connect requires.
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
5. **The version page**: in App Store Connect, create the new macOS version (e.g. **2.5.0**),
   choose the uploaded build, attach the three consumable tip products on the version page (first
   time IAPs are reviewed), paste the updated promotional text, What's New, description and review
   notes above, and confirm the 10 screenshots and URLs.
6. **Submit for review**, release once approved, and update the status in the README, roadmap and
   this file.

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
