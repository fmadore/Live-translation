# Partner Center listing text — 2.7.0

The text to paste for **2.7.0 / MSIX 2.7.0.0** (prepared 28 December 2026). All three listings,
English, French and German, are live; from 2.7.0 the MSIX manifest also declares all three
languages, so the public Store page shows English, French and German under *Languages supported*.

This page holds one version's text at a time, and each version writes over the last. Earlier texts
stay in this file at their tags, as
[2.6.0's](https://github.com/fmadore/Live-translation/blob/v2.6.0/docs/store-listing.md) and
[2.4.0's](https://github.com/fmadore/Live-translation/blob/v2.4.0/docs/store-listing.md) do.

## What to replace

In Partner Center, for 2.7.0, in each language (English, French and German):

- **What's new** (under 1,500 characters in each language).
- **Description:** adds offline recording transcription, Word (`.docx`) export, captions on a
  second display, offline words shown as they are spoken, Whisper on Snapdragon's Hexagon NPU
  (Windows ARM64), **Test this computer**, timestamps in transcripts, DeepL's 48 languages and
  account glossaries, and the closing Zoom + Qualcomm/Snapdragon/Hexagon trademark and ARM64
  licence paragraph.
- **Features:** replaces the offline, overlay, cloud-translation and export lines to cover the new
  2.7.0 features while staying at Partner Center's 20-line maximum.
- **Additional system requirements:** adds the Snapdragon Hexagon NPU note on ARM64.
- **Copyright and trademark info** and **Additional license terms:** fill both fields in all three
  languages from the sections below (required for the Qualcomm QNN HTP runtime libraries bundled in
  the Windows ARM64 package under Qualcomm's AI Stack License).
- **Screenshots:** nine of the ten ([below](#screenshots)), retaken on 28 December 2026;
  `2-overlay.png` stays; update the captions of pictures 5 and 9 to include Word export.

And once, for all of them:

- **Notes for certification:** updated for 2.7.0.0, including the *Transcribe a recording…* test
  step, `whisper-npu.exe` and `npu-runtime/` on ARM64 (telemetry disabled, with
  `Qualcomm_LICENSE.pdf` and upstream notices), on-demand Qualcomm AI Hub downloads on Snapdragon
  PCs, the 27 December 2026 privacy policy, and the three declared package languages.
- **Properties:** *Personal-information transmission*
  ([walkthrough](partner-center-walkthrough.md#pricing-and-properties)) matches 2.7.0 (including
  DeepL glossary IDs and Gemini/Mistral first-use disclosures).

Short descriptions and keywords stay as they are. Review the French and German sentences new in
2.7.0 before submitting. Rollout **gradual**, starting at 10%: 2.7.0 adds the Hexagon NPU helper
on ARM64, offline live previews, recording transcription and second-display overlays.

## The fields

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
Follow any meeting, lecture, video call or slide deck with live captions floating right where people look. Live Translation & Subtitles transcribes speech locally on your PC with Whisper or Cohere Transcribe: download a model once and run captions — or transcribe audio and video recordings — completely offline, with no account or subscription. Whisper also translates into English offline. Whenever your audience reads another language, plug in your own Google Gemini, OpenAI, DeepL or Qwen (Alibaba Cloud) API key for live cloud translation (provider usage charges may apply; DeepL requires a paid DeepL API plan).

Captions appear in a transparent overlay that stays above your slides, call or any other Windows app while letting clicks pass straight through to the window underneath. The overlay remembers its position for every monitor setup and reopens right where you left it, up to six named positions are one click away, and an optional second display can show the same captions or a second language of its own. Pick the exact audio you want: a room microphone, your PC's system audio, a single application, or microphone and system audio together. In a Zoom meeting, you can also send one caption language straight into Zoom's own caption bar using the API token copied by the host, so attendees simply turn captions on in Zoom with nothing to install. For voice chat in online games, run the game in windowed or borderless mode so the separate overlay window sits cleanly on top without injecting into the game.

For offline subtitles, pick a multilingual Whisper model and one of 99 spoken languages, or let the app detect the language automatically. Download Tiny (31 MiB), Base (57 MiB), Small (182 MiB) or Large v3 Turbo (547 MiB) once; after that, recognition runs locally on your graphics processor when available — or automatically on the Qualcomm Hexagon NPU for Tiny, Base and Small on Snapdragon X ARM64 laptops (with larger precompiled NPU model downloads) — or on your CPU otherwise, with no internet connection or API key. In 14 of those languages (English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic), Cohere Transcribe Nano (503 MiB) or 2B (1,340 MiB) gives more accurate captions and runs much faster on the processor; it transcribes only. With Whisper or Cohere, words appear within a few seconds as they are spoken and refine as the sentence finishes (switchable in setup), and Test this computer times your downloaded models offline to recommend the best one for live captions and recordings on your PC. Built-in speech detection skips silence and music so Whisper does not invent captions over a quiet room. Whisper captions in the spoken language or translates into English; choose Small for English translation, as Tiny and Base translate poorly and Large v3 Turbo only transcribes. For any other target language, switch to cloud translation.

For multilingual rooms, translate live into 78 languages with Gemini, 60 with Qwen LiveTranslate (Alibaba Cloud), 48 with DeepL or 13 with OpenAI. DeepL is marked experimental because it has not yet been tested in a live session, follows glossaries from your DeepL account, and refuses free DeepL API keys. Display two languages at once, or show the original speech beneath the translation in Fit window or Compact when the engine supplies it (a second language opens an extra cloud session per audio source and adds to provider usage). Gemini, Mistral and OpenAI also provide cloud subtitles in the spoken language with your own API key, with OpenAI reusing its translation key. Add a custom list of up to 1,000 names and terms, typed, pasted or imported from a text or CSV file, so Gemini, Mistral, OpenAI, Qwen and Whisper spell speaker names, institutions and acronyms right. If a cloud engine drops out mid-session and you have a Whisper or Cohere model installed, one click switches that source to it, offline, without ending your session.

Shape the captions to fit the room: adjust typeface, size, colours, backing, hold duration and update pace across Fit window, Compact or Stable reading, with right-to-left script support. Hide hesitations on screen with an editable filler-word filter while keeping the raw transcript untouched. Save meeting profiles for regular rooms, pause during breaks without splitting the session, and put up a break notice such as “Back soon” while paused. Optional system-wide shortcuts let you pause captions or hide the overlay while your slides or call stay in front. With cloud engines, an optional spending guard pauses idle sessions automatically and alerts you when estimated cost or duration passes your chosen limit.

During a session, the Transcript tab shows each paragraph with its start time, lets you search for words and drop markers for new talks, speaker names or section breaks, all preserved in exports and history. Need to transcribe an existing recording? Click Transcribe a recording… to turn an audio or video file (MP3, M4A, MP4, WAV, FLAC, Opus, WebM and more) into a timestamped transcript locally with Whisper or Cohere. Copy the last 5, 10 or 30 minutes (or the full transcript) to the clipboard as plain text, or export to Word (.docx, with two languages side by side), Markdown, plain text, SRT or WebVTT, with or without timestamps. Need a quick note outside a meeting? Press Dictate (Ctrl+Shift+D) to speak into your microphone using any local or cloud engine — including translation into another language — and copy clean plain text straight to the clipboard on Stop & copy, without showing anything on the overlay or touching your transcript. Turn on optional local history to save finalised captions as you go, then title, search, reopen, copy, export or delete past sessions. Both history and crash recovery stay off until you enable them. With Whisper or Cohere, Stop lets queued audio finish decoding so your transcript is complete.

With Whisper or Cohere, audio and recordings never leave your PC; speech waiting to be decoded sits in an automatically deleted temporary file. Cloud engines stream audio straight to the provider you chose, and the app asks for your permission — including what the provider may do with the audio — before sending audio to each provider for the first time. Zoom sharing starts only when you turn it on and sends caption text alone, never audio. API keys live in Windows Credential Manager. The developer receives no audio, keys, transcripts or telemetry, and the app sells no subscriptions, credits or API access. An optional Buy Me a Coffee link supports development and unlocks no extra features.

Run the interface in English, French or German regardless of your caption language. The operator window works cleanly from the keyboard and with Narrator, and respects Windows text size and contrast themes, with a text size of its own in Settings. An optional English/French demo lets you test the overlay with zero setup; it plays a prepared script and does not recognise speech.

Requires Windows 11 and the Microsoft Edge WebView2 Runtime, with native x64 and ARM64 packages. On x64, Whisper and Cohere require a processor with AVX2; cloud engines work without it. Download a model before captioning offline and allow access to your chosen audio source. Capturing a single app also captures its child processes and notifications, and may include multiple browser tabs. Zoom sharing requires a meeting whose host has enabled manual captions and allowed third-party caption API tokens.

Zoom is a trademark of Zoom Communications, Inc. Qualcomm, Snapdragon and Hexagon are trademarks or registered trademarks of Qualcomm Incorporated. Live Translation & Subtitles is not affiliated with or endorsed by Zoom or Qualcomm. The Windows ARM64 package includes Qualcomm QNN runtime components distributed solely as incorporated in this app under Qualcomm's AI Stack License (full terms and third-party notices are included in the package; turning off Use the graphics processor runs Whisper on the CPU without them).
```

### What's new in this version — 2.7.0

```text
Offline words as they are spoken. With Whisper or Cohere on your PC, words now appear within a few seconds and refine as each sentence finishes instead of waiting ten seconds or more (switchable under the model).

Whisper on Snapdragon's Hexagon NPU. On Snapdragon X Windows ARM64 laptops, Whisper Tiny, Base and Small now run automatically on the Hexagon NPU under Use the graphics processor, freeing CPU cores for video calls and falling back cleanly to the processor for Large v3 Turbo or on error.

Transcribe recordings, export to Word and add a second display. Turn local audio or video files (MP3, M4A, MP4, WAV, FLAC, Opus, WebM) into timestamped transcripts offline with Whisper or Cohere; export transcripts as formatted Word (.docx) files with side-by-side bilingual tables; and show captions on a second display in the same language or a second one.

Test this computer and smoother sessions. Test this computer times your downloaded models offline and recommends the best fit for live captions and recordings. Transcripts show start times, DeepL now covers 48 languages with account glossaries, lost audio devices offer a quick link to Windows Settings, captions stay readable over white slides, showing the overlay keeps keyboard focus on your slides, and Windows ARM64 core parking no longer stalls local decoding.
```

### Features — one feature per line

```text
Offline Whisper (99 languages, live early words, GPU or Snapdragon Hexagon NPU) and Cohere Transcribe (14 languages); download once, then caption offline or take over if cloud stops
Transcribe local audio and video recordings (MP3, M4A, MP4, WAV, FLAC, Opus, WebM) into timestamped transcripts completely offline with Whisper or Cohere, with no account or key
Offline translation into English with Whisper from any of its 99 languages, with no API key
Cloud translation with your own Gemini, OpenAI, DeepL (48 languages, glossaries, paid plan, experimental) or Qwen key; provider usage charges apply; optional spending guard
Cloud subtitles with your own Gemini, Mistral or OpenAI key (same OpenAI key as translation); up to 1,000 names and terms, importable from a file, for Gemini, Mistral, OpenAI and Whisper
Show two translation languages at once, or put captions on a second display (same language or one language per display), plus original speech underneath when supplied
Capture a microphone, system audio, a single application, or microphone and system audio together; lost devices are named with a quick link to Windows Settings
Transparent, always-on-top, click-through caption overlay over slides, calls and any Windows app; showing hidden captions keeps keyboard focus on your slides
Follow voice chat in online games in another language, in a separate desktop window with nothing injected into the game
Overlay remembers its position for each display setup, with up to six one-click saved positions
Test this computer offline to time your downloaded Whisper and Cohere models and find the best fit for live captions and recordings
Fit window, Compact and Stable reading modes, adjustable typography and colours, even backing over white slides, and right-to-left script support
Pause and resume, break notices on the overlay, optional system-wide shortcuts, meeting profiles, language search and favourites
Editable filler-word filter for the overlay while keeping raw transcripts intact
Read back with timestamps, search and drop markers in the live transcript; copy recent minutes or use quick dictation (Ctrl+Shift+D) straight to the clipboard
Export transcripts to Word (.docx, with two languages side by side), Markdown, plain text, SRT or WebVTT, with or without timestamps
Optional local transcript history with session titles, search, spoken-language filtering, reopening, bulk export and deletion
Full keyboard control and Narrator support; follows Windows text scaling and contrast themes, with a text size of its own
Light or dark operator window, or automatically match your Windows app theme; English, French and German interface on native Windows x64 and ARM64
Send one caption language directly to a Zoom meeting's built-in caption bar using the host's API token
```

### Short description

```text
Free live captions over meetings, calls and slides. Transcribe live speech or recordings offline with Whisper and Cohere, translate into English locally, or connect your own cloud API key for other languages. Export to Word, Markdown, SRT or VTT.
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
Suivez chaque réunion, cours, appel vidéo ou diaporama avec des sous-titres en direct, exactement là où porte le regard. Live Translation & Subtitles transcrit la parole localement sur votre PC grâce à Whisper ou Cohere Transcribe : téléchargez un modèle une seule fois et sous-titrez — ou transcrivez vos enregistrements audio et vidéo — entièrement hors ligne, sans compte ni abonnement. Whisper traduit aussi vers l'anglais hors ligne. Quand votre public lit une autre langue, branchez votre propre clé API Google Gemini, OpenAI, DeepL ou Qwen (Alibaba Cloud) pour la traduction en direct (des frais d'utilisation du fournisseur peuvent s'appliquer ; DeepL exige un forfait API payant).

Les sous-titres flottent dans une surimpression transparente qui reste au-dessus de vos diapositives, de votre appel ou de n'importe quelle application Windows tout en laissant passer les clics vers la fenêtre dessous. Elle mémorise sa position pour chaque configuration d'écrans, se rouvre où vous l'avez laissée, un clic suffit pour passer à l'une de vos six positions nommées, et un second écran facultatif peut afficher les mêmes sous-titres ou une seconde langue. Captez l'audio qui vous intéresse : un microphone de salle, l'audio système de votre PC, une application précise, ou le micro et l'audio système ensemble. En réunion Zoom, vous pouvez aussi envoyer une langue de sous-titres directement dans la barre de sous-titres intégrée de Zoom avec le jeton d'API copié par l'organisateur : les participants activent simplement les sous-titres dans Zoom, sans rien installer. Pour suivre le chat vocal d'un jeu en ligne dans une autre langue, lancez le jeu en mode fenêtré ou sans bordure : la surimpression est une fenêtre Windows indépendante qui n'injecte rien dans le jeu.

Pour les sous-titres hors ligne, choisissez un modèle Whisper multilingue et l'une des 99 langues parlées, ou laissez la détection automatique faire le travail. Téléchargez Tiny (31 Mio), Base (57 Mio), Small (182 Mio) ou Large v3 Turbo (547 Mio) une fois ; la reconnaissance tourne ensuite sur votre PC — sur la carte graphique si elle convient, automatiquement sur le NPU Qualcomm Hexagon pour Tiny, Base et Small sur les portables Snapdragon X Windows ARM64 (avec des fichiers NPU précompilés plus volumineux), ou sur le processeur sinon — sans connexion Internet ni clé API. Dans 14 de ces langues (anglais, français, allemand, italien, espagnol, portugais, grec, néerlandais, polonais, chinois, japonais, coréen, vietnamien et arabe), Cohere Transcribe Nano (503 Mio) ou 2B (1 340 Mio) donne des sous-titres plus précis et tourne bien plus vite sur le processeur ; il se limite à la transcription. Avec Whisper ou Cohere, les mots apparaissent au fil de la parole en quelques secondes puis s'affinent (désactivable), et Tester cet ordinateur chronomètre vos modèles téléchargés hors ligne pour recommander le mieux adapté à votre PC. La détection de la parole intégrée ignore les silences et la musique pour éviter que Whisper n'invente du texte dans une salle calme. Whisper sous-titre dans la langue parlée ou traduit vers l'anglais : privilégiez Small pour traduire, car Tiny et Base traduisent mal et Large v3 Turbo se limite à la transcription. Pour toute autre langue cible, passez à la traduction cloud.

Pour un public multilingue, traduisez en direct vers 78 langues avec Gemini, 60 avec Qwen LiveTranslate (Alibaba Cloud), 48 avec DeepL ou 13 avec OpenAI. DeepL porte la mention expérimental car il n'a pas encore été testé en séance réelle, suit les glossaires de votre compte DeepL et refuse les clés API gratuites. Affichez deux langues simultanément, ou le texte original sous la traduction en mode Adapter à la fenêtre ou Compact quand le moteur le fournit (une seconde langue ouvre une session cloud supplémentaire par source audio et augmente la consommation facturée). Gemini, Mistral et OpenAI proposent aussi des sous-titres cloud dans la langue parlée avec votre propre clé API, OpenAI réutilisant sa clé de traduction. Une liste personnalisée pouvant compter jusqu'à 1 000 noms et termes, saisis, collés ou importés d'un fichier texte ou CSV, aide Gemini, Mistral, OpenAI, Qwen et Whisper à orthographier correctement noms d'intervenants, institutions et sigles. Si un moteur cloud s'arrête en cours de séance et qu'un modèle Whisper ou Cohere est installé, un clic bascule cette source sur ce modèle, hors ligne, sans interrompre votre session.

Adaptez l'affichage à la salle : police, taille, couleurs, fond, durée d'affichage et rythme de mise à jour, en mode Adapter à la fenêtre, Compact ou Lecture stable, avec prise en charge des écritures de droite à gauche. Masquez les hésitations à l'écran grâce à un filtre modifiable tout en conservant la transcription brute intacte. Enregistrez des profils de réunion pour vos salles habituelles, mettez en pause sans scinder la session et affichez un message de pause tel que « Reprise dans un instant » sur la surimpression. Des raccourcis système facultatifs permettent de mettre en pause ou de masquer la surimpression pendant que vos diapositives ou votre appel restent au premier plan. Avec un moteur cloud, un garde-fou de dépenses facultatif met automatiquement en pause une session silencieuse et vous avertit dès que le coût estimé ou la durée dépasse votre limite.

Pendant la séance, l'onglet Transcription affiche chaque paragraphe avec son horodatage, permet de chercher un mot et de poser des repères (début d'intervention, nom d'orateur, changement de partie), conservés dans les exports et l'historique. Besoin de transcrire un enregistrement ? Cliquez sur Transcrire un enregistrement… pour transformer un fichier audio ou vidéo (MP3, M4A, MP4, WAV, FLAC, Opus, WebM et d'autres) en transcription horodatée hors ligne avec Whisper ou Cohere. Copier place les 5, 10 ou 30 dernières minutes, ou toute la transcription, dans le presse-papiers en texte brut ; exportez sinon en Word (.docx, avec deux langues côte à côte), Markdown, texte brut, SRT ou WebVTT, avec ou sans minutage. Besoin d'une note rapide hors réunion ? Cliquez sur Dicter (Ctrl+Maj+D) pour parler au micro avec le moteur local ou cloud choisi — y compris en traduction — et copier un texte propre dans le presse-papiers avec Arrêter et copier, sans rien afficher sur la surimpression ni toucher à la transcription. Activez l'historique local facultatif pour enregistrer les sous-titres finalisés au fil de l'eau, puis renommez, cherchez, filtrez, rouvrez, copiez, exportez ou supprimez vos séances passées. L'historique et la copie de récupération restent désactivés tant que vous ne les activez pas. Avec Whisper ou Cohere, Arrêter laisse l'audio en file d'attente se terminer pour que la transcription soit complète.

Avec Whisper ou Cohere, l'audio et vos enregistrements ne quittent jamais votre PC ; la parole en attente passe par un fichier temporaire supprimé automatiquement. Les moteurs cloud envoient l'audio directement au fournisseur choisi, et l'application demande votre accord — en précisant ce que le fournisseur peut faire de l'audio — avant tout premier envoi vers chaque fournisseur. Le partage avec Zoom ne démarre qu'à votre demande et n'envoie que le texte des sous-titres, jamais l'audio. Les clés API sont stockées dans le Gestionnaire d'informations d'identification Windows. Le développeur ne reçoit ni audio, ni clé, ni transcription, ni télémétrie, et l'application ne vend ni abonnement, ni crédits, ni accès API. Un lien facultatif Buy Me a Coffee permet de soutenir le développement sans débloquer aucune fonction supplémentaire.

Utilisez l'interface en français, anglais ou allemand quelle que soit la langue des sous-titres. La fenêtre de contrôle se pilote au clavier et avec le Narrateur, et respecte la taille du texte et les thèmes de contraste de Windows, avec sa propre taille de texte dans les paramètres. Une démo facultative en français et en anglais permet d'essayer l'affichage sans configuration ; elle lit un texte préparé et ne reconnaît pas la parole.

Nécessite Windows 11 et Microsoft Edge WebView2 Runtime, avec paquets natifs x64 et ARM64. Sur x64, Whisper et Cohere exigent un processeur compatible AVX2 ; les moteurs cloud fonctionnent sans. Téléchargez un modèle avant toute utilisation hors ligne et autorisez l'accès à la source audio choisie. La capture d'une application inclut ses processus enfants et ses notifications, et peut englober plusieurs onglets de navigateur. Le partage avec Zoom exige une réunion dont l'organisateur a activé le sous-titrage manuel et autorisé les jetons d'API tiers.

Zoom est une marque de Zoom Communications, Inc. Qualcomm, Snapdragon et Hexagon sont des marques ou des marques déposées de Qualcomm Incorporated. Live Translation & Subtitles n'est ni affiliée à Zoom ou Qualcomm, ni approuvée par eux. Le paquet Windows ARM64 inclut des composants d'exécution Qualcomm QNN distribués uniquement en tant que composants intégrés à cette application sous la licence Qualcomm AI Stack License (les conditions complètes et avis tiers sont fournis dans le paquet ; désactiver Utiliser le processeur graphique exécute Whisper sur le processeur sans les charger).
```

### Nouveautés de cette version — 2.7.0

```text
Mots hors ligne au fil de la parole. Avec Whisper ou Cohere sur votre PC, les premiers mots apparaissent en quelques secondes et s'affinent pendant la phrase au lieu d'attendre dix secondes ou plus (désactivable sous le modèle).

Whisper sur le NPU Hexagon de Snapdragon. Sur les portables Snapdragon X Windows ARM64, Whisper Tiny, Base et Small tournent désormais automatiquement sur le NPU Hexagon via Utiliser le processeur graphique, libérant le processeur pour vos appels vidéo et basculant sur le processeur pour Large v3 Turbo ou en cas d'erreur.

Enregistrements, export Word et second écran. Transcrivez hors ligne vos fichiers audio ou vidéo (MP3, M4A, MP4, WAV, FLAC, Opus, WebM) avec minutage ; exportez en Word (.docx) avec tableau bilingue côte à côte ; et affichez les sous-titres sur un second écran dans la même langue ou une seconde langue.

Tester cet ordinateur et fiabilité. Tester cet ordinateur chronomètre vos modèles hors ligne pour vous conseiller le meilleur choix. La transcription affiche les temps, DeepL couvre 48 langues avec glossaires, un périphérique audio perdu ouvre directement les paramètres Windows, les sous-titres restent lisibles sur diapositive blanche, réafficher la surimpression ne vole plus le clavier à vos diapositives, et le parcage de cœurs sur Snapdragon ne bloque plus le décodage local.
```

### Fonctionnalités — une fonctionnalité par ligne

```text
Whisper hors ligne (99 langues, mots au fil de la parole, GPU ou NPU Hexagon Snapdragon) et Cohere Transcribe (14 langues) ; prend le relais en un clic si un moteur cloud s'arrête
Transcrivez hors ligne vos fichiers audio et vidéo (MP3, M4A, MP4, WAV, FLAC, Opus, WebM) en transcription horodatée avec Whisper ou Cohere, sans compte ni clé API
Traduction hors ligne vers l'anglais avec Whisper depuis ses 99 langues, sans clé API
Traduction cloud avec votre clé Gemini, OpenAI, DeepL (48 langues, glossaires, forfait payant, expérimental) ou Qwen ; frais fournisseur possibles ; garde-fou de dépenses
Sous-titres cloud avec votre clé Gemini, Mistral ou OpenAI (même clé que la traduction) ; jusqu'à 1 000 noms et termes, importables d'un fichier, pour Gemini, Mistral, OpenAI et Whisper
Deux langues simultanées, ou sous-titres sur un second écran (même langue ou une langue par écran), et texte original dessous quand le moteur le fournit
Captez un microphone, l'audio système, une application précise, ou les deux ; un appareil perdu propose un raccourci vers les paramètres Windows
Surimpression transparente, au premier plan et traversable par les clics, sur vos diapositives et appels ; la réafficher laisse le clavier à vos diapositives
Suivez le chat vocal des jeux en ligne dans une autre langue, dans une fenêtre indépendante sans rien injecter dans le jeu
La surimpression mémorise sa position pour chaque configuration d'écrans, avec jusqu'à six positions nommées en un clic
Tester cet ordinateur chronomètre hors ligne vos modèles Whisper et Cohere téléchargés et recommande le meilleur choix en direct et pour vos enregistrements
Modes Adapter à la fenêtre, Compact et Lecture stable ; apparence réglable, fond uniforme sur diapositive blanche et écritures de droite à gauche
Pause et reprise, annonce de pause sur la surimpression, raccourcis système facultatifs, profils de réunion, recherche de langues et favoris
Filtre d'hésitations modifiable pour la surimpression tout en conservant la transcription brute intacte
Relecture horodatée, recherche et repères en direct ; copie des dernières minutes ou dictée rapide (Ctrl+Maj+D) directement dans le presse-papiers
Export en Word (.docx, deux langues côte à côte), Markdown, texte brut, SRT et WebVTT, avec ou sans minutage
Historique local facultatif avec titres, recherche, filtre par langue parlée, réouverture, export groupé et suppression
Pilotage complet au clavier et avec le Narrateur ; suit la taille du texte et les thèmes de contraste de Windows, avec sa propre taille de texte
Fenêtre claire, sombre ou calée sur Windows ; interface en français, anglais et allemand ; paquets Windows natifs x64 et ARM64
Envoi d'une langue de sous-titres directement dans la barre de sous-titres d'une réunion Zoom avec le jeton de l'organisateur
```

### Description courte

```text
Sous-titres en direct gratuits sur vos réunions, appels et diapositives. Transcrivez en direct ou depuis un fichier hors ligne avec Whisper et Cohere, ou utilisez votre clé API cloud pour d'autres langues. Export Word, Markdown, SRT et VTT.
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
Verfolgen Sie Besprechungen, Vorträge, Videoanrufe und Präsentationen mit Live-Untertiteln direkt dort, wo alle hinschauen. Live Translation & Subtitles transkribiert Sprache lokal auf Ihrem PC mit Whisper oder Cohere Transcribe: Laden Sie einmal ein Modell herunter und nutzen Sie Live-Untertitel — oder transkribieren Sie Audio- und Videoaufnahmen — komplett offline, ohne Konto und ohne Abo. Whisper übersetzt außerdem offline ins Englische. Wenn Ihr Publikum eine andere Sprache liest, nutzen Sie einfach Ihren eigenen API-Schlüssel von Google Gemini, OpenAI, DeepL oder Qwen (Alibaba Cloud) für Live-Übersetzungen (beim Anbieter können nutzungsabhängige Kosten anfallen; DeepL erfordert einen kostenpflichtigen DeepL-API-Tarif).

Die Untertitel erscheinen in einem transparenten Overlay, das über Folien, Videoanrufen oder jeder anderen Windows-App bleibt und Mausklicks direkt zur darunterliegenden Anwendung durchlässt. Das Overlay merkt sich seine Position für jede Bildschirmanordnung und öffnet sich wieder genau dort, bis zu sechs benannte Positionen erreichen Sie mit einem Klick, und ein optionaler zweiter Bildschirm zeigt dieselben Untertitel oder eine eigene zweite Sprache. Wählen Sie genau die richtige Audioquelle: ein Raummikrofon, das Windows-Systemaudio, eine einzelne Anwendung oder Mikrofon und Systemaudio gemeinsam. In Zoom-Meetings können Sie zudem eine Untertitelsprache direkt in Zooms eigene Untertitelleiste senden – über den Untertitel-Link des Hosts; Teilnehmende schalten die Untertitel einfach in Zoom ein und müssen nichts installieren. Auch für Sprachchat in Onlinespielen eignet sich das Overlay: Starten Sie das Spiel im Fenstermodus oder randlosen Fenstermodus, damit das eigenständige Untertitelfenster sauber darüber liegt, ohne in das Spiel einzugreifen.

Für Offline-Untertitel wählen Sie ein mehrsprachiges Whisper-Modell und eine von 99 gesprochenen Sprachen oder die automatische Erkennung. Laden Sie Tiny (31 MiB), Base (57 MiB), Small (182 MiB) oder Large v3 Turbo (547 MiB) einmal herunter; danach läuft die Erkennung lokal auf Ihrer Grafikkarte (falls geeignet), auf Snapdragon-X-Notebooks mit Windows ARM64 automatisch auf der Qualcomm-Hexagon-NPU für Tiny, Base und Small (mit größeren vorkompilierten NPU-Modelldateien), oder sonst auf der CPU, ohne Internetverbindung und ohne API-Schlüssel. In 14 dieser Sprachen (Englisch, Französisch, Deutsch, Italienisch, Spanisch, Portugiesisch, Griechisch, Niederländisch, Polnisch, Chinesisch, Japanisch, Koreanisch, Vietnamesisch und Arabisch) liefert Cohere Transcribe Nano (503 MiB) oder 2B (1.340 MiB) genauere Untertitel und läuft auf dem Prozessor deutlich schneller; es transkribiert nur. Mit Whisper oder Cohere erscheinen erste Wörter schon beim Sprechen nach wenigen Sekunden und werden am Satzende verfeinert (abschaltbar), und Diesen Computer testen misst Ihre heruntergeladenen Modelle offline und empfiehlt das passende für Live-Untertitel und Aufnahmen. Die eingebaute Spracherkennung überspringt Stille und Musik, damit Whisper in einem ruhigen Raum keine Untertitel erfindet. Whisper untertitelt in der gesprochenen Sprache oder übersetzt ins Englische; wählen Sie zum Übersetzen Small, da Tiny und Base schwach übersetzen und Large v3 Turbo nur transkribiert. Für andere Zielsprachen wechseln Sie zur Cloud-Übersetzung.

Für ein mehrsprachiges Publikum übersetzen Sie live in 78 Sprachen mit Gemini, 60 mit Qwen LiveTranslate (Alibaba Cloud), 48 mit DeepL oder 13 mit OpenAI. DeepL ist als experimentell gekennzeichnet, da es noch nicht in einer echten Sitzung erprobt wurde, folgt Glossaren aus Ihrem DeepL-Konto und lehnt kostenlose DeepL-API-Schlüssel ab. Zeigen Sie zwei Sprachen gleichzeitig an oder blenden Sie den Originaltext unter der Übersetzung ein (in An Fenster anpassen oder Kompakt, sofern die Engine ihn liefert; eine zweite Sprache öffnet eine zusätzliche Cloud-Sitzung pro Audioquelle und erhöht die Anbieternutzung). Gemini, Mistral und OpenAI bieten mit eigenem API-Schlüssel auch Cloud-Untertitel in der gesprochenen Sprache – OpenAI nutzt dafür denselben Schlüssel wie für die Übersetzung. Eine eigene Liste mit bis zu 1.000 Namen und Begriffen, eingetippt, eingefügt oder aus einer Text- oder CSV-Datei importiert, hilft Gemini, Mistral, OpenAI, Qwen und Whisper bei Namen von Vortragenden, Institutionen und Abkürzungen. Stoppt eine Cloud-Engine mitten in einer Sitzung und ist ein Whisper- oder Cohere-Modell installiert, wechseln Sie mit einem Klick zu diesem Offline-Modell, ohne die Sitzung zu beenden.

Passen Sie die Darstellung an den Raum an: Schriftart, Größe, Farben, Hintergrund, Anzeigedauer und Aktualisierungstempo in den Modi An Fenster anpassen, Kompakt oder Ruhiger Lesemodus, auch für Rechts-nach-links-Schriften. Ein bearbeitbarer Füllwortfilter blendet Zögerlaute im Overlay aus, während das Originaltranskript unberührt bleibt. Speichern Sie Besprechungsprofile für wiederkehrende Räume, pausieren Sie in Pausen ohne Sitzungsbruch und zeigen Sie im Overlay einen Pausenhinweis wie „Gleich geht es weiter“. Optionale systemweite Tastenkombinationen pausieren Untertitel oder blenden das Overlay ein und aus, während Folien oder Meeting-App im Vordergrund bleiben. Bei Cloud-Engines pausiert eine optionale Kostenbremse ruhige Sitzungen automatisch und warnt, sobald geschätzte Kosten oder Sitzungsdauer Ihr Limit überschreiten.

Während der Sitzung zeigt der Tab Transkript jeden Absatz mit Startzeit: Durchsuchen Sie ihn und setzen Sie Marken für Vortragsbeginn, Sprecherwechsel oder Abschnitte, die in Exporten und im Verlauf erhalten bleiben. Möchten Sie eine fertige Aufnahme transkribieren? Klicken Sie auf Aufnahme transkribieren…, um Audio- oder Videodateien (MP3, M4A, MP4, WAV, FLAC, Opus, WebM u. a.) offline mit Whisper oder Cohere in ein zeitcodiertes Transkript zu verwandeln. Kopieren legt die letzten 5, 10 oder 30 Minuten oder das ganze Transkript als reinen Text in die Zwischenablage; für Dateien stehen Word (.docx, mit zwei Sprachen nebeneinander), Markdown, reiner Text, SRT und WebVTT bereit, mit oder ohne Zeitangaben. Für schnelle Notizen außerhalb eines Meetings klicken Sie auf Diktieren (Strg+Umschalt+D), sprechen mit jeder lokalen oder Cloud-Engine – auch mit Übersetzung – ins Mikrofon und kopieren den fertigen Text per Stoppen & kopieren direkt in die Zwischenablage, ohne Overlay oder Sitzungstranskript zu berühren. Aktivieren Sie optional den lokalen Verlauf, um abgeschlossene Untertitel fortlaufend zu sichern und Sitzungen später zu benennen, zu durchsuchen, zu filtern, erneut zu öffnen, zu exportieren oder zu löschen. Verlauf und Wiederherstellungskopie bleiben deaktiviert, bis Sie sie einschalten. Bei Whisper und Cohere wird beim Beenden noch wartendes Audio zu Ende verarbeitet, damit nichts fehlt.

Bei Whisper und Cohere verlassen weder Audio noch Aufnahmen Ihren PC; wartende Sprache liegt nur in einer automatisch gelöschten temporären Datei. Cloud-Engines streamen Audio direkt an den gewählten Anbieter, und vor dem allerersten Versand an jeden Anbieter fragt die App ausdrücklich um Erlaubnis – samt Hinweis, was der Anbieter mit dem Audio tun darf. Das Teilen mit Zoom startet nur auf Ihren Wunsch und überträgt ausschließlich Untertiteltext, niemals Audio. API-Schlüssel bleiben in der Windows-Anmeldeinformationsverwaltung. Der Entwickler erhält weder Audio noch Schlüssel, Transkripte oder Telemetrie, und die App verkauft keine Abos, Guthaben oder API-Zugänge. Ein freiwilliger Buy-Me-a-Coffee-Link unterstützt die Entwicklung, schaltet aber keine Zusatzfunktionen frei.

Nutzen Sie die Oberfläche auf Deutsch, Englisch oder Französisch, unabhängig von der Untertitelsprache. Das Bedienfenster funktioniert vollständig per Tastatur und mit der Sprachausgabe und folgt der Windows-Textgröße sowie Kontrastdesigns, mit einer eigenen Textgröße in den Einstellungen. Eine optionale Demo auf Englisch und Französisch zeigt das Overlay ohne Einrichtung; sie spielt einen vorbereiteten Text ab und erkennt keine Sprache.

Erfordert Windows 11 und die Microsoft Edge WebView2-Runtime, mit nativen Paketen für x64 und ARM64. Auf x64 benötigen Whisper und Cohere einen Prozessor mit AVX2; die Cloud-Engines laufen auch ohne. Laden Sie vor der Offline-Nutzung ein Modell herunter und erlauben Sie den Zugriff auf Ihre gewählte Audioquelle. Die Aufnahme einer einzelnen Anwendung umfasst deren Unterprozesse und Benachrichtigungen und kann mehrere Browser-Tabs einschließen. Für das Teilen mit Zoom muss der Host manuelle Untertitel aktivieren und API-Token für Drittanbieter erlauben.

Zoom ist eine Marke von Zoom Communications, Inc. Qualcomm, Snapdragon und Hexagon sind Marken oder eingetragene Marken von Qualcomm Incorporated. Live Translation & Subtitles ist weder mit Zoom noch mit Qualcomm verbunden und wird von keinem der beiden unterstützt. Das Windows-ARM64-Paket enthält Qualcomm-QNN-Laufzeitkomponenten, die ausschließlich als Bestandteil dieser App unter der Qualcomm AI Stack License bereitgestellt werden (vollständige Bedingungen und Drittanbieterhinweise liegen im Paket bei; das Ausschalten von Grafikprozessor verwenden führt Whisper ohne sie auf der CPU aus).
```

### Neu in dieser Version — 2.7.0

```text
Offline-Wörter schon beim Sprechen. Mit Whisper oder Cohere auf Ihrem PC erscheinen erste Wörter jetzt nach wenigen Sekunden und werden am Satzende verfeinert, statt zehn Sekunden oder länger zu warten (unter dem Modell abschaltbar).

Whisper auf der Hexagon-NPU von Snapdragon. Auf Snapdragon-X-Notebooks mit Windows ARM64 laufen Whisper Tiny, Base und Small automatisch auf der Hexagon-NPU, wenn Grafikprozessor verwenden aktiv ist; die CPU bleibt frei für Videoanrufe, und Large v3 Turbo oder Fehler fallen sauber auf den Prozessor zurück.

Aufnahmen transkribieren, Word-Export und zweiter Bildschirm. Wandeln Sie lokale Audio- oder Videodateien (MP3, M4A, MP4, WAV, FLAC, Opus, WebM) offline mit Whisper oder Cohere in zeitcodierte Transkripte um, exportieren Sie als Word-Dokument (.docx) mit zweisprachiger Tabelle nebeneinander und zeigen Sie Untertitel auf einem zweiten Bildschirm an.

Diesen Computer testen und stabilere Sitzungen. Diesen Computer testen misst Ihre geladenen Modelle offline und nennt die beste Wahl für Live-Untertitel und Aufnahmen. Transkripte zeigen Startzeiten, DeepL beherrscht 48 Sprachen samt Glossaren, verlorene Audiogeräte führen direkt in die Windows-Einstellungen, Untertitel bleiben über weißen Folien lesbar, das Wiedereinblenden stiehlt Folien keinen Tastaturfokus mehr, und Kernparken auf Snapdragon bremst lokales Dekodieren nicht mehr aus.
```

### Funktionen — eine Funktion pro Zeile

```text
Offline-Whisper (99 Sprachen, Wörter beim Sprechen, GPU oder Snapdragon-Hexagon-NPU) und Cohere Transcribe (14 Sprachen); einmal laden, offline nutzen oder bei Cloud-Ausfall übernehmen
Lokale Audio- und Videoaufnahmen (MP3, M4A, MP4, WAV, FLAC, Opus, WebM) mit Whisper oder Cohere komplett offline und zeitcodiert transkribieren, ohne Konto oder API-Schlüssel
Offline-Übersetzung ins Englische mit Whisper aus allen 99 Sprachen, ganz ohne API-Schlüssel
Cloud-Übersetzung mit eigenem Gemini-, OpenAI-, DeepL- (48 Sprachen, Glossare, kostenpflichtiger Tarif, experimentell) oder Qwen-Schlüssel; Kosten möglich; optionale Kostenbremse
Cloud-Untertitel mit eigenem Gemini-, Mistral- oder OpenAI-Schlüssel (wie Übersetzung); bis zu 1.000 Namen und Begriffe, auch aus Datei, für Gemini, Mistral, OpenAI und Whisper
Zwei Sprachen gleichzeitig oder Untertitel auf einem zweiten Bildschirm (gleiche Sprache oder je Bildschirm eine Sprache), auf Wunsch mit Originaltext darunter
Mikrofon, Systemaudio, eine einzelne Anwendung oder beides gemeinsam erfassen; verlorene Geräte führen mit einem Klick in die Windows-Einstellungen
Transparentes, durchklickbares Overlay über Folien, Anrufen und jeder Windows-App; beim Wiedereinblenden bleibt der Tastaturfokus bei Ihren Folien
Sprachchat in Onlinespielen in einer anderen Sprache verfolgen, in einem eigenen Fenster ohne Eingriff ins Spiel
Das Overlay merkt sich seine Position für jede Bildschirmanordnung, mit bis zu sechs benannten Positionen per Klick
Diesen Computer testen misst geladene Whisper- und Cohere-Modelle offline und empfiehlt die beste Wahl für Live-Untertitel und Aufnahmen
Modi An Fenster anpassen, Kompakt und Ruhiger Lesemodus; anpassbare Darstellung, gleichmäßiger Hintergrund über weißen Folien und Rechts-nach-links-Schriften
Pause und Fortsetzen, Pausenhinweis im Overlay, optionale systemweite Tasten, Besprechungsprofile, Sprachsuche und Favoriten
Bearbeitbarer Füllwortfilter für das Overlay, während das Originaltranskript unverändert bleibt
Transkript mit Zeitangaben live lesen, durchsuchen und mit Marken versehen; Abschnitte kopieren oder per Schnelldiktat (Strg+Umschalt+D) direkt in die Zwischenablage diktieren
Export als Word (.docx, zwei Sprachen nebeneinander), Markdown, reiner Text, SRT und WebVTT, auf Wunsch mit Zeitangaben
Optionaler lokaler Transkriptverlauf mit Titeln, Suche, Filter nach gesprochener Sprache, erneutem Öffnen, Sammelexport und Löschen
Vollständige Tastaturbedienung und Sprachausgabe; folgt Windows-Textgröße und Kontrastdesigns, mit eigener Textgröße
Bedienfenster hell, dunkel oder passend zu Windows; Oberfläche auf Deutsch, Englisch und Französisch; native Windows-Pakete für x64 und ARM64
Eine Untertitelsprache direkt in der Untertitelleiste eines Zoom-Meetings teilen, über den API-Link des Hosts
```

### Kurzbeschreibung

```text
Kostenlose Live-Untertitel über Meetings, Anrufen und Folien. Live-Sprache oder Aufnahmen offline mit Whisper und Cohere transkribieren oder per Cloud-API-Schlüssel übersetzen. Export als Word, Markdown, SRT oder VTT.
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
Whisper: internet for the initial model download (31–547 MiB; 132–728 MB with Hexagon NPU files on Snapdragon ARM64), then offline on the CPU, GPU or Hexagon NPU
Cohere Transcribe: internet for the initial model download (503 or 1,340 MiB), then offline transcription on the processor
Whisper and Cohere on x64 need a processor with AVX2, which some budget Celeron and Pentium Silver PCs lack
Cloud engines: internet, your own compatible provider account and API key; usage charges may apply
Audio-source access required for speech recognition; a microphone is needed only for microphone capture
```

Recommended memory: 8 GB; Large v3 Turbo takes about 1 GB more and Cohere 2B about 1.6 GB while it
runs. Whisper speed depends on the processor, the graphics processor or NPU, and the model; this is
not a guarantee of real-time processing on all supported hardware. Localized requirements:

### Configuration supplémentaire — français

```text
Windows 11 et Microsoft Edge WebView2 Runtime ; paquets x64 et ARM64 natifs
Whisper : Internet pour télécharger le modèle (31–547 Mio ; 132–728 Mo avec fichiers NPU Hexagon sur Snapdragon ARM64), puis hors ligne sur processeur, GPU ou NPU Hexagon
Cohere Transcribe : Internet pour télécharger le modèle (503 ou 1 340 Mio), puis transcription hors ligne sur le processeur
Whisper et Cohere sur x64 nécessitent un processeur compatible AVX2, absent de certains PC Celeron et Pentium Silver d'entrée de gamme
Moteurs cloud : Internet, votre compte et clé API compatibles ; des frais d'utilisation peuvent s'appliquer
Accès à la source audio pour la reconnaissance ; microphone nécessaire uniquement pour la capture du micro
```

### Zusätzliche Systemanforderungen — deutsch

```text
Windows 11 mit Microsoft Edge WebView2-Runtime; native Pakete für x64 und ARM64
Whisper: Internet für den Modelldownload (31–547 MiB; 132–728 MB mit Hexagon-NPU-Dateien auf Snapdragon ARM64), danach offline auf CPU, GPU oder Hexagon-NPU
Cohere Transcribe: Internet für den Modelldownload (503 oder 1.340 MiB), danach Offline-Transkription auf der CPU
Whisper und Cohere auf x64 erfordern einen Prozessor mit AVX2; manche günstigen Celeron- und Pentium-Silver-PCs haben keinen
Cloud-Engines: Internet, eigenes kompatibles Konto und API-Schlüssel; nutzungsabhängige Kosten möglich
Zugriff auf die Audioquelle für Spracherkennung; ein Mikrofon ist nur für Mikrofonaufnahme erforderlich
```

## Copyright and trademark info

Enter in each language's Partner Center listing under **Additional information → Copyright and
trademark info**:

### English (United States)

```text
© 2026 Frédérick Madore (MIT). Third-party notices in package. Zoom is a trademark of Zoom Communications, Inc. Qualcomm, Snapdragon and Hexagon are trademarks of Qualcomm Incorporated.
```

### Français (France)

```text
© 2026 Frédérick Madore (MIT). Avis tiers dans le paquet. Zoom est une marque de Zoom Communications, Inc. Qualcomm, Snapdragon et Hexagon sont des marques de Qualcomm Incorporated.
```

### Deutsch (Deutschland)

```text
© 2026 Frédérick Madore (MIT). Drittanbieterhinweise im Paket. Zoom ist eine Marke von Zoom Communications, Inc. Qualcomm, Snapdragon und Hexagon sind Marken von Qualcomm Incorporated.
```

## Additional license terms

Enter in each language's Partner Center listing under **Additional information → Additional license
terms**:

### English (United States)

```text
Live Translation & Subtitles is open-source software licensed under the MIT License (https://github.com/fmadore/Live-translation/blob/main/LICENSE). Third-party open-source licence notices are included in the app under licenses/.

The Windows ARM64 package additionally includes proprietary Qualcomm AI Engine Direct (QNN) HTP runtime libraries (QnnHtp.dll, QnnSystem.dll, QnnHtpV73Stub.dll, libQnnHtpV73Skel.so and libqnnhtpv73.cat) under npu-runtime/, distributed solely in object code format as incorporated in this app under Qualcomm's AI Stack License. The complete Qualcomm AI Stack License (npu-runtime/Qualcomm_LICENSE.pdf) and upstream notice files (npu-runtime/onnxruntime-qnn-ThirdPartyNotices.txt, npu-runtime/onnxruntime-ThirdPartyNotices.txt) are included in the Windows ARM64 package and must not be removed or altered. Under Qualcomm's AI Stack License, those Qualcomm QNN runtime libraries may not be redistributed standalone, reverse engineered, decompiled or disassembled; are subject to U.S. export control and economic sanctions laws; may not be used for prohibited ("Unacceptable Risk") applications listed in Section 2(d) of Qualcomm_LICENSE.pdf; and Qualcomm advises against using them in connection with high-risk applications listed in Section 2(e) (such as education and vocational training, employment, essential private or public services, law enforcement, migration/asylum/border control, administration of justice, democratic processes or consequential decision-making). Turning off "Use the graphics processor" in Settings runs Whisper on the CPU without loading the Qualcomm QNN runtime.

Optional precompiled Whisper NPU models downloaded on demand on Snapdragon PCs are distributed by Qualcomm AI Hub under the Apache License, Version 2.0 (converted from OpenAI Whisper, MIT License).
```

### Français (France)

```text
Live Translation & Subtitles est un logiciel open source sous licence MIT (https://github.com/fmadore/Live-translation/blob/main/LICENSE). Les avis de licences open source tiers figurent dans l'application sous licenses/.

Le paquet Windows ARM64 inclut en outre des bibliothèques d'exécution propriétaires Qualcomm AI Engine Direct (QNN) HTP (QnnHtp.dll, QnnSystem.dll, QnnHtpV73Stub.dll, libQnnHtpV73Skel.so et libqnnhtpv73.cat) sous npu-runtime/, distribuées uniquement sous forme de code objet intégré à cette application selon la licence Qualcomm AI Stack License. Le texte complet (npu-runtime/Qualcomm_LICENSE.pdf) et les avis tiers d'origine (npu-runtime/onnxruntime-qnn-ThirdPartyNotices.txt, npu-runtime/onnxruntime-ThirdPartyNotices.txt) sont inclus dans le paquet Windows ARM64 et ne doivent pas être supprimés ni modifiés. Selon cette licence, ces bibliothèques Qualcomm QNN ne peuvent pas être redistribuées séparément ni faire l'objet d'ingénierie inverse, de décompilation ou de désassemblage ; elles sont soumises aux lois américaines sur le contrôle des exportations et les sanctions économiques ; elles ne peuvent pas être utilisées pour les usages interdits (« Unacceptable Risk ») de la section 2(d) de Qualcomm_LICENSE.pdf ; et Qualcomm déconseille leur usage dans les applications à haut risque de la section 2(e) (notamment éducation et formation professionnelle, emploi, services publics ou privés essentiels, forces de l'ordre, migration/asile/frontières, justice, processus démocratiques ou décisions à conséquences majeures). Désactiver « Utiliser le processeur graphique » exécute Whisper sur le processeur sans charger l'exécution Qualcomm QNN.

Les modèles Whisper NPU précompilés téléchargés à la demande sur PC Snapdragon sont distribués par Qualcomm AI Hub sous licence Apache 2.0 (convertis depuis OpenAI Whisper, licence MIT).
```

### Deutsch (Deutschland)

```text
Live Translation & Subtitles ist Open-Source-Software unter der MIT-Lizenz (https://github.com/fmadore/Live-translation/blob/main/LICENSE). Lizenzhinweise zu Open-Source-Komponenten Dritter liegen in der App unter licenses/ bei.

Das Windows-ARM64-Paket enthält zusätzlich proprietäre Laufzeitbibliotheken für Qualcomm AI Engine Direct (QNN) HTP (QnnHtp.dll, QnnSystem.dll, QnnHtpV73Stub.dll, libQnnHtpV73Skel.so und libqnnhtpv73.cat) unter npu-runtime/, die ausschließlich als Bestandteil dieser App im Objektcodeformat unter der Qualcomm AI Stack License bereitgestellt werden. Der vollständige Lizenztext (npu-runtime/Qualcomm_LICENSE.pdf) sowie die zugehörigen Drittanbieterhinweise (npu-runtime/onnxruntime-qnn-ThirdPartyNotices.txt, npu-runtime/onnxruntime-ThirdPartyNotices.txt) sind im Windows-ARM64-Paket enthalten und dürfen nicht entfernt oder verändert werden. Nach der Qualcomm AI Stack License dürfen diese Qualcomm-QNN-Bibliotheken nicht eigenständig weitergegeben, zurückentwickelt, dekompiliert oder disassembliert werden; sie unterliegen den US-Exportkontroll- und Sanktionsgesetzen; sie dürfen nicht für die in Abschnitt 2(d) von Qualcomm_LICENSE.pdf untersagten Anwendungen („Unacceptable Risk“) verwendet werden; und Qualcomm rät von der Verwendung für Hochrisikoanwendungen nach Abschnitt 2(e) ab (u. a. Bildung und Berufsbildung, Beschäftigung, wesentliche private oder öffentliche Dienste, Strafverfolgung, Migration/Asyl/Grenzkontrolle, Rechtspflege, demokratische Prozesse oder folgenreiche Entscheidungen). Durch Ausschalten von „Grafikprozessor verwenden“ läuft Whisper auf der CPU, ohne die Qualcomm-QNN-Laufzeit zu laden.

Optionale vorkompilierte Whisper-NPU-Modelle, die auf Snapdragon-PCs auf Abruf geladen werden, stammen von Qualcomm AI Hub unter der Apache-Lizenz 2.0 (konvertiert aus OpenAI Whisper, MIT-Lizenz).
```

## Notes for certification

```text
Product: Live Translation & Subtitles. Product ID: 9PFB8LR3RR9X. Version: 2.7.0.0, native x64 and ARM64. Windows 11 with Edge WebView2 Runtime. Since 2.6.0, this update adds offline recording transcription (Whisper or Cohere on a chosen audio or video file), Word (.docx) export with side-by-side bilingual tables, captions on a second display, live early words for local Whisper and Cohere, Test this computer (offline model benchmarking), Whisper Tiny/Base/Small acceleration on Snapdragon X Hexagon NPUs (ARM64), transcript timestamps, DeepL 48 languages and account glossaries, and reliability fixes (Snapdragon core parking, white-slide readability, overlay focus, unplugged-output notices, local problem log). Manifests now declare EN, FR and DE; no new MSIX capability or product declaration. ARM64 only bundles whisper-npu.exe and npu-runtime/ (ONNX Runtime 1.30.0, telemetry disabled; Qualcomm QNN 2.7.0 HTP binaries with Qualcomm_LICENSE.pdf and notices); downloading Tiny, Base or Small on a Snapdragon laptop with Hexagon NPU fetches verified Apache 2.0 archives from qaihub-public-assets.s3.us-west-2.amazonaws.com alongside Hugging Face's GGML file. x64 packages are unchanged. The privacy policy (effective 27 December 2026) covers these additions. Store copies never check GitHub for updates. Nine of ten screenshots per language were retaken on 28 December 2026.

Optional Captions in Zoom (off until started): the toolbar's Zoom captions button opens a dialog where the user pastes the Zoom host's caption API token (Show Captions > Set up manual captioner > Copy the API token) and clicks Start sharing. Until Stop sharing or quit, the app posts finished caption text in one language over HTTPS directly to that zoom.us or zoomgov.com address (including offline Whisper or demo captions); no audio, API key or device data is sent, and no developer server is involved. The dialog states that caption text is sent to Zoom above Start sharing, and the link is never saved. To test: host a Zoom meeting (free Basic works) with Manual captions and third-party caption API tokens enabled, paste the API token, click Start sharing, Send test caption, then run the demo or Whisper. Without Zoom, pasting any non-Zoom https address is refused locally with an explanation. Zoom is named descriptively only; no Zoom logo or affiliation.

Voluntary support link (Store Policy 10.8.2): Support development in Settings > App and the idle start-screen credit open https://buymeacoffee.com/fmadore in the default browser. Buy Me a Coffee handles authentication and payment on its own site. No in-app purchase, no financial data collected, and donations unlock or change nothing. Never shown during a session and never prompted. The Product declaration "This product allows users to make purchases, but does not use the Microsoft Store commerce system" is ticked for this link.

Real speech recognition without a paid account or API key:
1. A clean install opens on Subtitles / On this computer / Base / Detect automatically, with the default microphone selected. No download or capture starts automatically. On an x64 processor without AVX2, On this computer is listed as unavailable with the reason and a clean install opens on Built-in demo instead; use the setup-free check below. Choose the microphone or system audio source. Grant microphone access if using a microphone. Existing saved setups are preserved on upgrade.
2. Choose the spoken language or Detect automatically. Download Tiny (about 31 MiB; 132 MB with Hexagon NPU files on Snapdragon ARM64) for the lightest setup, or Base (about 57 MiB; 230 MB on Snapdragon ARM64). The initial HTTPS model download needs internet access; the model is not bundled. No account or key is needed.
3. Start captioning (or click Rehearse to play a bundled recording with no microphone) and speak a few sentences or play speech on the selected output. Allow for processing time; on a PC with a suitable graphics processor or Snapdragon Hexagon NPU, captions arrive sooner. The Use the graphics processor switch under the model turns hardware acceleration off. Verify captions in the operator window and overlay, elapsed time and input levels.
4. Optional recording check: under Where the audio comes from, click Transcribe a recording…, choose any audio or video file, click Download if needed, then Transcribe. Export the resulting transcript as Word (.docx), Markdown, plain text, SRT or WebVTT.
5. Optional offline translation: choose Translation, then On this computer, keep English as the caption language, choose the spoken language or Detect automatically, and download Small (about 182 MiB; 728 MB on Snapdragon ARM64). Speak or play non-English speech, or click Rehearse to play a bundled French recording with no microphone: English captions appear with no account or key. Tiny and Base also work but translate poorly.

Setup-free display check if capture hardware or model downloads are unavailable:
In Subtitles, select Built-in demo in the engine list, choose English and click Start demo subtitles. The bundled English/French script exercises status, meter animation, timer, overlay, Stop and export without devices, network or credentials. Repeat with French. It is explicitly a scripted demo and does not recognize speech; Whisper above is the first-launch local speech engine.

Optional cloud features:
Gemini/OpenAI/DeepL/Qwen translation and Gemini/Mistral/OpenAI subtitles require the user's compatible third-party account and API key and may incur provider charges. The app supplies no cloud account or credits. Keys are entered in the app and kept in Windows Credential Manager. Cloud testing requires suitable test credentials to be arranged separately before submission. Never place a personal key in public listing fields or screenshots. Choose two supported translation targets to check bilingual output; this creates a second provider session per audio source. Original speech is shown only when the provider supplies it. Mistral subtitles use Voxtral Realtime 3.1 (voxtral-mini-transcribe-realtime-3-1), which Mistral lists as a public preview, and also send the user's optional spoken-language hint when set (as Gemini and OpenAI subtitles do). DeepL translation (DeepL Voice API, by DeepL SE), which the app marks as experimental because it has not yet run in a live session, supports 48 languages and optional DeepL account glossaries and needs a key from a paid DeepL API plan: the Voice API is not on DeepL's free API. Without one, saving a free DeepL API key (one ending in :fx) for DeepL shows the app's refusal, with its reason, and no request is made. Qwen translation needs an Alibaba Cloud Model Studio API key created in the Singapore region; a key from another region is refused by the service. Before the first session or rehearsal with Gemini, OpenAI, Mistral, DeepL or Qwen, the app asks once for that provider: it names the provider, says that the captured audio goes to it under the user's own account, key and terms (including what Google or Mistral may do with the audio), and gives the privacy policy's address. Choose Send to (the provider's name) to continue; Cancel, which has the focus, starts nothing. Both Gemini engines share one answer, and so do both OpenAI engines. Entries in the optional Names and terms list, shown in the setup for Gemini translation, Gemini subtitles, Mistral, OpenAI subtitles, Qwen and Whisper, are sent to Gemini, Mistral, OpenAI or Alibaba Cloud (Qwen) with the session (the whole list of up to 1,000 entries to Gemini subtitles; the first 100 entries to Gemini translation via systemInstruction, Mistral, OpenAI subtitles and Qwen); Whisper keeps them on the PC, and OpenAI and DeepL translation are not sent them. Gemini subtitles also run the bundled local Silero voice-activity model on the PC to mark natural speech pauses.

The full-trust desktop process performs WASAPI/microphone capture, Whisper transcription and translation (on the processor, on the graphics processor through whisper-vulkan.exe, or on a Snapdragon Hexagon NPU on Windows ARM64 through whisper-npu.exe and its bundled npu-runtime/ libraries with telemetry disabled), Cohere transcription (on the processor, through transcribe-helper.exe), speech detection with a bundled model, user-requested verified model downloads (from Hugging Face, plus Qualcomm AI Hub on Snapdragon ARM64), Credential Manager access, window/overlay management and explicit transcript export. Whisper and Cohere buffer pending audio in an automatically deleted local temporary file. Cloud engines send audio directly to the selected provider. Captions in Zoom, when the user starts it, sends caption text directly to the Zoom address the user pasted. There is no developer relay, telemetry, driver, service, auto-start task, Windows AI component or required speech language pack.
```

Resolve cloud test credentials or Microsoft reviewer access requirements before submission;
the credential-free Whisper and demo routes do not establish acceptance of cloud features.

## Screenshots

One caption per image in [`store-screenshots/`](store-screenshots/README.md), in each
listing language (`1920×1080`, Dark theme). Nine of the ten were retaken on 28 December 2026 for
2.7.0; `2-overlay.png` stays unchanged. Each caption is under 200 characters.

| Image | English | Français | Deutsch |
| --- | --- | --- | --- |
| 1 — Offline subtitles | Free offline subtitles on your PC with Whisper or Cohere Transcribe: pick an audio source, check pre-flight, and start. | Sous-titres hors ligne gratuits sur votre PC avec Whisper ou Cohere Transcribe : choisissez la source, vérifiez et démarrez. | Kostenlose Offline-Untertitel auf Ihrem PC mit Whisper oder Cohere Transcribe: Quelle wählen, prüfen und starten. |
| 2 — Overlay | Keep captions visible over your slides or video call in a transparent, click-through overlay. | Gardez les sous-titres visibles sur vos diapositives ou appels, dans une surimpression traversable par les clics. | Untertitel bleiben über Folien oder Videoanrufen sichtbar, in einem transparenten, durchklickbaren Overlay. |
| 3 — Bilingual & positions | Show two translation languages with original speech, live cost estimate, and one-click saved overlay positions. | Affichez deux langues de traduction avec le texte original, le coût estimé et vos positions enregistrées en un clic. | Zwei Übersetzungssprachen mit Originaltext, Kostenschätzung und gespeicherten Overlay-Positionen per Klick anzeigen. |
| 4 — Engines & glossary | Choose Gemini, OpenAI, DeepL, Qwen or offline Whisper, and add custom names and terms for accurate spelling. | Choisissez Gemini, OpenAI, DeepL, Qwen ou Whisper hors ligne, et ajoutez vos noms et termes pour une orthographe fidèle. | Gemini, OpenAI, DeepL, Qwen oder Offline-Whisper wählen und eigene Namen und Begriffe für exakte Schreibweisen nutzen. |
| 5 — Transcript & notices | Search the live transcript, drop timestamped markers, export Word, SRT or Markdown, and show break notices on the overlay. | Cherchez dans la transcription en direct, posez des repères minutés, exportez en Word, SRT ou Markdown et affichez une annonce de pause. | Live-Transkript durchsuchen, Zeitmarken setzen, als Word, SRT oder Markdown exportieren und Pausenhinweise im Overlay einblenden. |
| 6 — Captions in Zoom | Send one caption language directly into a Zoom meeting's built-in caption bar using the host's API token. | Envoyez une langue de sous-titres directement dans la barre de sous-titres de Zoom avec le jeton d'API de l'organisateur. | Eine Untertitelsprache direkt in Zooms eigene Untertitelleiste senden – einfach über den API-Link des Hosts. |
| 7 — Appearance | Choose caption size, typeface and colours, with presets previewed on both a bright and a dark slide. | Choisissez la taille, la police et les couleurs, avec des préréglages prévisualisés sur une diapositive claire et une sombre. | Größe, Schrift und Farben wählen, mit Voreinstellungen in der Vorschau auf einer hellen und einer dunklen Folie. |
| 8 — Reading | Set the reading pace: Stable reading holds captions still, and your own filler-word list hides “um” and “uh”. | Réglez le rythme de lecture : la lecture stable fige les sous-titres, et votre liste masque les « euh ». | Lesetempo einstellen: Der ruhige Lesemodus hält Untertitel still, und eine eigene Füllwortliste blendet Verzögerungslaute aus. |
| 9 — History | Browse saved sessions, search past transcripts, rename meetings and export Word, plain text, Markdown or timed subtitles. | Parcourez vos séances enregistrées, cherchez dans les transcriptions, renommez et exportez en Word, texte, Markdown ou sous-titres minutés. | Gespeicherte Sitzungen durchsuchen, Transkripte lesen, umbenennen und als Word, Text, Markdown oder Untertitel exportieren. |
| 10 — Spending guard & app | Guard cloud spending with idle auto-pause and cost or duration alerts, keep running in the tray, and use keyboard shortcuts. | Maîtrisez vos coûts cloud avec la pause automatique et les alertes de budget ou de durée, la zone de notification et les raccourcis. | Cloud-Kosten mit automatischer Pause und Budget- oder Zeitwarnungen steuern, im Infobereich nutzen und per Tastatur bedienen. |
