// The home page in French, in the words of the app (src/lib/i18n/fr.ts) and of the French
// listing in docs/store-listing-next.md. `en.ts` says how these files work.

import type { Facts } from '../facts';
import type { Content } from './en';

/** The space that French puts before `:`, `;`, `!`, `?` and inside `« »` must not end a line. */
function unbroken<T>(value: T): T {
	if (typeof value === 'string')
		return value.replace(/ ([:;!?»])/g, '\u00a0$1').replace(/« /g, '«\u00a0') as T;
	if (Array.isArray(value)) return value.map(unbroken) as T;
	if (typeof value === 'function')
		return ((...all: unknown[]) =>
			unbroken((value as (...all: unknown[]) => unknown)(...all))) as T;
	if (value && typeof value === 'object')
		return Object.fromEntries(Object.entries(value).map(([key, it]) => [key, unbroken(it)])) as T;
	return value;
}

const words = ({ count, checked, languages }: Facts): Content => ({
	title: 'Sous-titres et traduction en direct · Live Translation & Subtitles',
	description: `Sous-titrez gratuitement vos exposés, appels et vidéos en direct. Hors ligne avec Whisper, ou traduits vers ${count.gemini} langues avec votre propre clé API.`,
	card: 'Une diapositive et, sur sa partie basse, des sous-titres en direct en français et en allemand.',

	skip: 'Aller au contenu',
	top: 'Retour en haut de la page',
	nav: {
		label: 'Site',
		features: 'Fonctions',
		engines: 'Moteurs et tarifs',
		privacy: 'Confidentialité',
		guides: 'Guides',
		download: 'Télécharger'
	},
	languages: 'Cette page dans d’autres langues',

	hero: {
		title: 'Sous-titres et traduction en direct sur tous les écrans',
		lead: 'Une application gratuite qui écoute un microphone ou le son de votre ordinateur, et écrit ce qui se dit sur vos diapositives, votre appel ou votre vidéo. Elle fonctionne hors ligne, ou traduit avec le service cloud que vous choisissez.',
		stores: {
			windows: 'Microsoft Store',
			mac: 'Mac App Store',
			linux: 'Paquets Linux'
		},
		facts:
			'Gratuite et open source, sans compte. Pour Windows 11, macOS 15 sur puce Apple, et Linux.',
		demo: {
			label: 'Ce que voit le public : un exposé en anglais, sous-titré en français et en allemand.',
			choose: 'Sous-titres en',
			first: 'français',
			second: 'allemand',
			both: 'les deux',
			pause: 'Pause',
			play: 'Lecture'
		}
	},

	overview: {
		title: 'Vous pilotez une fenêtre. Le public lit les sous-titres.',
		lead: 'La personne aux commandes travaille dans la fenêtre ci-dessous. Le public ne voit que le bandeau de sous-titres, au projecteur, dans l’appel ou sur le film.',
		picture:
			'L’application avant une séance : à gauche, le choix entre traduction et sous-titres, le son à écouter et le moteur ; à droite, une liste de vérifications où tout est prêt.',
		steps: [
			{
				name: 'Choisissez le son',
				text: 'Un microphone dans la salle, tout ce que joue l’ordinateur, une seule application, ou la salle et l’ordinateur ensemble.'
			},
			{
				name: 'Choisissez le moteur',
				text: 'Un modèle de reconnaissance vocale sur votre ordinateur, ou un service cloud avec votre propre clé. Le prix à l’heure est écrit à côté de chacun.'
			},
			{
				name: 'Placez les sous-titres',
				text: 'Glissez le bandeau là où le public regarde et verrouillez-le. Les clics passent ensuite au travers, vers ce qui se trouve dessous.'
			}
		],
		after:
			'Une liste de vérifications teste alors le niveau du son et la clé, et **Répéter** fait passer un exposé d’exemple par toute la chaîne : vous la voyez fonctionner avant l’arrivée du public.'
	},

	chapters: [
		{
			id: 'offline',
			title: 'Des sous-titres hors ligne et gratuits',
			lead: 'Téléchargez une fois un modèle, et l’application écrit les sous-titres sans connexion, sans compte et sans clé. Rien de ce qui se dit ne quitte l’ordinateur.',
			picture: {
				name: 'engines',
				alt: 'Le choix du moteur pour les sous-titres : Sur cet ordinateur, gratuit, est sélectionné au-dessus de Mistral, Gemini et OpenAI avec leurs prix à l’heure, puis viennent le modèle Whisper, les réglages des mots affichés au fil de la parole et de la carte graphique, et le bouton qui teste l’ordinateur.'
			},
			features: [
				{
					name: 'Whisper, en 99 langues',
					text: 'Quatre modèles de 31 à 547 Mo, pour un portable ancien ou rapide. Il peut détecter la langue tout seul, et utilise la carte graphique — ou le NPU Hexagon d’un Snapdragon — quand c’est possible.',
					later: {
						text: 'Les mots s’affichent au fil de la parole, et un test trouve le meilleur modèle pour votre ordinateur.',
						since: '2.7.0'
					}
				},
				{
					name: 'Cohere Transcribe, en 14',
					text: 'Plus précis et plus rapide que Whisper dans les langues qu’il connaît, avec le seul processeur.'
				},
				{
					name: 'Vers l’anglais, hors ligne aussi',
					text: 'Whisper peut traduire chacune de ses langues vers l’anglais sans connexion.'
				},
				{
					name: 'Une réserve pour le cloud',
					text: 'Si un service cloud s’arrête en pleine séance, un clic confie son audio au modèle de votre ordinateur. La transcription continue.'
				}
			],
			more: '[Les sous-titres hors ligne avec Whisper et Cohere](local-whisper.md)'
		},
		{
			id: 'translation',
			title: `La traduction en direct vers ${count.gemini} langues`,
			lead: 'Avec votre propre clé Google Gemini, Qwen, DeepL ou OpenAI, les sous-titres paraissent dans une autre langue un instant après les paroles.',
			picture: {
				name: 'languages',
				alt: 'La vue en direct d’une séance : une phrase en anglais et, dessous, en grands caractères, sa traduction en français puis en allemand.'
			},
			features: [
				{
					name: 'Deux langues à la fois',
					text: 'L’une au-dessus de l’autre dans le même bandeau. Les paroles originales peuvent rester dessous, en petit, pour qui suit l’intervenant.'
				},
				{
					name: 'Des noms bien écrits',
					text: 'Donnez au moteur vos intervenants, vos institutions et vos termes techniques, un par un ou par liste de 1 000 au plus.',
					later: { text: 'DeepL suit un glossaire de votre compte DeepL.', since: '2.7.0' }
				},
				{
					name: 'De droite à gauche',
					text: 'L’arabe, l’hébreu, le persan et l’ourdou sont composés dans leur sens de lecture, à côté d’une langue qui va dans l’autre.'
				}
			],
			more: '[Les langues de chaque moteur](language-coverage.md)',
			table: {
				summary: `Les ${languages.length} langues et variantes, et les services qui traduisent vers chacune`,
				language: 'Langue',
				yes: 'oui',
				no: 'non'
			}
		},
		{
			id: 'overlay',
			title: 'Sur les diapositives, les appels, les films et les jeux',
			lead: 'Les sous-titres ont leur propre fenêtre transparente, devant toutes les autres. Elle retient sa place pour chaque disposition d’écrans et ne change rien au programme du dessous.',
			picture: {
				name: 'appearance',
				alt: 'Les réglages des sous-titres : préréglages, taille, police, couleurs et fond, avec le rapport de contraste et un aperçu sur une diapositive claire et sur une sombre.'
			},
			features: [
				{
					name: 'Lisibles du dernier rang',
					text: 'Taille, police, couleurs et fond, essayés sur une diapositive claire et une sombre, avec le contraste mesuré.'
				},
				{
					name: 'Trois façons de composer les lignes',
					text: 'Remplissez le bandeau, gardez des lignes courtes, ou prenez la *Lecture stable*, où le texte monte d’une ligne entière à la fois.'
				},
				{
					name: 'Des places enregistrées',
					text: 'Jusqu’à six, comme le bas du projecteur et le haut du portable, et un clic pour passer de l’une à l’autre.'
				},
				{
					name: 'Un deuxième écran',
					text: 'Avec ses propres sous-titres, dans la même langue ou dans l’autre.',
					since: '2.7.0'
				},
				{
					name: 'Sans les « euh »',
					text: 'Les hésitations disparaissent de l’écran, d’après une liste que vous modifiez. La transcription les garde.'
				},
				{
					name: 'Dans Zoom',
					text: 'Envoyez une langue vers les sous-titres de la réunion elle-même. Les participants les activent dans Zoom et n’installent rien.'
				},
				{
					name: 'Dans un jeu',
					text: 'Suivez un chat vocal dans une autre langue, en mode fenêtré ou sans bordure. Rien n’est injecté dans le jeu.'
				}
			],
			more: '[La disposition des sous-titres](caption-layout.md) et [les sous-titres dans Zoom](zoom-captions.md)'
		},
		{
			id: 'transcript',
			title: 'Une transcription, si vous la voulez',
			lead: 'Tout ce qui est sous-titré figure aussi dans une transcription avec les temps. Elle reste en mémoire, et rien n’est écrit sur le disque tant que vous ne l’enregistrez pas.',
			picture: {
				name: 'transcript',
				alt: 'La transcription pendant une séance, avec les temps, un repère pour les questions, les voix de la salle et de l’appel, et les options d’export réglées sur un document Word.'
			},
			features: [
				{
					name: 'Word, Markdown, texte, SRT, WebVTT',
					text: 'Avec ou sans les temps, les paroles originales et vos repères.',
					later: { text: 'Word met deux langues côte à côte.', since: '2.7.0' }
				},
				{
					name: 'Repères et recherche',
					text: 'Marquez le début d’un exposé ou d’une question, et retrouvez un mot pendant que la séance continue.'
				},
				{
					name: 'Les dernières minutes',
					text: 'Copiez les 5, 10 ou 30 dernières minutes pour la personne arrivée en retard.'
				},
				{
					name: 'Historique et récupération',
					text: 'Désactivés au départ. L’historique garde vos séances sur votre ordinateur, pour y chercher et les rouvrir ; la récupération rend les sous-titres après un plantage.'
				}
			],
			more: '[Exporter](transcript-export.md) et [garder les transcriptions](transcript-history.md)'
		},
		{
			id: 'recordings',
			title: 'Enregistrements et dictée',
			lead: 'Les mêmes modèles servent aussi quand personne ne regarde.',
			picture: {
				name: 'recording',
				alt: 'Transcrire un enregistrement : le fichier interview.m4a, de 45 minutes, le modèle, la langue parlée et le bouton Transcrire.'
			},
			features: [
				{
					name: 'Transcrire un enregistrement',
					text: 'Faites d’un entretien, d’un cours ou d’une vidéo une transcription avec les temps, puis enregistrez-la en document Word ou en sous-titres pour la vidéo. Le fichier est lu sur votre ordinateur, sans frais : MP3, M4A, MP4, WAV, FLAC, Opus, WebM et d’autres.',
					since: '2.7.0'
				},
				{
					name: 'Dicter',
					text: 'Parlez, cliquez sur **Arrêter et copier**, et collez le texte où vous voulez, traduit si vous le souhaitez. Il ne paraît ni dans les sous-titres ni dans la transcription.'
				}
			],
			more: '[Transcrire un enregistrement](recordings.md)'
		},
		{
			id: 'running',
			title: 'Pour la personne aux commandes',
			lead: 'Quelqu’un doit veiller sur les sous-titres pendant que les autres écoutent. Voici ce qu’il a sous la main.',
			picture: {
				name: 'running',
				alt: 'Les commandes pendant une séance : le moteur et les langues, le niveau de chaque source, le coût estimé, la taille des sous-titres, les places enregistrées et une annonce pour le public.'
			},
			features: [
				{
					name: 'Des profils',
					text: 'Enregistrez toute la configuration d’une salle ou d’une réunion : moteur, langues, son, apparence et place.'
				},
				{
					name: 'Les pauses',
					text: '**Pause** ferme la connexion, et la facturation avec elle. Une annonce telle que « Reprise dans un instant » prend la place des sous-titres.'
				},
				{
					name: 'Un garde-fou de dépenses',
					text: 'Le coût estimé est toujours visible. Une séance silencieuse peut se mettre en pause, et un avertissement paraît au coût ou à la durée que vous fixez.'
				},
				{
					name: 'Chaque voix une seule fois',
					text: 'Avec des haut-parleurs, le microphone entend aussi l’appel. L’application peut écarter ce qu’elle a déjà sous-titré.'
				},
				{
					name: 'Des raccourcis',
					text: 'Pour tout ce qui ne peut pas attendre. Deux d’entre eux, la pause et le masquage, peuvent agir pendant un diaporama en plein écran.'
				},
				{
					name: 'Quand quelque chose lâche',
					text: 'Le message nomme ce qui s’est arrêté, un microphone ou une connexion, et donne le bouton pour continuer.'
				},
				{
					name: 'Une interface pour vous',
					text: 'En français, en anglais ou en allemand, claire ou sombre, avec un texte jusqu’à 150 % et toutes les commandes au clavier et au lecteur d’écran.'
				}
			],
			more: '[Sous-titrer un événement](captioning-an-event.md) et [l’accessibilité](accessibility.md)'
		}
	],

	comingWith: (version: string) => `à partir de la version ${version}`,

	engines: {
		title: 'Quel moteur, et à quel prix',
		lead: 'L’application est gratuite. Un service cloud vous facture directement, sur votre compte et votre clé ; l’application ne vend rien et ne prend aucune part.',
		choices: [
			[
				'Pas de connexion, ou rien ne doit sortir de la salle',
				'Whisper ou Cohere, sur votre ordinateur'
			],
			['Le plus grand choix de langues', 'Gemini'],
			['La traduction la moins chère, ou une langue d’Asie', 'Qwen'],
			['Des sous-titres du cloud, pour un ordinateur lent', 'Gemini ou Mistral'],
			['Vous payez déjà un forfait DeepL', 'DeepL, encore expérimental']
		],
		caption:
			'Coût d’une heure de son d’une source, en dollars américains. Une deuxième source ou une deuxième langue de sous-titres compte pour une de plus.',
		head: {
			engine: 'Moteur',
			does: 'Ce qu’il écrit',
			cost: 'Par heure',
			sound: 'Où va le son'
		},
		free: 'Gratuit',
		key: 'Obtenir une clé',
		subtitles: 'Sous-titres',
		translation: 'Traduction',
		local: {
			name: 'Whisper et Cohere Transcribe',
			does: 'Sous-titres en 99 langues avec Whisper ou 14 avec Cohere, en direct ou d’après un enregistrement. Traduction vers l’anglais avec Whisper.',
			sound:
				'Nulle part. Seul le téléchargement du modèle passe par Internet, de 31 Mo à 1,3 Go depuis Hugging Face (et Qualcomm AI Hub pour les modèles NPU Hexagon sur Snapdragon).'
		},
		cloud: {
			gemini: {
				name: 'Google Gemini',
				does: `Traduction vers ${count.gemini} langues. Sous-titres dans la langue parlée.`,
				sound:
					'Chez Google. Avec une clé gratuite, Google [peut s’en servir pour améliorer ses produits](https://aistudio.google.com/docs/terms), et des personnes peuvent l’écouter, sauf dans l’EEE, en Suisse et au Royaume-Uni.'
			},
			openai: {
				name: 'OpenAI',
				does: `Traduction vers ${count.openai} langues. Sous-titres dans la langue parlée.`,
				sound: 'Chez OpenAI.'
			},
			deepl: {
				name: 'DeepL',
				does: `Traduction vers ${count.deepl} langues. Exige un forfait API payant, et reste expérimental : il n’a pas encore servi dans une vraie séance.`,
				sound: 'Chez DeepL, à Cologne, en Allemagne.'
			},
			qwen: {
				name: 'Qwen LiveTranslate',
				does: `Traduction vers ${count.qwen} langues, dont le chinois, le cantonais, le japonais, le coréen, le thaï, le vietnamien, l’indonésien, le hindi, le bengali et l’ourdou.`,
				sound: 'Chez Alibaba Cloud, à Singapour.'
			},
			mistral: {
				name: 'Mistral',
				does: 'Sous-titres dans la langue parlée, en 46 langues et dialectes d’après Mistral.',
				sound:
					'Chez Mistral, qui peut s’en servir pour améliorer ses services sauf si vous [le désactivez](https://help.mistral.ai/en/articles/455207-can-i-opt-out-of-my-input-or-output-data-being-used-for-training).'
			}
		},
		sources: `Tarifs de [Google](https://aistudio.google.com/docs/pricing), d’[OpenAI](https://developers.openai.com/api/docs/pricing), de [Mistral](https://docs.mistral.ai/models/voxtral-mini-transcribe-realtime-3-1) et d’[Alibaba Cloud](https://www.alibabacloud.com/help/en/model-studio/model-pricing), vérifiés le ${checked('gemini')}. DeepL ne publie pas son prix pour la parole ; celui-ci est rapporté par des tiers, et a été vérifié le ${checked('deepl')}. Gemini et Qwen coûtent d’autant plus qu’il y a à traduire, d’où une fourchette. Les tarifs changent : l’application montre celui qu’elle connaît et le jour de sa vérification.`,
		more: '[Choisir un moteur cloud et obtenir une clé](cloud-engines.md)'
	},

	privacy: {
		title: 'Où vont vos paroles',
		lead: 'Le développeur n’a ni serveur, ni comptes, ni statistiques : il n’y a personne entre vous et le service que vous choisissez.',
		points: [
			{
				name: 'Sur votre ordinateur',
				text: 'Avec Whisper et Cohere, le son et les enregistrements restent sur votre ordinateur. La parole en attente passe par un fichier temporaire, que l’application supprime.'
			},
			{
				name: 'Avec un service cloud',
				text: 'Le son va directement au fournisseur, sous votre propre compte. L’application vous le demande avant la première séance avec chacun, et dit ce qu’il peut en faire.'
			},
			{
				name: 'Vos clés',
				text: 'Elles sont gardées par le Gestionnaire d’informations d’identification de Windows, le Trousseau de macOS ou le trousseau de Linux, et ne vont qu’au fournisseur concerné.'
			},
			{
				name: 'Vos transcriptions',
				text: 'Rien n’est écrit sur le disque tant que vous n’exportez pas et n’activez ni l’historique ni la copie de récupération. Zoom reçoit du texte, jamais du son, et seulement pendant le partage.'
			}
		],
		more: '[Lire la politique de confidentialité](privacy.md), en anglais'
	},

	questions: {
		title: 'Avant d’installer',
		list: [
			{
				name: 'Fonctionne-t-elle avec Teams, Google Meet ou Webex ?',
				text: 'Oui. Elle sous-titre tout ce que joue votre ordinateur : elle ne demande rien à la réunion et n’y entre pas. Zoom peut aussi montrer les sous-titres à ses participants.'
			},
			{
				name: 'Le public doit-il installer quelque chose ?',
				text: 'Non. Il lit les sous-titres sur votre écran ou au projecteur. Dans un appel, partagez l’écran entier et non une seule fenêtre, car les sous-titres ont la leur.'
			},
			{
				name: 'Est-elle précise ?',
				text: 'Cela dépend de la voix, du microphone, de la langue et du moteur. Essayez-la avec vos intervenants et dans votre salle avant le jour venu.'
			},
			{
				name: 'Marchera-t-elle sur mon ordinateur ?',
				text: 'Il faut Windows 11, un Mac à puce Apple avec macOS 15, ou un Linux 64 bits sur Intel ou AMD. Il n’y a pas de version pour Windows 10, les Mac Intel ou les téléphones.'
			},
			{
				name: 'Qui la développe ?',
				text: '[Frédérick Madore](https://www.frederickmadore.com/), sous licence MIT. Le [code source](https://github.com/fmadore/Live-translation) est sur GitHub, où l’on peut aussi [signaler un problème](https://github.com/fmadore/Live-translation/issues).'
			}
		]
	},

	guides: {
		title: 'Guides',
		lead: 'Pas à pas, et que faire quand quelque chose ne va pas. Les guides sont en anglais.',
		all: 'Tous les guides, et ce que contient chacun',
		groups: {
			start: 'Pour commencer',
			engines: 'Moteurs et langues',
			screen: 'À l’écran',
			session: 'Pendant une séance',
			transcripts: 'Transcriptions'
		},
		titles: {
			installing: 'Installer et mettre à jour',
			'captioning-an-event': 'Sous-titrer un événement',
			troubleshooting: 'Dépannage',
			'local-whisper': 'Sous-titres hors ligne',
			'cloud-engines': 'Moteurs cloud et clés',
			'qwen-livetranslate': 'Configurer Qwen',
			'language-coverage': 'Langues des sous-titres',
			'names-and-terms': 'Noms et termes',
			'caption-layout': 'Disposition des sous-titres',
			'zoom-captions': 'Sous-titres dans Zoom',
			accessibility: 'Accessibilité',
			usability: 'Commandes et profils',
			'application-capture': 'Capter une seule application',
			recordings: 'Transcrire un enregistrement',
			'transcript-export': 'Exporter une transcription',
			'transcript-history': 'Garder les transcriptions'
		}
	},

	download: {
		title: 'Télécharger',
		version: (version: string, date: string) =>
			`Version ${version}, ${date}. [Les nouveautés](changelog.md), en anglais`,
		stores:
			'Le Microsoft Store et le Mac App Store mettent l’application à jour tout seuls. Ils vérifient d’abord chaque version : une nouveauté y arrive quelques jours après GitHub.',
		windows: {
			name: 'Windows',
			needs: 'Windows 11, Intel, AMD ou ARM',
			store: 'Microsoft Store',
			file: 'Programme d’installation sur GitHub',
			notes: [
				'Dans un terminal : `winget install 9PFB8LR3RR9X`',
				'Le programme d’installation est pour Intel et AMD. Il n’est pas signé, et [Windows affiche un avertissement](installing.md#the-installer-from-github).',
				'Les sous-titres hors ligne exigent un processeur doté d’AVX2, absent de modèles anciens ou d’entrée de gamme.'
			]
		},
		mac: {
			name: 'macOS',
			needs: 'macOS 15 ou plus récent, puce Apple',
			store: 'Mac App Store',
			file: 'Image disque sur GitHub',
			notes: [
				'Avec Homebrew : `brew install --cask fmadore/tap/live-translation`',
				'macOS demande l’accès au microphone et au son du système la première fois. L’application n’enregistre jamais l’écran.'
			]
		},
		linux: {
			name: 'Linux',
			needs: '64 bits, Intel ou AMD, PulseAudio ou PipeWire',
			notes: [
				'Les sous-titres restent devant des diapositives en plein écran sous X11 et, à partir de la version qui suit la 2.7.0, [sous Wayland aussi](installing.md#linux).',
				'Capter une seule application est possible à partir de la version qui suit la 2.7.0.'
			]
		},
		help: '[Installer, pas à pas](installing.md) et [dépannage](troubleshooting.md)'
	},

	footer: {
		label: 'Plus',
		privacy: 'Politique de confidentialité',
		changelog: 'Nouveautés',
		support: 'Assistance',
		source: 'Code source',
		developers: 'Pour les développeurs',
		credit:
			'Une application de [Frédérick Madore](https://www.frederickmadore.com/). Gratuite et open source, sous [licence MIT](https://github.com/fmadore/Live-translation/blob/main/LICENSE), avec ses [licences tierces](https://github.com/fmadore/Live-translation/tree/main/src-tauri/resources/licenses) (le paquet Windows ARM64 du Store inclut les bibliothèques Qualcomm QNN sous licence Qualcomm AI Stack License).',
		zoom: 'Zoom est une marque de Zoom Communications, Inc. ; Qualcomm, Snapdragon et Hexagon sont des marques de Qualcomm Incorporated. Aucune n’a part à cette application.'
	}
});

export const fr = (facts: Facts): Content => unbroken(words(facts));
