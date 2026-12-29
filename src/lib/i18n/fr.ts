// The French catalog.
//
// The wording follows the French Store copy in `docs/store-listing.md`, which was written
// first and is what a French-speaking operator will have read before installing:
// **surimpression** for the overlay, **transcription** for the transcript, **démonstration
// intégrée** for the built-in demo, **zone de notification** for the tray, **Gestionnaire
// d'informations d'identification Windows** for Credential Manager.
//
// Two typographic conventions, both invisible in a diff and both enforced by `i18n.test.ts`
// rather than left to good intentions:
//
// - The space before a colon, question mark, semicolon or exclamation mark is a
//   **non-breaking space** (U+00A0), as French requires. Without it a line break can strand
//   the punctuation on its own line — and in a rail this dense, that is where lines break.
// - The apostrophe is the typographic one (U+2019), not the straight quote, matching the
//   Store copy.
//
// Product names are not translated (Gemini, OpenAI, Voxtral, DeepL, WASAPI, Zoom, Teams,
// Markdown), and neither are the two Windows setting paths an operator has to find on their
// own screen.

import type { Messages } from './en';

export const fr: Messages = {
	appMenu: {
		about: 'À propos de Live Translation',
		settings: 'Réglages…',
		services: 'Services',
		hide: 'Masquer Live Translation',
		hideOthers: 'Masquer les autres',
		quit: 'Quitter Live Translation',
		file: 'Fichier',
		closeWindow: 'Fermer la fenêtre',
		edit: 'Édition',
		undo: 'Annuler',
		redo: 'Rétablir',
		cut: 'Couper',
		copy: 'Copier',
		paste: 'Coller',
		selectAll: 'Tout sélectionner',
		view: 'Présentation',
		fullScreen: 'Activer ou quitter le mode plein écran',
		window: 'Fenêtre',
		minimize: 'Placer dans le Dock',
		zoom: 'Réduire/agrandir',
		help: 'Aide'
	},
	design: {
		geminiTranscribeSummary: 'Écrit la parole mot pour mot, hésitations comprises.',
		captions: 'Sous-titres',
		reading: 'Lecture',
		app: 'Application',
		applies: 'Les modifications s’appliquent immédiatement.',
		clearFilters: 'Effacer les filtres',
		newProfile: 'Enregistrer la configuration…',
		updateProfile: 'Mettre à jour avec la configuration actuelle',
		rename: 'Renommer',
		saveName: 'Enregistrer le nom',
		manageProfiles: 'Gérer les profils',
		desktopOnly:
			'Ouvrez l’application de bureau pour charger les profils et consulter les sessions enregistrées.',
		selectSession: 'Choisissez une session à lire ou à exporter.',
		custom: 'Personnaliser…',
		trayOpen: 'Ouvrir la fenêtre',
		trayQuit: 'Quitter',
		trayStop: 'Arrêter la session',
		trayShow: 'Afficher les sous-titres',
		trayHide: 'Masquer les sous-titres',
		trayElapsed: (minutes: number) =>
			minutes < 60
				? `${minutes} min`
				: `${Math.floor(minutes / 60)} h ${String(minutes % 60).padStart(2, '0')}`
	},
	usability: {
		hold: 'Durée des sous-titres terminés (secondes)',
		holdHint:
			'Adapter à la fenêtre et Compact uniquement. La lecture stable conserve les sous-titres jusqu’à leur défilement ou l’arrêt de la session.',
		holdLocal: (seconds: number) =>
			`Au moins ${seconds} secondes avec un modèle sur cet ordinateur, dont les sous-titres peuvent arriver à 10 secondes d’intervalle.`,
		pace: 'Actualisation des sous-titres',
		immediate: 'Immédiate',
		steady: 'Plus stable',
		paceHint:
			'Le mode plus stable regroupe les résultats partiels toutes les 450 ms. Le texte final apparaît immédiatement. Les corrections du fournisseur restent possibles.',
		bright: 'Diapositive claire',
		dark: 'Diapositive sombre',
		sample: 'Sous-titres pour tous',
		preset: 'Préréglages de lecture',
		standard: 'Standard',
		projector: 'Grande salle',
		contrast: 'Contraste élevé',
		previewHint:
			'Exemple à la taille choisie ; la surimpression peut avoir une largeur différente.',
		geminiVerbatim:
			'Les sous-titres Gemini sont transcrits mot pour mot, hésitations et faux départs compris. Masquer les hésitations les retire de la surimpression, la transcription les conserve.',
		profiles: 'Profils de réunion',
		profileName: 'Nom du profil',
		saveProfile: 'Enregistrer la configuration',
		loadProfile: 'Charger le profil',
		deleteProfile: 'Supprimer le profil',
		confirmDelete: 'Supprimer définitivement',
		profileHint:
			'Enregistre la configuration, l’apparence et la position sur ce PC, sans clé API. Chargez à l’arrêt et vérifiez les périphériques. Sélectionnez à nouveau l’application à capturer.',
		profileLoaded: 'Profil chargé. Vérifiez les périphériques et la position avant de démarrer.',
		profileMissing:
			'Un périphérique audio est absent ; celui par défaut de Windows est sélectionné. Vérifiez-le avant de démarrer.',
		profileSaved: 'Profil enregistré.',
		chooseProfile: 'Choisir un profil',
		title: 'Titre de la session',
		saveTitle: 'Enregistrer le titre',
		search: 'Rechercher dans les titres et les transcriptions',
		from: 'À partir du',
		to: 'Jusqu’au',
		dateFormat: 'AAAA-MM-JJ',
		chooseDate: 'Choisir une date',
		invalidDate: 'Saisissez une date valide : AAAA-MM-JJ.',
		language: 'Langue des sous-titres',
		allLanguages: 'Toutes les langues',
		unknownLanguage: 'Détection automatique / inconnue',
		noMatches: 'Aucune session correspondante.',
		titleSaved: 'Titre de la session enregistré.',
		shortcuts: 'Raccourcis clavier',
		shortcutHint:
			'Lorsque la fenêtre principale est active, hors des champs de saisie et des boîtes de dialogue.',
		shortcutStart: 'Démarrer / arrêter la session',
		shortcutDictate: 'Dicter dans le presse-papiers / arrêter et copier',
		shortcutOverlay: 'Afficher / masquer la surimpression',
		shortcutSize: 'Agrandir / réduire les sous-titres',
		shortcutDirection:
			'Basculer la langue des sous-titres entre vos deux premiers favoris, avant de démarrer',
		shortcutPause: 'Mettre en pause / reprendre les sous-titres',
		shortcutMarker: 'Ajouter un repère à la transcription pendant le sous-titrage',
		shortcutFind: 'Rechercher dans la transcription, dans l’onglet Transcription',
		globalShortcuts: 'Utiliser les raccourcis lorsque d’autres applications sont au premier plan',
		globalShortcutsNote:
			'Désactivé par défaut. Pendant une session, même en pause, ces deux raccourcis fonctionnent aussi lorsque des diapositives ou une application de réunion sont au premier plan. L’application ne reçoit que ces deux combinaisons de touches, rien d’autre de ce que vous tapez. Démarrer et arrêter restent dans cette fenêtre.',
		globalRefused: (keys: string, count: number) =>
			`Impossible d’enregistrer ${keys} : une autre application ${count === 1 ? 'l’utilise' : 'les utilise'} déjà. Les raccourcis de cette fenêtre fonctionnent toujours.`,
		desktopAsking: 'Votre bureau demande si l’application peut utiliser ces raccourcis.',
		desktopGranted:
			'Votre bureau réserve ces raccourcis à l’application. Vous pouvez les changer dans les réglages du bureau.',
		desktopNoKeys: 'Aucune touche',
		desktopChoose:
			'Votre bureau n’a pas encore de touches pour cela. Choisissez-les dans ses réglages.',
		desktopRefused:
			'Votre bureau n’a pas accordé ces raccourcis à l’application. Activez cette option pour réessayer.',
		desktopMissing:
			'Ce bureau n’accorde aucun raccourci aux applications. Dans ses réglages de clavier, ajoutez un raccourci pour chacune de ces commandes.',
		listening: 'À l’écoute — aucun signal audio récent',
		silenced:
			'Du son est diffusé, mais seul du silence arrive — le système empêche peut-être cette application de l’enregistrer',
		audio: 'Réception audio',
		captions: 'Réception des sous-titres',
		stale:
			'Le son arrive, mais aucun sous-titre depuis 15 secondes. Vérifiez le fournisseur et la connexion.',
		connecting: 'Connexion…',
		reconnecting: 'Reconnexion…',
		paused: 'En pause — la capture continue, rien n’est envoyé',
		error: 'Source arrêtée avec une erreur',
		idle: 'Source arrêtée',
		activity: 'État des entrées en direct',
		titleHint: 'Laissez vide pour utiliser la date de la session.'
	},
	locale: {
		/** Name of this language, written in this language, for the language selector. */
		name: 'Français',
		/** BCP 47 tag used for dates, times and number formatting. */
		tag: 'fr-FR',
		label: 'Langue de l’interface',
		note: 'Change l’application, pas les sous-titres.'
	},
	theme: {
		label: 'Thème',
		system: 'Système',
		light: 'Clair',
		dark: 'Sombre',
		note: '« Système » suit le mode d’application clair ou sombre de Windows. La surimpression des sous-titres garde ses propres couleurs.'
	},

	textSize: {
		label: 'Taille du texte',
		standard: (percent: string) => `${percent} (par défaut)`,
		note: 'Agrandit ou réduit le texte de cette fenêtre, en plus de la taille du texte réglée dans Windows (Paramètres > Accessibilité > Taille du texte). La surimpression des sous-titres garde sa propre taille.'
	},

	// The product's own name is not translated — the Store lists it in English, and inventing a
	// French one would give the same app a third name. The line under it is prose, so it is.
	app: {
		name: 'Live Translation & Subtitles'
	},

	keys: {
		ctrl: 'Ctrl',
		control: 'Ctrl',
		alt: 'Alt',
		shift: 'Maj',
		space: 'Espace',
		d: 'D',
		o: 'O',
		m: 'M',
		f: 'F',
		up: '↑',
		down: '↓',
		p: 'P',
		f2: 'F2'
	},

	state: {
		idle: 'Inactif',
		connecting: 'Connexion',
		running: 'En direct',
		reconnecting: 'Reconnexion',
		paused: 'En pause',
		error: 'Erreur',
		/** Shown in place of "Live" while the bundled demonstration is playing. */
		demo: 'Démo',
		dictating: 'Dictée',
		transcribing: 'Transcription'
	},

	/** Spoken by the status region on a state change. Never drawn. */
	announce: {
		idle: 'Session inactive.',
		connecting: 'Connexion au moteur de sous-titrage.',
		running: 'Les sous-titres sont en direct.',
		reconnecting: 'Connexion perdue — reconnexion en cours.',
		paused: 'Sous-titres en pause. Rien n’est envoyé au moteur de sous-titrage.',
		error: 'Erreur de session.'
	},

	mode: {
		translate: 'Traduction',
		transcribe: 'Sous-titres'
	},

	source: {
		microphone: 'Micro de la salle',
		system: 'Audio système',
		both: 'Les deux',
		/** The microphone tile and meter while the built-in demonstration is selected. */
		demo: 'Audio de démo',
		/** The source chip during a rehearsal, which plays a bundled recording. */
		sample: 'Échantillon',
		recording: 'Enregistrement'
	},

	whisper: {
		cost: 'Sur cet ordinateur — aucun frais d’API',
		title: 'Transcription locale',
		language: 'Langue parlée',
		auto: 'Détection automatique',
		languageHint:
			'Transcrire dans la langue parlée. Choisissez une langue si vous la connaissez ; la détection automatique couvre les langues prises en charge.',
		model: 'Modèle',
		tiny: 'Tiny — le plus rapide',
		base: 'Base — équilibré',
		small: 'Small — plus précis',
		turbo: 'Large v3 Turbo — le plus précis de Whisper',
		'cohere-nano': 'Cohere Nano — rapide et précis, 14 langues',
		cohere: 'Cohere 2B — le plus précis, 14 langues',
		names: {
			tiny: 'Tiny',
			base: 'Base',
			small: 'Small',
			turbo: 'Large v3 Turbo',
			'cohere-nano': 'Cohere Nano',
			cohere: 'Cohere 2B'
		},
		turboHint:
			'Le modèle le plus précis, et le plus lourd : il suit la parole sur un processeur graphique ou un processeur rapide. Essayez-le avant un événement.',
		cannotTranslate: (model: string) =>
			`${model} transcrit seulement et ne traduit pas. Choisissez Small pour traduire vers l’anglais.`,
		cohereHint:
			'Cohere Transcribe 2 connaît 14 langues : anglais, français, allemand, italien, espagnol, portugais, grec, néerlandais, polonais, chinois, japonais, coréen, vietnamien et arabe. Il fonctionne sur le processeur, plus vite que Whisper à précision égale, transcrit seulement et n’utilise pas les noms et termes.',
		cohereEngine: 'Cohere',
		previews: 'Afficher les mots au fil de la parole',
		previewsNote:
			'Les premiers mots s’affichent en quelques secondes et sont corrigés une fois la phrase terminée. Sinon, chaque sous-titre arrive entier et plus tard, et l’ordinateur a moins à faire.',
		graphics: 'Utiliser le processeur graphique',
		graphicsNote:
			'Plus rapide si l’ordinateur a un processeur graphique adapté ou un NPU Hexagon ; sinon, ou en cas d’échec, Whisper fonctionne sur le processeur.',
		download: 'Télécharger le modèle',
		sizeMb: (mb: number) => `${mb}\u00a0Mo`,
		downloadSized: (model: string, mb: number) => `Télécharger ${model} (${mb}\u00a0Mo)`,
		downloadNpu: (mb: number) => `Télécharger les fichiers NPU (${mb}\u00a0Mo)`,
		remove: 'Supprimer le modèle',
		cancel: 'Annuler le téléchargement',
		ready: 'Modèle prêt pour la transcription hors ligne.',
		missing: 'Téléchargez un modèle avant de démarrer.',
		downloading: 'Téléchargement du modèle…',
		privacy:
			'Le son est traité sur cet ordinateur. Le son en attente est conservé dans un fichier temporaire, supprimé à la fin du traitement. Aucun frais d’API.',
		hint: 'Les modèles Whisper prennent en charge 99 langues. La précision et la vitesse varient selon la langue et l’ordinateur.',
		processing: 'Finalisation de la transcription…',
		pending: 'Son en attente de traitement',
		discard: 'Abandonner le son restant',
		discardConfirm:
			'Abandonner le son restant ? Les sous-titres déjà produits seront conservés, mais la transcription sera incomplète.',
		discarding: 'Abandon du son restant…',
		engineGraphics: (device?: string) =>
			device
				? `Dernière session : processeur graphique (${device}).`
				: 'Dernière session : processeur graphique.',
		engineNpu: (device?: string) =>
			device ? `Dernière session : NPU (${device}).` : 'Dernière session : NPU.',
		engineProcessor: 'Dernière session : processeur.',
		engineFallback:
			'Le processeur graphique n’a pas pu être utilisé : Whisper décode donc sur le processeur. Ce qu’il a signalé :',
		cpuUnsupported: (missing: string) =>
			`Indisponible sur ce processeur (il lui manque ${missing}). Les autres moteurs fonctionnent.`,
		translateTitle: 'Traduction locale vers l’anglais',
		translateLanguageHint:
			'La langue à partir de laquelle Whisper traduit. Choisissez-la si vous la connaissez ; la détection automatique couvre les langues prises en charge.',
		translateHint:
			'Traduit la parole de l’une des 99 langues prises en charge vers l’anglais uniquement. Choisissez Small : Tiny et Base traduisent mal.'
	},
	computerTest: {
		test: 'Tester cet ordinateur',
		stop: 'Arrêter le test',
		note: 'Chronomètre chaque modèle téléchargé sur un court enregistrement, pour voir lesquels suivent la parole en direct ici. Le test prend jusqu’à une minute par modèle et n’envoie rien.',
		testing: (model: string, n: number, of: number) =>
			of > 1 ? `Test de ${model}, ${n} sur ${of}…` : `Test de ${model}…`,
		table: 'Vitesse des modèles sur cet ordinateur',
		model: 'Modèle',
		keepsUp: 'Suit',
		two: 'deux sources',
		one: 'une source',
		recordingsOnly: 'enregistrements seulement',
		none: 'rien',
		hour: 'Une heure prend',
		overTwoHours: 'plus de 2 h',
		live: (model: string) => `Le meilleur ici pour les sous-titres en direct\u00a0: ${model}.`,
		recordings: (model: string) => `Le meilleur pour les enregistrements\u00a0: ${model}.`,
		noneKeepsUp:
			'Aucun de ces modèles ne suit la parole en direct sur cet ordinateur. Un moteur dans le cloud le ferait\u00a0: c’est son fournisseur qui fait le travail.',
		use: (model: string) => `Utiliser ${model}`,
		worthTrying: (model: string, mb: number) =>
			`${model} (${mb}\u00a0Mo) est plus précis et suivrait sans doute aussi. Choisissez-le ci-dessus pour le télécharger, puis refaites le test.`,
		graphicsFaster: (times: string) =>
			`Le processeur graphique est ${times} fois plus rapide que le processeur.`,
		graphicsMuchFaster: 'Le processeur graphique est bien plus rapide que le processeur.',
		graphicsSlower:
			'Le processeur graphique n’est pas plus rapide que le processeur ici\u00a0: Whisper fait mieux sans lui.',
		graphicsWrong:
			'Le processeur graphique écrit de mauvais mots ici\u00a0: Whisper doit s’en passer.',
		graphicsFailed: (models: string) =>
			`Avec ${models}, le processeur graphique a échoué et le processeur a pris le relais.`,
		npuFaster: (times: string) => `Le NPU est ${times} fois plus rapide que le processeur.`,
		npuMuchFaster: 'Le NPU est bien plus rapide que le processeur.',
		npuSlower:
			'Le NPU n’est pas plus rapide que le processeur ici\u00a0: Whisper fait mieux sans lui.',
		npuWrong: 'Le NPU écrit de mauvais mots ici\u00a0: Whisper doit s’en passer.',
		npuFailed: (models: string) =>
			`Avec ${models}, le NPU a échoué et le processeur a pris le relais.`,
		graphicsOff: 'Désactiver le processeur graphique',
		graphicsNone:
			'Whisper ne trouve ici aucun processeur graphique qu’il puisse utiliser\u00a0: il fonctionne sur le processeur.',
		threads: (n: number) =>
			n === 1
				? 'Le processeur est au mieux avec un seul fil d’exécution. Les sessions l’utilisent désormais.'
				: `Le processeur est au mieux avec ${n} fils d’exécution. Les sessions en utilisent autant désormais.`,
		busy: 'D’autres programmes occupaient le processeur\u00a0: les modèles peuvent être plus rapides. Fermez-les et refaites le test.',
		untested: (models: string) => `Pas encore testé\u00a0: ${models}.`
	},
	engine: {
		whisper: 'Whisper',
		'whisper-translate': 'Whisper',
		gemini: 'Gemini',
		'gemini-transcribe': 'Gemini',
		openai: 'OpenAI',
		'openai-transcribe': 'OpenAI',
		mistral: 'Voxtral',
		deepl: 'DeepL',
		qwen: 'Qwen',
		ondevice: 'Démo intégrée'
	},

	language: {
		searchHint:
			'Saisissez un nom ou un code. ↑/↓ pour parcourir ; Tab pour épingler la langue active.',
		favourites: 'Favoris',
		all: 'Toutes les langues',
		noMatches: 'Aucune langue correspondante.',
		second: 'Deuxième langue de sous-titrage',
		secondNone: 'Aucune',
		secondHint:
			'Sous-titre dans les deux langues à la fois. Chaque source ouvre une seconde session de traduction, ce qui double le coût.',
		pin: (language: string) => `Épingler ${language}`,
		unpin: (language: string) => `Désépingler ${language}`,
		unsupported: (engine: string, language: string) =>
			`${engine} ne prend pas en charge la langue ${language} — choisissez une autre langue.`,
		englishOnly: 'Whisper traduit uniquement vers l’anglais, sans deuxième langue de sous-titrage.',
		/** Target-language chip when the engine detects the spoken language itself. */
		auto: 'Auto',
		/** Target-language chip once an auto-detecting engine has reported the spoken language. */
		detected: (name: string) => `Auto · ${name}`
	},

	provider: {
		vendor: {
			whisper: 'Sur cet ordinateur',
			'whisper-translate': 'Sur cet ordinateur',
			gemini: 'Google Gemini',
			'gemini-transcribe': 'Google Gemini',
			openai: 'OpenAI',
			'openai-transcribe': 'OpenAI',
			mistral: 'Mistral Voxtral',
			deepl: 'DeepL',
			qwen: 'Qwen LiveTranslate',
			ondevice: 'Démo intégrée'
		},
		/** Shown in the mono face under the vendor. Model ids are not translated; the
		 *  demonstration has no model, so it describes itself instead. */
		model: {
			whisper: 'Whisper ou Cohere Transcribe',
			'whisper-translate': 'Whisper · vers l’anglais uniquement',
			ondevice: 'Échantillon fourni · déterministe'
		},
		/** One line under DeepL in the engine picker: why an operator might choose it. */
		deeplNote:
			'Expérimental, pas encore essayé en séance réelle. Réputé pour la qualité de ses traductions ; fournisseur établi dans l’UE. Nécessite un forfait API DeepL payant (Growth ou supérieur).',
		deeplLimit: 'Expérimental · forfait payant requis',
		/** Under the spoken-language choice, for OpenAI's subtitles. */
		openaiLanguageHint:
			'Transmise à OpenAI pour indiquer la langue parlée. Choisissez-la si vous la connaissez ; en détection automatique, OpenAI reconnaît la langue lui-même.',
		/** Under the spoken-language choice, for Mistral's subtitles. */
		mistralLanguageHint:
			'Transmise à Mistral pour indiquer la langue parlée. Choisissez-la si vous la connaissez ; en détection automatique, Voxtral reconnaît la langue lui-même.',
		costNote: {
			whisper:
				'Le son est traité sur cet ordinateur. Le son en attente est conservé dans un fichier temporaire, supprimé à la fin du traitement. Aucun frais d’API.',
			'whisper-translate':
				'Le son est traité sur cet ordinateur. Le son en attente est conservé dans un fichier temporaire, supprimé à la fin du traitement. Aucun frais d’API.',
			gemini:
				'Gemini : l’entrée est facturée au temps réel, la sortie uniquement pendant la traduction — les pauses et les changements de diapositive font baisser ce montant.',
			'gemini-transcribe':
				'Gemini : l’audio entrant est facturé au temps réel, le texte de la transcription uniquement lorsque quelqu’un parle.',
			openai:
				'OpenAI : l’audio entrant et le texte sortant sont facturés à la minute tant que le flux reste ouvert.',
			'openai-transcribe':
				'OpenAI : l’audio entrant est facturé à la minute tant que le flux reste ouvert, pauses comprises.',
			mistral: 'Voxtral : facturé à la minute d’audio transmis, tant que la session reste ouverte.',
			deepl:
				'DeepL : les heures de parole incluses dans votre forfait API payant sont utilisées d’abord ; le tarif est le prix rapporté par heure supplémentaire d’audio transmis.',
			qwen: 'Qwen : tarification Alibaba Cloud Model Studio (Singapour) par jeton d’audio entrant et de texte sortant ; la détection vocale côté serveur ignore les silences.',
			ondevice:
				'Démonstration intégrée : aucun audio en direct n’est capté, aucun service n’est contacté et rien n’est facturé.'
		}
	},

	cost: {
		/** Appended to a published rate: "$3.06" + "/hr". */
		perHour: '/h',
		free: 'Gratuit',
		twoLanguages: '×2 langues',
		estimate: 'Coût est.',
		twoSources: '×2 sources'
	},

	guard: {
		heading: 'Dépenses dans le cloud',
		idlePause: 'Mettre en pause quand rien n’a été sous-titré depuis',
		costWarning: 'Me prévenir quand le coût estimé dépasse',
		durationWarning: 'Me prévenir quand une session dure depuis',
		never: 'Jamais',
		minutes: (n: number) => `${n} minutes`,
		hours: (n: number) => (n === 1 ? '1 heure' : `${n} heures`),
		note: 'Moteurs dans le cloud uniquement : la transcription locale et la démo intégrée ne coûtent rien. La pause est la pause habituelle : la session, son chronomètre et la transcription restent tels quels. Les avertissements n’arrêtent jamais rien.',
		idlePaused: (minutes: number) =>
			`En pause : rien n’a été sous-titré depuis ${minutes} minutes. Rien n’est envoyé ni facturé avant la reprise.`,
		costPassed: (amount: string) =>
			`Le coût estimé de cette session a dépassé ${amount}. Elle continue.`,
		durationPassed: (hours: number) =>
			hours === 1
				? 'Cette session dure depuis une heure. Elle continue.'
				: `Cette session dure depuis ${hours} heures. Elle continue.`,
		resume: 'Reprendre',
		dismiss: 'Fermer',
		showNotice: (text: string) => `Afficher « ${text} » sur la surimpression`
	},

	applications: {
		recovery:
			'Sélectionnez à nouveau l’application une fois qu’elle est ouverte. Les autres sons système ne sont jamais sélectionnés automatiquement.',
		mode: 'Capture du son système',
		output: 'Tout le son de la sortie sélectionnée',
		application: 'Une application',
		choose: 'Sélectionner une application',
		unsupported:
			'La capture par application nécessite Windows build 20348 ou ultérieur. Choisissez explicitement tout le son de la sortie pour utiliser ce mode.',
		hint: 'Capture l’application sélectionnée et ses processus enfants, y compris ses notifications. Pour un navigateur, plusieurs onglets peuvent être inclus.',
		missing: 'Application indisponible — sélectionnez-la à nouveau',
		empty: 'Aucune fenêtre d’application accessible. Ouvrez l’application, puis actualisez.'
	},
	devices: {
		refresh: 'Actualiser les appareils',
		refreshing: 'Actualisation des appareils…',
		output: 'Sortie audio système',
		missing: 'Appareil sélectionné indisponible',
		lost: 'Appareil audio perdu',
		alone: {
			recovery: 'Réessayer démarre une nouvelle session. Votre transcription est conservée.',
			retry: 'Réessayer',
			fallback: 'Utiliser l’appareil par défaut',
			reselect: 'Sélectionner une application'
		},
		withOther: {
			recovery:
				'L’autre source est toujours sous-titrée : réessayer l’arrête et démarre une nouvelle session. Votre transcription est conservée.',
			retry: 'Arrêter et réessayer',
			fallback: 'Arrêter et utiliser l’appareil par défaut',
			reselect: 'Arrêter et sélectionner une application'
		},
		systemSettings: 'Ouvrir les réglages du système',
		idleFallback:
			'Un appareil audio mémorisé est indisponible. La prochaine session utilisera le choix par défaut de Windows.'
	},
	/** Le bandeau qui poursuit une source cloud avec Whisper hors ligne (#248). */
	fallback: {
		region: 'Poursuivre la session',
		ended: (source: string, engine: string) => `${source} : ${engine} a cessé de sous-titrer.`,
		reconnecting: (source: string, engine: string) =>
			`${source} : ${engine} tente de se reconnecter depuis 30 secondes. Il continue jusqu’à votre choix.`,
		whisper: (engine: string) => `Continuer avec ${engine} hors ligne`,
		spoken: 'Continuer dans la langue parlée',
		keepsEnglish: 'Whisper hors ligne continuera de traduire en anglais.',
		cannotTranslate: (engine: string, language: string) =>
			`${engine} hors ligne ne peut pas traduire en ${language} : les sous-titres continueront dans la langue parlée.`,
		modelCannotTranslate: (model: string) =>
			`${model} ne traduit pas : les sous-titres continueront dans la langue parlée.`,
		both: 'Les deux sources',
		bothSources: 'Les deux sources continuent avec lui.',
		switching: 'Changement de moteur…',
		continued: (source: string, engine: string) => `${source} : suite avec ${engine}.`,
		marker: (source: string, engine: string) => `${source} : ${engine} à partir d’ici`,
		offline: (engine: string) => `${engine} hors ligne`,
		notNow: 'Pas maintenant'
	},
	rail: {
		locked: 'Session verrouillée',
		lockedNote: 'Arrêtez la session pour modifier l’un de ces réglages.',
		demoNote:
			'Une démonstration intégrée est en cours — ni le microphone ni l’audio système ne sont captés.',
		rehearsalNote:
			'Un enregistrement d’échantillon est en cours — rien de ce qui se dit dans la salle n’est capté.',
		dictationNote:
			'Dictée rapide : capture uniquement le microphone et copie dans le presse-papiers à l’arrêt. La surimpression, le partage Zoom et la transcription ne sont pas modifiés.',
		recordingNote:
			'Le fichier est lu aussi vite que cet ordinateur peut le transcrire. Rien n’est capté dans la salle, affiché en surimpression ni envoyé à Zoom.',
		chip: {
			mode: 'Mode',
			source: 'Source',
			roomReads: 'La salle lit',
			engine: 'Moteur'
		},
		arriving: 'Audio entrant',
		stop: 'Arrêter les sous-titres',
		stopping: 'Arrêt…',
		pause: 'Pause',
		resume: 'Reprendre',
		pauseNote:
			'En pause : le moteur de sous-titrage est déconnecté et rien n’est facturé. Les vumètres continuent d’afficher la salle.',

		step: {
			whatToShow: 'Ce qu’il faut afficher',
			whereFrom: 'D’où vient l’audio',
			engine: 'Moteur',
			/** Step 04's heading, which asks a different question per mode. */
			roomReads: 'La salle lit',
			demoLanguage: 'Langue de la démo',
			spokenLanguage: 'Langue parlée'
		},

		translate: {
			title: 'Traduction en direct',
			desc: 'La parole est détectée puis traduite dans la langue que lit la salle.'
		},
		transcribe: {
			title: 'Sous-titres',
			desc: 'Transcrivez la parole localement avec Whisper ou Cohere, ou dans le cloud avec Voxtral, Gemini ou OpenAI. Export en Word, texte, Markdown, SRT ou VTT.'
		},

		sourceHint:
			'L’audio système capte les applications utilisant la sortie choisie — Zoom, Teams, un onglet de navigateur, un lecteur multimédia.',
		dropMicEcho: 'Écarter l’appel capté par le micro de la salle',
		dropMicEchoNote:
			'Pour un appel diffusé par les haut-parleurs de la salle : une ligne du micro qui répète ce que l’audio système vient de dire est écartée, pour ne pas être sous-titrée deux fois. Pendant l’appel, les lignes terminées du micro arrivent dans la transcription quelques secondes plus tard. Inutile avec un casque.',
		demoSourceHint:
			'Utilise un échantillon déterministe fourni avec l’application. Choisissez Whisper, Voxtral ou Gemini pour des sous-titres en direct du microphone ou de l’audio système.',
		micDevice: 'Périphérique microphone',
		systemDefault: 'Périphérique par défaut',
		noMicrophone: 'Aucun microphone détecté',
		/** Appended to the name of the device Windows would pick on its own. */
		isDefault: (name: string) => `${name} (par défaut)`,

		geminiLanguageHint:
			'Gemini écrit les sous-titres dans la langue parlée. Choisissez-la si vous la connaissez, pour fiabiliser les phrases courtes. La détection automatique suit un orateur qui change de langue.',
		flipHint: 'Basculer entre vos deux premiers favoris, avant de démarrer',
		demoLanguageHint:
			'Choisissez la langue de la démonstration intégrée. Ce mode illustre la surimpression et l’export ; il n’écoute pas la salle.',

		deepl: {
			heading: 'Glossaire et termes prononcés',
			glossary: 'Glossaire',
			spokenTerms: 'Termes prononcés',
			none: 'Aucun',
			refresh: 'Lire mon compte DeepL',
			asking: 'Demande à DeepL…',
			empty: 'Votre compte DeepL n’en contient pas encore.',
			gone: (name) => `« ${name} » n’est plus dans votre compte DeepL.`,
			notInto: (name, languages) =>
				`« ${name} » n’a pas d’entrées pour : ${languages}. Il n’y est pas utilisé.`,
			hint: 'À créer sur le site de DeepL, dans votre compte. Un glossaire fixe la traduction d’un terme, les termes prononcés la façon dont un nom est entendu. S’applique au prochain démarrage.'
		},

		/** Step 04: the names and terms the engine is asked to favour for the session. */
		glossary: {
			heading: 'Noms et termes',
			summary: (n: number) => (n === 0 ? 'Aucun' : n === 1 ? '1 entrée' : `${n} entrées`),
			hint: (engine: string) =>
				`${engine} privilégie ces graphies : noms des intervenants, institutions, sigles, jargon. Un nom ou un terme par entrée. S’applique au prochain démarrage.`,
			whisperLimit:
				'Whisper lit la liste comme une courte amorce : au-delà de quelques dizaines d’entrées, seules les premières comptent. Placez les plus importantes en tête.',
			engineLimit: (engine: string, limit: number) =>
				`${engine} reçoit les ${limit} premières entrées : placez les plus importantes en tête.`,
			importHint:
				'Pour en ajouter beaucoup d’un coup, collez plusieurs lignes dans le champ ou importez un fichier .txt ou .csv : un nom ou un terme par ligne, la première colonne d’un tableur.',
			cohereIgnores:
				'Cohere ne lit pas les noms et termes : la liste reste enregistrée pour les autres moteurs et les modèles Whisper.',
			count: (n: number, max: number) => `${n} entrée${n > 1 ? 's' : ''} sur ${max}.`,
			empty: 'Aucun nom ni terme pour l’instant.',
			add: 'Ajouter un nom ou un terme',
			addButton: 'Ajouter',
			remove: (term: string) => `Retirer « ${term} »`,
			added: (term: string) => `« ${term} » ajouté.`,
			removed: (term: string) => `« ${term} » retiré.`,
			search: 'Chercher dans la liste',
			noMatch: 'Aucune entrée ne correspond.',
			importFile: 'Importer un fichier…',
			exportFile: 'Exporter…',
			exportName: 'noms-et-termes.txt',
			clear: 'Tout effacer',
			clearConfirm: (n: number) => (n === 1 ? 'Retirer l’entrée' : `Retirer les ${n} entrées`),
			cancel: 'Annuler',
			cleared: 'La liste est vide.',
			imported: (added: number, duplicate: number, length: number, full: number) =>
				[
					added > 1 ? `${added} entrées ajoutées.` : `${added} entrée ajoutée.`,
					duplicate
						? `${duplicate} ${duplicate > 1 ? 'figuraient' : 'figurait'} déjà dans la liste.`
						: '',
					length
						? `${length} trop longue${length > 1 ? 's' : ''}, laissée${length > 1 ? 's' : ''} de côté.`
						: '',
					full ? `${full} n’${full > 1 ? 'ont' : 'a'} pas trouvé place : la liste est pleine.` : ''
				]
					.filter(Boolean)
					.join(' '),
			importFailed: 'Le fichier n’a pas pu être lu. Choisissez un fichier texte ou CSV.',
			exported: (path: string) => `Liste enregistrée dans ${path}.`,
			exportFailed: 'La liste n’a pas pu être enregistrée.',
			problem: {
				length: (max: number) => `Une entrée peut compter au plus ${max} caractères.`,
				duplicate: (term: string) => `« ${term} » figure déjà dans la liste.`,
				full: (max: number) =>
					`La liste contient au plus ${max} noms et termes. Retirez-en un d’abord.`
			}
		}
	},

	settings: {
		heading: 'Paramètres',
		openLabel: 'Ouvrir les paramètres',
		closeLabel: 'Fermer les paramètres',
		appearance: 'Apparence des sous-titres',
		/** Says where to look while choosing. The stand-in caption the overlay shows in
		 *  placement mode is set in whatever is chosen here, so placement is the preview. */
		appearanceNote:
			'Placez la surimpression pour juger ces réglages sur le projecteur — le sous-titre témoin adopte ce qui est choisi ici.'
	},

	history: {
		stored: 'L’historique des transcriptions reste enregistré localement jusqu’à sa suppression.',
		heading: 'Historique des transcriptions',
		enable: 'Enregistrer automatiquement les sessions en local',
		privacy:
			'Désactivé par défaut. Enregistre les lignes finalisées à partir de maintenant. La désactivation conserve les sessions existantes ; supprimez-les ici. Aucun audio n’est enregistré.',
		retry: 'Réessayer l’enregistrement',
		refresh: 'Actualiser',
		empty: 'Aucune session enregistrée.',
		failed: 'Impossible de mettre à jour l’historique.',
		actionFailed: 'La dernière action sur cette session n’a pas abouti.',
		auto: 'Langue détectée automatiquement',
		sameLanguage: 'Sous-titres dans la même langue',
		unfinished: 'En cours ou interrompue · durée au dernier enregistrement',
		unreadable: 'Session illisible',
		delete: 'Supprimer',
		confirmDelete: 'Supprimer définitivement',
		cancel: 'Annuler',
		copy: 'Copier la transcription',
		copied: 'Transcription copiée.',
		fullTranscript: 'Transcription enregistrée',
		selectAll: 'Sélectionner toutes les sessions affichées',
		select: (name: string) => `Sélectionner ${name}`,
		selected: (n: number) =>
			n === 0
				? 'Aucune session sélectionnée'
				: n === 1
					? '1 session sélectionnée'
					: `${n} sessions sélectionnées`,
		clearSelection: 'Tout désélectionner',
		deleteSelected: 'Supprimer la sélection',
		confirmDeleteSelected: (n: number) =>
			n === 1 ? 'Supprimer définitivement 1 session' : `Supprimer définitivement ${n} sessions`,
		selectionFormat: 'Format d’export de la sélection',
		saveSelected: 'Enregistrer la sélection dans un dossier…',
		deletedMany: (n: number) => (n === 1 ? '1 session supprimée.' : `${n} sessions supprimées.`),
		savedMany: (n: number, folder: string) =>
			n === 1
				? `1 transcription enregistrée dans ${folder}`
				: `${n} transcriptions enregistrées dans ${folder}`,
		skipped: (n: number) =>
			n === 1
				? '1 session ignorée : illisible, ou sans le minutage qu’exigent les sous-titres.'
				: `${n} sessions ignorées : illisibles, ou sans le minutage qu’exigent les sous-titres.`,
		/** In front of the first failure of a batch, in place of `actionFailed`. */
		batchFailed: (failed: number, total: number) =>
			failed === 1
				? `1 des ${total} sessions sélectionnées n’a pas abouti.`
				: `${failed} des ${total} sessions sélectionnées n’ont pas abouti.`
	},
	overlayControls: {
		cleanSpeech: 'Masquer les hésitations',
		cleanSpeechHint:
			'Uniquement dans la surimpression. La transcription conserve le texte original.',
		showOriginal: 'Afficher la parole originale sous la traduction',
		showOriginalHint:
			'Une ligne plus petite sous chaque sous-titre traduit, pour qui suit la langue de l’orateur. Traduction uniquement ; pas en lecture stable.',
		fillerWords: {
			heading: 'Mots à masquer',
			hint: 'Un mot de la liste est masqué partout où il apparaît seul, quel que soit son sens. Des mots comme « alors », « bon » ou « genre » portent souvent du sens : les ajouter peut supprimer du contenu réel.',
			empty: 'La liste est vide : rien n’est masqué.',
			add: 'Ajouter un mot',
			addButton: 'Ajouter',
			remove: (word: string) => `Retirer « ${word} »`,
			reset: 'Rétablir les mots par défaut',
			added: (word: string) => `« ${word} » ajouté.`,
			removed: (word: string) => `« ${word} » retiré.`,
			restored: 'Mots par défaut rétablis.',
			problem: {
				phrase: 'Ajoutez un mot à la fois. Les expressions ne sont pas prises en charge.',
				characters:
					'Utilisez des lettres et des chiffres. Un trait d’union ou une apostrophe ne peut que relier les parties d’un mot.',
				length: (max: number) => `Un mot peut compter au plus ${max} caractères.`,
				duplicate: (word: string) => `« ${word} » figure déjà dans la liste.`,
				full: (max: number) => `La liste contient au plus ${max} mots. Retirez-en un d’abord.`
			}
		},

		heading: 'Surimpression',
		captionStyle: 'Style des sous-titres',
		captionSize: 'Taille des sous-titres',
		smaller: 'Réduire les sous-titres',
		larger: 'Agrandir les sous-titres',
		captionLayout: 'Disposition des sous-titres',
		layouts: {
			fit: {
				name: 'Adapter à la fenêtre',
				note: 'Remplit la surimpression d’autant de lignes que possible. Les derniers mots restent en bas.'
			},
			stable: {
				name: 'Lecture stable',
				note: 'Les lignes partent de la gauche et ne bougent pas, pour suivre en lisant. Les plus anciennes défilent.'
			},
			compact: {
				name: 'Compact',
				note: 'Des lignes courtes et centrées, de la largeur que vous réglez.'
			}
		},
		captionWidth: 'Largeur des lignes',
		narrower: 'Raccourcir les lignes de sous-titres',
		wider: 'Allonger les lignes de sous-titres',
		captionFace: 'Police des sous-titres',
		faceDefault: (label: string) => `${label} (par défaut)`,
		captionColour: 'Couleur des sous-titres',
		scrimColour: 'Couleur du fond',
		swatch: {
			white: 'Blanc',
			paleYellow: 'Jaune pâle',
			mint: 'Menthe',
			paleBlue: 'Bleu pâle',
			charcoal: 'Anthracite',
			black: 'Noir',
			green: 'Vert foncé',
			navy: 'Bleu marine'
		},
		scrimOpacity: 'Intensité du fond',
		weakerScrim: 'Fond plus discret derrière les sous-titres',
		strongerScrim: 'Fond plus marqué derrière les sous-titres',
		contrast: (ratio: string) => `Contraste ${ratio}:1`,
		contrastOk: 'Lisible sur une diapositive claire comme sur une sombre.',
		contrastLow: (step: string, target: string) =>
			`${step} descend sous ${target}:1 sur une diapositive claire ou sombre.`,
		contrastStep: {
			live: 'Le sous-titre en cours',
			final: 'Une ligne terminée',
			label: 'L’étiquette du locuteur',
			lead: 'La ligne précédente en rappel'
		},
		reset: 'Rétablir',
		resetLabel: 'Rétablir l’apparence par défaut de la surimpression',
		move: 'Déplacer les sous-titres',
		done: 'Terminé',
		doneLabel: 'Terminé : fin du déplacement des sous-titres',
		show: 'Afficher les sous-titres',
		hide: 'Masquer les sous-titres',
		fit: {
			smaller: (size: number, rows: number) =>
				rows === 1
					? `Affichés à ${size} px : la surimpression est trop basse pour cette taille.`
					: `Affichés à ${size} px : la surimpression est trop basse pour ${rows} lignes à cette taille.`,
			smallerAnnounce: (rows: number) =>
				rows === 1
					? 'Les sous-titres sont affichés plus petits que choisi : la surimpression est trop basse.'
					: `Les sous-titres sont affichés plus petits que choisi : la surimpression est trop basse pour ${rows} lignes.`,
			noRoom: (rows: number) =>
				rows === 1
					? 'Pas de place pour les sous-titres : la surimpression est trop basse.'
					: `Pas de place pour les sous-titres : la surimpression est trop basse pour ${rows} lignes.`,
			originalHidden: 'Le discours original est masqué pour laisser la place aux traductions.',
			action: (move: string, snap: string) => `« ${move} », puis « ${snap} », leur rend la place.`
		}
	},

	secondOverlay: {
		label: 'Sous-titres sur un deuxième écran',
		note: 'Une deuxième surimpression, de même aspect, sur un autre écran que la première. L’affichage, le masquage et les annonces valent pour les deux.',
		waiting:
			'La deuxième surimpression est masquée : aucun autre écran n’est libre. Elle apparaîtra dès que vous en brancherez un.',
		name: 'Deuxième surimpression.',
		move: 'Déplacer la deuxième surimpression',
		doneLabel: 'Terminé : fin du déplacement de la deuxième surimpression',
		languages: 'Langue des sous-titres sur chaque écran',
		both: 'Les deux langues sur les deux',
		each: (first: string, second: string) =>
			`Première surimpression : ${first}. Deuxième : ${second}`
	},

	overlayNotice: {
		openLabel: 'Afficher une annonce sur la surimpression…',
		heading: 'Annonce sur la surimpression',
		field: 'Texte de l’annonce',
		suggestions: 'Suggestions',
		presets: {
			paused: 'Sous-titres en pause',
			backSoon: 'Reprise dans un instant',
			shortBreak: 'Courte pause'
		},
		show: 'Afficher l’annonce',
		clear: 'Retirer l’annonce',
		untilCaptions: 'La retirer quand les sous-titres reprennent après une pause',
		hint: 'Remplace les sous-titres de la surimpression par cette seule ligne. Elle n’est ni écrite dans la transcription ni envoyée à Zoom, et disparaît à l’arrêt de la session.',
		showing: (text: string) => `La surimpression affiche « ${text} » au lieu des sous-titres.`,
		cleared: 'La surimpression affiche de nouveau les sous-titres.'
	},

	overlayPresets: {
		heading: 'Positions enregistrées',
		saveCurrent: 'Enregistrer la position…',
		nameLabel: 'Nom de la position',
		namePlaceholder: 'ex. Projecteur bas',
		save: 'Enregistrer',
		cancel: 'Annuler',
		remove: (name: string) => `Retirer « ${name} »`,
		applied: (name: string) => `Surimpression déplacée vers « ${name} ».`,
		saved: (name: string) => `Position « ${name} » enregistrée.`,
		removed: (name: string) => `Position « ${name} » supprimée.`,
		limit: (max: number) => `Jusqu’à ${max} positions enregistrées. Retirez-en une d’abord.`
	},

	window: {
		heading: 'Fenêtre',
		minimizeToTray: 'Réduire dans la zone de notification',
		keepRunning:
			'Garder l’application active dans la zone de notification quand je ferme cette fenêtre',
		keepRunningNote:
			'Désactivé par défaut : le bouton de fermeture quitte l’application comme d’habitude. Activé, fermer la fenêtre laisse la session sous-titrer, et l’icône de la zone de notification est le moyen d’y revenir.',
		needsDesktop:
			'Nécessite l’application de bureau — un aperçu dans un navigateur n’a pas de zone de notification.',
		reloaded:
			'Cette fenêtre a été rechargée pendant que l’application continuait son travail. Du texte antérieur peut manquer ici.'
	},

	support: {
		heading: 'Soutenir le développement',
		note: 'Si cette application vous est utile, vous pouvez contribuer à financer son développement. Le soutien est entièrement facultatif et ne débloque aucune fonctionnalité supplémentaire.',
		link: 'Offrez-moi un café',
		opensInBrowser: ' (s’ouvre dans votre navigateur)',
		madeBy: (name: string) => `Conçu par ${name}`
	},

	tips: {
		creditAction: 'Laisser un pourboire…',
		billingNote:
			'Géré par l’App Store\u00a0; l’application ne reçoit aucune donnée de paiement et les frais des fournisseurs cloud restent distincts.',
		tier: {
			small: 'Petit pourboire',
			medium: 'Pourboire moyen',
			large: 'Gros pourboire'
		},
		opening: 'Ouverture de l’App Store…',
		thanks: 'Merci de soutenir Live Translation & Subtitles.',
		pending: 'En attente d’approbation — votre pourboire sera finalisé une fois approuvé.'
	},

	updates: {
		heading: 'Mises à jour',
		available: (version: string) => `La version ${version} est disponible`,
		releaseNotes: 'Notes de version',
		notNow: 'Pas maintenant',
		ask: 'Rechercher les nouvelles versions ? L’application interroge GitHub une fois par jour.',
		turnOn: 'Activer',
		noThanks: 'Non merci',
		toggle: 'Rechercher les nouvelles versions',
		toggleNote:
			'Demande à GitHub une fois par jour s’il existe une version plus récente, et l’indique ici et sur l’écran de démarrage. Rien n’est téléchargé ni installé, et la requête ne porte que le nom et la version de l’application.',
		lastChecked: (when: string) => `Dernière vérification : ${when}`,
		notChecked: 'Pas encore vérifié'
	},

	zoom: {
		button: 'Sous-titres Zoom',
		title: 'Sous-titres dans Zoom',
		buttonLabel: (state: string) => `Sous-titres Zoom : ${state}`,
		state: {
			sharing: 'actif',
			waiting: 'en attente',
			refused: 'refusé',
			unreachable: 'injoignable'
		},
		close: 'Fermer',
		intro:
			'Affiche ces sous-titres dans la barre de sous-titres de Zoom ; les participants les activent dans Zoom. Seul le texte des sous-titres est envoyé — la capture audio ne change pas.',
		steps: {
			settings:
				'Dans les paramètres web de Zoom, activez le sous-titrage manuel et autorisez le jeton d’API de sous-titrage pour les services tiers.',
			meeting:
				'Pendant la réunion, l’hôte ou un co-hôte choisit Afficher les sous-titres › Configurer le sous-titreur manuel › Copier le jeton d’API.',
			paste: 'Collez-le ici et lancez le partage.'
		},
		/** Opens the setup guide, which is in English, in the browser. */
		guide: 'Guide de configuration pas à pas (en anglais)',
		link: 'Lien de sous-titrage (jeton d’API)',
		showLink: 'Afficher le lien',
		hideLink: 'Masquer le lien',
		linkHint:
			'Traité comme un mot de passe : conservé seulement jusqu’à la fermeture de l’application, jamais enregistré dans les configurations ni dans les profils.',
		language: 'Langue des sous-titres',
		sources: 'Partager les sous-titres de',
		origin: {
			microphone: 'Salle (microphone)',
			system: 'Distant (audio système)'
		},
		privacy:
			'Le partage envoie le texte des sous-titres à Zoom, même quand ils sont produits sur ce PC.',
		status: {
			off: 'Aucun partage en cours.',
			sharing: 'Partage avec Zoom en cours.',
			waiting:
				'Zoom indique que la réunion n’a pas encore commencé. Les sous-titres apparaîtront dès qu’elle aura débuté.',
			refused: 'Zoom a refusé ce lien. Il a peut-être expiré : copiez un nouveau jeton d’API.',
			unreachable: 'Impossible de joindre Zoom. Nouvel essai à chaque nouveau sous-titre.'
		},
		// French puts zero in the singular.
		sent: (n: number) => (n < 2 ? `${n} sous-titre envoyé.` : `${n} sous-titres envoyés.`),
		dropped: (n: number) =>
			n < 2
				? `${n} sous-titre a été abandonné, faute d’avoir pu être transmis à temps.`
				: `${n} sous-titres ont été abandonnés, faute d’avoir pu être transmis à temps.`,
		start: 'Lancer le partage',
		stop: 'Arrêter le partage',
		test: 'Envoyer un sous-titre de test',
		testCaption: 'Sous-titre de test envoyé par Live Translation.',
		showOnScreen: 'Afficher aussi les sous-titres sur cet écran',
		showOnScreenNote:
			'Désactivez pour sous-titrer Zoom seulement : la surimpression reste masquée jusqu’à ce que vous la réaffichiez.'
	},

	stage: {
		browserBanner: {
			before:
				'Exécution dans un navigateur sans le runtime Tauri — les commandes sont désactivées. Lancez',
			command: 'npm run tauri dev',
			after: 'pour la capture audio, la traduction et les sous-titres.'
		},
		view: {
			label: 'Affichage',
			live: 'En direct',
			transcript: 'Transcription'
		},
		onScreen: 'À l’écran maintenant',
		newestLast: 'Le plus récent en bas',
		twoSpeakers: 'Deux intervenants · le plus récent en bas',
		origin: {
			microphone: 'Salle',
			system: 'Distant',
			demo: 'Démo'
		},
		originSub: {
			microphone: 'micro',
			system: 'système',
			demo: 'échantillon'
		},
		waitingTranslation: 'Les sous-titres traduits apparaîtront ici et dans la surimpression.',
		waitingSubtitles: 'Les sous-titres en direct apparaîtront ici et dans la surimpression.',
		waitingDemo: 'Les sous-titres de démonstration apparaîtront ici et dans la surimpression.'
	},

	preflight: {
		kicker: 'Avant de démarrer',
		heading: 'Prêt quand vous l’êtes',
		headingBlocked: 'Quelques points à vérifier',
		intro:
			'Seules les vérifications marquées « Requis » bloquent le démarrage ; les autres sont facultatives. Tout ce qui se trouve à gauche se verrouille pendant le sous-titrage : rien ne peut être modifié par accident en pleine session.',
		required: 'Requis',
		blocked: {
			key: 'Ajoutez une clé API pour démarrer',
			keyUnreadable: 'La clé enregistrée n’a pas pu être lue',
			processor: 'Choisissez un autre moteur pour démarrer',
			model: 'Téléchargez un modèle pour démarrer',
			downloading: 'Téléchargement du modèle…',
			translatingModel: 'Choisissez un modèle qui traduit',
			demo: 'La démo n’est pas prête',
			language: 'Choisissez une autre langue de sous-titres',
			application: 'Choisissez une application pour démarrer'
		},

		demoRow: {
			title: 'Démo intégrée · aucune clé nécessaire',
			checking: 'Vérification de la démonstration intégrée…',
			ready:
				'Prête — les sous-titres de l’échantillon fourni illustrent la surimpression sans microphone, sans compte, sans clé, sans pack de langue et sans réseau.',
			checkFailed: 'La démonstration intégrée n’a pas pu être vérifiée.'
		},

		audio: {
			/** Row title: names whatever is being checked. */
			title: {
				microphone: 'Micro de la salle',
				system: 'Audio système',
				both: 'Audio',
				demo: 'Audio de démo'
			},
			/** What was heard, in the past tense, once a test has confirmed it. */
			heard: {
				microphone: 'Le micro de la salle captait du son',
				system: 'L’audio système recevait du son',
				both: 'Le micro de la salle et l’audio système recevaient tous les deux du son',
				demo: 'L’échantillon fourni est prêt — aucun microphone n’est ouvert'
			},
			/** The same fact in the present tense, while the test is still running. English
			 *  used to reach this by replacing "was" with "is"; that does not survive
			 *  translation, so both tenses are written out. */
			hearing: {
				microphone: 'Le micro de la salle capte du son — arrêtez le test quand vous êtes satisfait',
				system: 'L’audio système reçoit du son — arrêtez le test quand vous êtes satisfait',
				both: 'Le micro de la salle et l’audio système reçoivent tous les deux du son — arrêtez le test quand vous êtes satisfait',
				demo: 'L’échantillon fourni est prêt — aucun microphone n’est ouvert'
			},
			listening: 'Écoute en cours — parlez dans le micro ou lancez un son',
			silenced:
				'Du son est diffusé, mais seul du silence arrive — le système empêche peut-être cette application de l’enregistrer',
			unchecked:
				'Pas encore vérifié — l’audio n’est surveillé que pendant un test ou une session en cours',
			chooseApplication:
				'Choisissez une application dans D’où vient l’audio — impossible de démarrer sans elle',
			test: 'Tester l’audio',
			retest: 'Retester',
			stopTest: 'Arrêter le test'
		},

		echo: {
			title: 'Haut-parleurs ?',
			off: 'Si l’appel sort des haut-parleurs, le micro de la salle le capte aussi et chaque ligne est sous-titrée deux fois. Écartez l’appel capté par le micro de la salle — inutile avec un casque.',
			on: 'L’appel capté par le micro de la salle sera écarté. Pendant l’appel, les lignes terminées du micro arrivent dans la transcription quelques secondes plus tard.',
			action: 'Écarter l’appel'
		},

		overlay: {
			title: 'Placement de la surimpression',
			placed: 'Placée — les sous-titres apparaîtront là où vous les avez verrouillés',
			unplaced: 'Pas encore placée — les sous-titres se placeront en bas au centre de cet écran'
		},

		cost: {
			title: 'Coût en cours',
			billed: 'Facturé à la minute d’audio transmis, tant que la session reste ouverte',
			free: 'Intégré à l’application — rien n’est facturé',
			checked: (date) => `Tarif vérifié le ${date}.`,
			prices: 'Voir les prix actuels',
			unpublished: (date) =>
				`DeepL ne publie pas ce tarif. Le chiffre est celui que d’autres ont rapporté, vérifié le ${date}.`
		},

		start: {
			translate: 'Démarrer la traduction',
			subtitles: 'Démarrer les sous-titres',
			demo: 'Démarrer la démo',
			starting: 'Démarrage…'
		},
		rehearse: {
			action: 'Répéter',
			hint: 'Fait passer un enregistrement fourni dans la chaîne en direct — aucun microphone nécessaire.',
			demoHint: 'Démarrer la démo lance déjà la démonstration intégrée.'
		},
		privacy: {
			memoryOnly: 'La transcription reste en mémoire jusqu’à ce que vous l’enregistriez.',
			spoolFailing:
				'La transcription reste en mémoire jusqu’à ce que vous l’enregistriez. Sa copie de récupération locale échoue.',
			spooled:
				'La transcription reste en mémoire et est copiée localement jusqu’à ce que vous l’enregistriez.',
			demo: 'La démo intégrée reste entièrement à l’intérieur de l’application.',
			cloud: (vendor: string) => `Rien ne quitte la machine, hormis l’audio envoyé à ${vendor}.`
		}
	},

	key: {
		title: (name: string) => `Clé ${name}`,
		saved:
			'Enregistrée dans le Gestionnaire d’informations d’identification Windows · transmise uniquement au fournisseur',
		desc: {
			before:
				'Enregistrée dans le Gestionnaire d’informations d’identification Windows et transmise uniquement au fournisseur. Nécessite l’accès à',
			after: '.'
		},
		/** Under the DeepL key field: Voice is not on DeepL's free API. */
		deeplPlan:
			'DeepL Voice nécessite un forfait API DeepL payant (Growth ou supérieur) : les clés API gratuites, qui se terminent par :fx, sont refusées.',
		getKey: 'Obtenir une clé',
		placeholder: (name: string) => `Collez votre clé API ${name}`,
		save: 'Enregistrer',
		saving: 'Enregistrement…',
		replace: 'Remplacer',
		tryAgain: 'Réessayer',
		remove: 'Supprimer',
		cancel: 'Annuler',
		/** Asked before Remove deletes a stored key. */
		removePrompt: {
			title: (name: string) => `Supprimer la clé ${name} ?`,
			body: (name: string) =>
				`La clé ${name} sera supprimée du Gestionnaire d’informations d’identification Windows. Pour utiliser de nouveau ce moteur, il faudra la coller à nouveau.`,
			confirm: 'Supprimer la clé',
			cancel: 'Garder la clé'
		}
	},

	transcript: {
		heading: 'Transcription',
		jumpToLatest: 'Aller aux derniers sous-titres',
		copy: 'Copier',
		copyRange: 'Partie à copier',
		copyWindow: (minutes: number) =>
			minutes ? `${minutes} dernières minutes` : 'Toute la transcription',
		copied: (minutes: number) =>
			minutes ? `${minutes} dernières minutes copiées.` : 'Transcription entière copiée.',
		inProgress: 'En cours de parole',
		// French puts zero in the singular as well: 0 ligne, not 0 lignes.
		lines: (n: number) => (n < 2 ? `${n} ligne` : `${n} lignes`),
		unsaved: 'Non enregistrée',
		saved: 'Enregistrée',
		recoveryFailing: 'Copie de récupération en échec',
		historyFailing: 'Historique non enregistré',
		saveAs: 'Enregistrer sous…',
		exportMenu: 'Exporter',
		format: 'Format d’export',
		plainText: 'Texte brut',
		includeOriginal: 'Inclure la parole originale',
		includeTimes: 'Inclure le minutage',
		markersNeedFormat:
			'Choisissez le texte, Markdown, Word ou WebVTT pour enregistrer les repères.',
		markersLeftOut:
			'Le format SRT laisse vos repères de côté. Choisissez le texte, Markdown, Word ou WebVTT pour les enregistrer aussi.',
		noTiming:
			'Cette transcription récupérée ne contient pas d’horodatage. Enregistrez-la en texte, en Markdown ou en Word.',
		clear: 'Effacer',
		confirmClear: 'Supprimer les lignes non enregistrées ?',
		savedTo: 'Enregistrée dans',
		savedAnnouncement: (path: string) => `Transcription enregistrée dans ${path}`,
		staleBefore: 'Les lignes ajoutées depuis l’enregistrement dans',
		staleAfter: 'ne sont pas encore sur le disque.',
		longSession: (threshold: number) =>
			`Cette session est longue et rien n’en a été enregistré depuis qu’elle a dépassé ${threshold} lignes. Rien n’est supprimé, mais enregistrez-la maintenant pour qu’un plantage ne l’emporte pas.`,
		find: {
			open: 'Rechercher',
			field: 'Rechercher dans la transcription',
			count: (current: number, total: number) =>
				total === 0 ? 'Aucun résultat' : `${current} sur ${total}`,
			previous: 'Résultat précédent',
			next: 'Résultat suivant',
			close: 'Fermer la recherche'
		},
		emptyTranslate:
			'Les traductions finalisées s’accumulent ici, prêtes à être exportées dans le format de votre choix.',
		emptySubtitles:
			'Les sous-titres finalisés s’accumulent ici, prêts à être exportés dans le format de votre choix.',
		side: {
			microphone: 'Salle',
			system: 'Distant',
			demo: 'Démo'
		},
		recovery: {
			title: 'Conserver une copie de récupération locale pendant le sous-titrage',
			note: 'Écrit les lignes finalisées sur ce PC toutes les quelques secondes, afin qu’un plantage ou une coupure de courant n’emporte pas la session. Ne quitte jamais la machine, ne contient ni audio ni clé API, et est supprimée dès que vous enregistrez, effacez ou désactivez cette option.',
			needsDesktop:
				'Nécessite l’application de bureau — un aperçu dans un navigateur n’a nulle part où l’écrire.'
		}
	},

	marker: {
		add: 'Ajouter un repère',
		addLabel: 'Ajouter un repère à la transcription',
		field: 'Texte du repère (facultatif)',
		placeholder: 'Début de la 2e intervention',
		hint: 'Laissez vide pour une section numérotée. Les repères sont enregistrés avec la transcription dans tous les formats sauf SRT, mais jamais affichés sur la surimpression.',
		confirm: 'Ajouter',
		cancel: 'Annuler',
		section: (n: number) => `Section ${n}`,
		added: (title: string, time: string) => `Repère ajouté à ${time} : ${title}`
	},

	// What the saved file says. Issue #23 puts the transcript's headings in the interface
	// language: an operator working in French is writing a French document, and the file is
	// the part of this app that leaves the machine.
	export: {
		title: 'Transcription des sous-titres en direct',
		recording: (name: string) =>
			name ? `Transcription de ${name}` : 'Transcription d’un enregistrement',
		original: 'Original',
		translation: 'Traduction',
		origin: {
			microphone: 'Salle',
			system: 'Distant',
			demo: 'Démo'
		}
	},

	prompt: {
		signOut:
			'Des sous-titres ou un texte dicté seraient perdus. Annulez pour revenir à l’application et choisir ce qu’il faut garder.',
		markersLeftOut:
			'La transcription serait enregistrée en SRT, sans vos repères. Pour les garder, annulez et choisissez un autre format au-dessus de la transcription.',
		unsaved: {
			title: 'Enregistrer cette transcription avant de fermer ?',
			sessionEnded: 'La session a été arrêtée et les derniers sous-titres ont été récupérés.',
			markersOnly: 'Fermer sans enregistrer supprimera les repères de la transcription.',
			body: (lines: number) =>
				lines < 2
					? `${lines} ligne n’a pas été enregistrée. Fermer sans enregistrer la supprime.`
					: `${lines} lignes n’ont pas été enregistrées. Fermer sans enregistrer les supprime.`,
			whisperPending: (seconds: number) =>
				`La transcription locale doit encore traiter ${seconds} s de son. Si vous fermez maintenant, ce son manquera à la transcription. Pour l’attendre, choisissez Annuler.`,
			failed: (error: string) => `Enregistrement impossible : ${error}`,
			save: 'Enregistrer et fermer',
			saving: 'Enregistrement…',
			discard: 'Supprimer et fermer',
			cancel: 'Annuler',
			note: 'Choisissez où enregistrer la transcription. Annuler laisse l’application ouverte.'
		},
		recovery: {
			title: 'Récupérer la transcription de votre dernière session ?',
			markersOnly: (savedAt: string) =>
				`Les repères de votre transcription ont été enregistrés localement à ${savedAt}.`,
			body: (lines: number, savedAt: string) =>
				lines < 2
					? `L’application s’est fermée alors que ${lines} ligne non enregistrée était encore dans le journal. Elle a été copiée localement à ${savedAt} et n’a pas quitté ce PC.`
					: `L’application s’est fermée alors que ${lines} lignes non enregistrées étaient encore dans le journal. Elles ont été copiées localement à ${savedAt} et n’ont pas quitté ce PC.`,
			restore: 'Restaurer la transcription',
			delete: 'La supprimer',
			noteBefore: 'Les deux réponses suppriment le fichier de récupération situé à',
			noteAfter:
				'. Restaurer recharge les lignes dans le journal, toujours non enregistrées, pour que vous puissiez les enregistrer où vous le souhaitez.'
		},
		activeSession: {
			title: 'Une session de sous-titrage est en cours',
			body: (elapsed: string) =>
				`Les sous-titres sont en direct depuis ${elapsed}. Fermer arrête la session, attend les derniers sous-titres, puis quitte l’application.`,
			noteBefore:
				'Pour ranger la fenêtre sans rien arrêter, utilisez Réduire dans la zone de notification — ou activez',
			noteEmphasis:
				'Garder l’application active dans la zone de notification quand je ferme cette fenêtre',
			noteAfter: '.',
			keep: 'Continuer le sous-titrage',
			stop: 'Arrêter et fermer',
			whisperPending: (seconds: number) =>
				`La transcription locale doit encore traiter ${seconds} s de son. La fermeture lui laisse quelques secondes, puis abandonne le reste ; la transcription sera donc incomplète.`
		},
		trayHide: {
			title: 'Live Translation va rester actif',
			bodyBefore:
				'Vous avez demandé que la fermeture de cette fenêtre laisse l’application active dans la zone de notification : elle va donc disparaître de la barre des tâches',
			bodyRunning: 'et continuer à sous-titrer.',
			bodyIdle: 'mais rester prête.',
			bodyAfter:
				'Son icône reste dans la zone de notification, à côté de l’horloge — vous pouvez y ouvrir l’application, afficher ou masquer la surimpression, arrêter la session ou quitter.',
			noteBefore: 'Dit une seule fois. Désactivez-le de nouveau avec',
			noteEmphasis:
				'Garder l’application active dans la zone de notification quand je ferme cette fenêtre',
			noteAfter: '.',
			hide: 'Compris — réduire dans la zone de notification',
			quit: 'Quitter plutôt'
		},
		aiConsent: {
			title: (vendor: string) => `Envoyer l’audio à ${vendor} ?`,
			body: (vendor: string) =>
				`Avec ce moteur, l’audio capté part de cet ordinateur vers ${vendor} pour être sous-titré, avec tout ce qui y est dit, y compris des noms et d’autres informations personnelles. Il est envoyé avec votre propre compte et votre clé d’API, selon les conditions de ${vendor}, qui peut vous le facturer. Le développeur de cette application ne reçoit rien.`,
			dataUse: {
				Gemini:
					'Avec une clé Gemini gratuite, Google utilise cet audio pour améliorer ses produits et des personnes peuvent l’examiner, sauf dans l’EEE, en Suisse et au Royaume-Uni. Pour tout ce qui est confidentiel, utilisez la clé d’un projet avec facturation.',
				Mistral:
					'Mistral peut utiliser cet audio pour améliorer ses services, sauf si vous désactivez « Anonymous improvement data » dans son panneau d’administration, menu Privacy.'
			},
			note: 'Demandé une seule fois par fournisseur. La transcription locale et la démo intégrée n’envoient rien. La politique de confidentialité :',
			send: (vendor: string) => `Envoyer à ${vendor}`,
			cancel: 'Annuler'
		}
	},

	overlay: {
		placeholder: (size: number) =>
			`Les sous-titres se placeront ici, sur deux lignes en ${size} px.`,
		dragToPlace: 'Glisser pour placer',
		moveMode: 'Mode déplacement',
		paused: 'Les sous-titres sont en pause sur la surimpression',
		keysLocks: 'verrouille',
		keysCancels: 'annule',
		keysNudge: 'déplacent',
		keyEnter: 'Entrée',
		keyEscape: 'Échap',
		keyArrows: 'Flèches',
		size: 'Taille',
		smaller: 'Réduire les sous-titres',
		larger: 'Agrandir les sous-titres',
		snapToBottom: 'Aligner en bas',
		lock: 'Verrouiller en place',
		origin: {
			microphone: 'Salle',
			system: 'Distant'
		}
	},

	dictation: {
		action: 'Dicter',
		stopAndCopy: 'Arrêter et copier',
		cancel: 'Annuler',
		hint: 'Parlez dans votre microphone et copiez le texte dans le presse-papiers à l’arrêt — jamais affiché en surimpression ni ajouté à la transcription.',
		demoHint:
			'Choisissez un moteur local ou cloud pour dicter — la démonstration intégrée n’utilise pas de microphone.',
		kicker: 'Dictée',
		listening: 'À l’écoute — parlez dans votre microphone, puis choisissez Arrêter et copier.',
		paused: 'En pause — choisissez Reprendre pour continuer la dictée, ou Arrêter et copier.',
		copied: 'Copié dans le presse-papiers — collez avec Ctrl+V',
		nothingHeard: 'Aucune parole détectée — rien n’a été copié dans le presse-papiers.',
		copyFailed:
			'Impossible de copier dans le presse-papiers — copiez le texte ci-dessous manuellement.',
		earlierWaits: 'Un texte précédent attend encore d’être copié. Fermez celui-ci pour le voir.',
		copyAgain: 'Copier à nouveau',
		copiedAgain: 'Copié',
		dismiss: 'Fermer',
		translatingNote: (language: string) => `Traduction en ${language}`
	},

	recording: {
		open: 'Transcrire un enregistrement…',
		opening: 'Ouverture de l’enregistrement…',
		files: 'Audio et vidéo',
		title: 'Transcrire un enregistrement',
		intro:
			'Transcrit, avec les minutages, ce qui est dit dans un fichier audio ou vidéo : à enregistrer en texte, en document Word ou en sous-titres. Le fichier est lu sur cet ordinateur et n’est envoyé nulle part.',
		lengthUnknown: 'Durée inconnue',
		modelHint:
			'Un modèle plus précis prend plus de temps. L’ordinateur reste utilisable pendant ce temps.',
		translate: 'Traduire en anglais',
		replaces: 'Sa transcription prend la place de celle qui est à l’écran.',
		unsaved: 'La transcription à l’écran n’est pas enregistrée, et celle-ci prend sa place.',
		saveFirst: 'L’enregistrer d’abord…',
		start: 'Transcrire',
		startUnsaved: 'Transcrire sans l’enregistrer',
		stop: 'Arrêter la transcription',
		activeSession: {
			title: 'Un enregistrement est en cours de transcription',
			body: (elapsed: string) =>
				`La transcription dure depuis ${elapsed}. Fermer l’arrête là, garde ce qui est déjà transcrit, puis quitte l’application.`,
			keep: 'Continuer la transcription'
		},
		another: 'Choisir un autre fichier…',
		reached: (at: string, length: string) => `${at} sur ${length}`,
		left: (minutes: number) =>
			minutes ? `encore ${minutes} min environ` : 'encore moins d’une minute',
		finished: 'Transcrit jusqu’à la fin.',
		stopped: (at: string) => `Arrêté à ${at}.`,
		broken: (at: string) => `Transcrit jusqu’à ${at}.`,
		nothing: 'Aucune parole n’y a été trouvée.'
	},

	// One sentence per failure the core can name (`src-tauri/src/errors.rs`). The technical
	// detail is appended in parentheses by `describeError`, so none of these end in a full
	// stop. Keep the ids and the keys in step: `errors.test.ts` reads the Rust file and fails
	// if a failure the core can report has no sentence here.
	error: {
		whisperModel: 'Le modèle de transcription n’a pas pu être préparé',
		whisperNoSpace: 'Espace disque insuffisant pour télécharger ce modèle',
		whisperSession: 'La transcription locale n’a pas pu se terminer ; elle peut être incomplète',
		whisperTest: 'Le modèle n’a pas pu être testé',
		whisperCpu:
			'La transcription locale ne peut pas fonctionner sur ce processeur ; choisissez un autre moteur, par exemple la démonstration intégrée',
		deviceEnumeration: 'Windows n’a pas pu énumérer les appareils audio',
		keychain: 'Le Gestionnaire d’informations d’identification Windows a refusé la demande',
		apiKeyFormat:
			'La clé API n’a pas été enregistrée. Copiez-la de nouveau depuis la page du fournisseur : celle-ci contient un espace ou un caractère qu’aucune clé API ne comporte',
		demoUnavailable: 'La démonstration intégrée n’a pas pu être préparée',
		sessionStart: 'La session n’a pas pu démarrer',
		sessionPause: 'La session n’a pas pu être mise en pause ni reprise',
		sessionFallback: 'La source n’a pas pu être poursuivie avec un autre moteur',
		audioTestStart: 'Le test audio n’a pas pu ouvrir cette source',
		overlayWindow: 'La fenêtre de surimpression n’a pas répondu',
		operatorWindow: 'La fenêtre principale n’a pas répondu',
		transcriptWrite: 'La transcription n’a pas pu être écrite',
		recoveryWrite: 'La copie de récupération n’a pas pu être écrite',
		recoveryRead: 'La copie de récupération de votre dernière session n’a pas pu être lue',
		recoveryDelete: 'La copie de récupération n’a pas pu être supprimée',
		historyStorage: 'Le dossier de l’historique n’a pu être ni lu ni modifié',
		historySessionDeleted: 'Cette session a été supprimée et ne peut plus être renommée',
		openLink: 'Windows n’a pas pu ouvrir la page',
		taskFailed: 'Une tâche en arrière-plan s’est arrêtée de façon inattendue',
		micStream:
			'Le microphone a cessé d’envoyer de l’audio. Vérifiez la connexion dans Paramètres Windows > Système > Son, puis réessayez',
		micCapture:
			'La capture du microphone a échoué. Si l’accès est bloqué, activez-le dans Paramètres Windows > Confidentialité et sécurité > Microphone, puis redémarrez',
		micNone: 'Aucun microphone n’est connecté à ce PC. Branchez-en un ou choisissez Audio système',
		systemCapture:
			'La capture de l’audio système a échoué. Vérifiez la sortie sélectionnée dans Paramètres Windows > Système > Son, puis réessayez',
		applicationClosed:
			'L’application sous-titrée a été fermée. Rouvrez-la, sélectionnez-la de nouveau, puis redémarrez',
		outputDisconnected:
			'La sortie sous-titrée a été déconnectée ou désactivée. Choisissez une autre sortie, puis redémarrez',
		providerRejected:
			'Le fournisseur a refusé la connexion — vérifiez la clé API et l’accès au modèle',
		deeplPaidPlan:
			'DeepL Voice nécessite un forfait API DeepL payant ; les clés API gratuites, qui se terminent par :fx, ne peuvent pas ouvrir de session vocale',
		deeplVocabulary: 'DeepL n’a pas listé les glossaires et termes prononcés de votre compte',
		deeplNoKey: 'Enregistrez d’abord votre clé API DeepL : les listes viennent de votre compte',
		providerStopped: 'Le fournisseur a mis fin à la session',
		providerReconnecting: 'La connexion a été perdue ; reconnexion en cours',
		zoomLink:
			'Ce n’est pas un lien de sous-titrage Zoom. Pendant la réunion, choisissez Configurer le sous-titreur manuel et copiez de nouveau le jeton d’API',
		zoomRefused:
			'Zoom a refusé le lien de sous-titrage : il a peut-être expiré, été révoqué ou été copié de façon incomplète. Copiez un nouveau jeton d’API',
		zoomNotSharing: 'Les sous-titres ne sont pas partagés avec Zoom',
		clipboardWrite: 'Le texte n’a pas pu être copié dans le presse-papiers',
		recordingOpen: 'L’enregistrement n’a pas pu être ouvert',
		recordingFormat:
			'Ce fichier ne peut pas être lu : il est endommagé, ou dans un format que cette application ne connaît pas. Les fichiers MP3, M4A, WAV, FLAC, Ogg, Opus, MP4, MOV, MKV et WebM conviennent en général',
		recordingSilent: 'Ce fichier n’a pas de son',
		recordingRead: 'L’enregistrement n’a pas pu être lu jusqu’à la fin',
		tipPurchase: 'L’App Store n’a pas pu finaliser le pourboire'
	}
};
