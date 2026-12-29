// The home page in German, in the words of the app (src/lib/i18n/de.ts) and of the German
// listing in docs/store-listing-next.md. `en.ts` says how these files work.

import type { Facts } from '../facts';
import type { Content } from './en';

export const de = ({ count, checked, languages }: Facts): Content => ({
	title: 'Live-Untertitel und Übersetzung · Live Translation & Subtitles',
	description: `Kostenlose Live-Untertitel für Vorträge, Anrufe und Videos. Offline mit Whisper oder mit eigenem API-Schlüssel in ${count.gemini} Sprachen übersetzt.`,
	card: 'Eine Folie mit Live-Untertiteln auf Deutsch und Englisch über ihrem unteren Teil.',

	skip: 'Zum Inhalt springen',
	top: 'Zum Seitenanfang',
	nav: {
		label: 'Website',
		features: 'Funktionen',
		engines: 'Engines und Preise',
		privacy: 'Datenschutz',
		guides: 'Anleitungen',
		download: 'Download'
	},
	languages: 'Diese Seite in anderen Sprachen',

	hero: {
		title: 'Live-Untertitel und Übersetzung auf jedem Bildschirm',
		lead: 'Eine kostenlose App, die einem Mikrofon oder dem Ton Ihres Computers zuhört und das Gesagte über Ihre Folien, Ihren Anruf oder Ihr Video schreibt. Sie arbeitet offline oder übersetzt mit einem Cloud-Dienst Ihrer Wahl.',
		stores: {
			windows: 'Microsoft Store',
			mac: 'Mac App Store',
			linux: 'Linux-Pakete'
		},
		facts:
			'Kostenlos und quelloffen, ohne Konto. Für Windows 11, macOS 15 auf Apple-Chips und Linux.',
		demo: {
			label:
				'Das sieht das Publikum: ein Vortrag auf Französisch, mit Untertiteln auf Deutsch und Englisch.',
			choose: 'Untertitel auf',
			first: 'Deutsch',
			second: 'Englisch',
			both: 'Beides',
			pause: 'Pause',
			play: 'Abspielen'
		}
	},

	overview: {
		title: 'Sie bedienen ein Fenster. Alle anderen lesen die Untertitel.',
		lead: 'Wer die Untertitel betreut, arbeitet in diesem Fenster. Das Publikum sieht nur den Untertitelstreifen, auf der Leinwand, im Anruf oder über dem Film.',
		picture:
			'Die App vor einer Sitzung: links die Wahl zwischen Übersetzung und Untertiteln, die Audioquelle und die Engine, rechts eine Checkliste, auf der alles bereit ist.',
		steps: [
			{
				name: 'Den Ton wählen',
				text: 'Ein Mikrofon im Raum, alles, was der Computer abspielt, eine einzelne Anwendung oder Raum und Computer zusammen.'
			},
			{
				name: 'Die Engine wählen',
				text: 'Ein Sprachmodell auf Ihrem Computer oder ein Cloud-Dienst mit Ihrem eigenen Schlüssel. Der Preis pro Stunde steht jeweils daneben.'
			},
			{
				name: 'Die Untertitel platzieren',
				text: 'Ziehen Sie den Streifen dorthin, wo das Publikum hinschaut, und fixieren Sie ihn. Klicks gehen dann hindurch zu dem, was darunter liegt.'
			}
		],
		after:
			'Eine Checkliste prüft danach Tonpegel und Schlüssel, und **Probelauf** schickt einen Beispielvortrag durch die ganze Kette. So sehen Sie, dass alles läuft, bevor jemand kommt.'
	},

	chapters: [
		{
			id: 'offline',
			title: 'Offline-Untertitel, kostenlos',
			lead: 'Laden Sie einmal ein Sprachmodell herunter, und die App untertitelt ohne Verbindung, ohne Konto und ohne Schlüssel. Nichts, was gesagt wird, verlässt den Computer.',
			picture: {
				name: 'engines',
				alt: 'Die Wahl der Engine für Untertitel: Auf diesem Computer, kostenlos, ist ausgewählt, darunter Mistral, Gemini und OpenAI mit ihren Preisen pro Stunde, dann das Whisper-Modell, die Schalter für Wörter, während sie gesprochen werden, und für die Grafikkarte, und der Knopf, der den Computer testet.'
			},
			features: [
				{
					name: 'Whisper, in 99 Sprachen',
					text: 'Vier Modelle von 31 bis 547 MB, für ältere und für schnelle Laptops. Es erkennt die Sprache auf Wunsch selbst und nutzt die Grafikkarte — oder die Hexagon-NPU eines Snapdragon — wenn es kann.',
					later: {
						text: 'Wörter erscheinen, während sie gesprochen werden, und ein Test findet das beste Modell für Ihren Computer.',
						since: '2.7.0'
					}
				},
				{
					name: 'Cohere Transcribe, in 14',
					text: 'In seinen Sprachen genauer und schneller als Whisper, allein mit dem Prozessor.'
				},
				{
					name: 'Ins Englische, auch offline',
					text: 'Whisper kann jede seiner Sprachen ohne Verbindung ins Englische übersetzen.'
				},
				{
					name: 'Eine Reserve für die Cloud',
					text: 'Fällt ein Cloud-Dienst mitten in der Sitzung aus, übernimmt nach einem Klick das Modell auf Ihrem Computer. Das Transkript läuft weiter.'
				}
			],
			more: '[Offline-Untertitel mit Whisper und Cohere](local-whisper.md)'
		},
		{
			id: 'translation',
			title: `Live-Übersetzung in ${count.gemini} Sprachen`,
			lead: 'Mit Ihrem eigenen Schlüssel für Google Gemini, Qwen, DeepL oder OpenAI erscheinen die Untertitel kurz nach dem Gesagten in einer anderen Sprache.',
			picture: {
				name: 'languages',
				alt: 'Die Live-Ansicht einer Sitzung: ein Satz auf Französisch und darunter, in großer Schrift, seine Übersetzung ins Deutsche und ins Englische.'
			},
			features: [
				{
					name: 'Zwei Sprachen zugleich',
					text: 'Übereinander im selben Streifen. Der Originaltext kann klein darunter stehen bleiben, für alle, die der sprechenden Person folgen.'
				},
				{
					name: 'Namen richtig geschrieben',
					text: 'Geben Sie der Engine Ihre Vortragenden, Institutionen und Fachbegriffe, einzeln oder als Liste mit bis zu 1.000.',
					later: { text: 'DeepL folgt einem Glossar aus Ihrem DeepL-Konto.', since: '2.7.0' }
				},
				{
					name: 'Von rechts nach links',
					text: 'Arabisch, Hebräisch, Persisch und Urdu werden in ihrer Leserichtung gesetzt, neben einer Sprache, die andersherum läuft.'
				}
			],
			more: '[Die Sprachen jeder Engine](language-coverage.md)',
			table: {
				summary: `Alle ${languages.length} Sprachen und Varianten, und welcher Dienst in welche übersetzt`,
				language: 'Sprache',
				yes: 'ja',
				no: 'nein'
			}
		},
		{
			id: 'overlay',
			title: 'Über Folien, Anrufen, Filmen und Spielen',
			lead: 'Die Untertitel haben ein eigenes, transparentes Fenster vor allen anderen. Es merkt sich seinen Platz für jede Bildschirmanordnung und ändert nichts an dem Programm darunter.',
			picture: {
				name: 'appearance',
				alt: 'Die Untertitel-Einstellungen: Voreinstellungen, Größe, Schriftart, Farben und Hintergrund, mit dem Kontrastverhältnis und einer Vorschau auf einer hellen und einer dunklen Folie.'
			},
			features: [
				{
					name: 'Lesbar aus der letzten Reihe',
					text: 'Größe, Schriftart, Farben und Hintergrund, auf einer hellen und einer dunklen Folie ausprobiert, mit gemessenem Kontrast.'
				},
				{
					name: 'Drei Arten, die Zeilen zu setzen',
					text: 'Den Streifen füllen, die Zeilen kurz halten oder der *Ruhige Lesemodus*, in dem der Text immer um eine ganze Zeile nach oben rückt.'
				},
				{
					name: 'Gespeicherte Positionen',
					text: 'Bis zu sechs, etwa unten auf der Leinwand und oben auf dem Laptop, und ein Klick, um zu wechseln.'
				},
				{
					name: 'Ein zweiter Bildschirm',
					text: 'Mit eigenen Untertiteln, in derselben oder in der anderen Sprache.',
					since: '2.7.0'
				},
				{
					name: 'Ohne „ähm“',
					text: 'Zögerlaute bleiben vom Bildschirm weg, nach einer Liste, die Sie bearbeiten. Im Transkript stehen sie weiterhin.'
				},
				{
					name: 'In Zoom',
					text: 'Senden Sie eine Sprache an die Untertitel des Meetings selbst. Die Teilnehmenden schalten sie in Zoom ein und installieren nichts.'
				},
				{
					name: 'Im Spiel',
					text: 'Folgen Sie einem Sprachchat in einer anderen Sprache, im Fenstermodus oder randlos. In das Spiel wird nichts eingeschleust.'
				}
			],
			more: '[Die Anordnung der Untertitel](caption-layout.md) und [Untertitel in Zoom](zoom-captions.md)'
		},
		{
			id: 'transcript',
			title: 'Ein Transkript, wenn Sie es wollen',
			lead: 'Alles Untertitelte steht auch in einem Transkript mit Zeiten. Es bleibt im Arbeitsspeicher, und nichts wird auf die Festplatte geschrieben, solange Sie es nicht speichern.',
			picture: {
				name: 'transcript',
				alt: 'Das Transkript während einer Sitzung, mit Zeiten, einer Marke für die Fragerunde, den Stimmen aus dem Raum und aus dem Anruf und den Exportoptionen für ein Word-Dokument.'
			},
			features: [
				{
					name: 'Word, Markdown, Text, SRT, WebVTT',
					text: 'Mit oder ohne Zeiten, Originaltext und Ihre Marken.',
					later: { text: 'Word stellt zwei Sprachen nebeneinander.', since: '2.7.0' }
				},
				{
					name: 'Marken und Suche',
					text: 'Markieren Sie, wo ein Vortrag oder eine Frage beginnt, und finden Sie jedes Wort, während die Sitzung weiterläuft.'
				},
				{
					name: 'Die letzten Minuten',
					text: 'Kopieren Sie die letzten 5, 10 oder 30 Minuten für alle, die später kommen.'
				},
				{
					name: 'Verlauf und Wiederherstellung',
					text: 'Beide sind anfangs aus. Der Verlauf behält Sitzungen auf Ihrem Computer, zum Suchen und Öffnen; die Wiederherstellung bringt die Untertitel nach einem Absturz zurück.'
				}
			],
			more: '[Exportieren](transcript-export.md) und [Transkripte behalten](transcript-history.md)'
		},
		{
			id: 'recordings',
			title: 'Aufnahmen und Diktat',
			lead: 'Dieselben Modelle arbeiten auch, wenn niemand zuschaut.',
			picture: {
				name: 'recording',
				alt: 'Eine Aufnahme transkribieren: die Datei interview.m4a, 45 Minuten lang, das Modell, die gesprochene Sprache und die Schaltfläche Transkribieren.'
			},
			features: [
				{
					name: 'Eine Aufnahme transkribieren',
					text: 'Machen Sie aus einem Interview, einem Vortrag oder einem Video ein Transkript mit Zeiten, und speichern Sie es als Word-Dokument oder als Untertitel für das Video. Die Datei wird auf Ihrem Computer gelesen, ohne Kosten: MP3, M4A, MP4, WAV, FLAC, Opus, WebM und weitere.',
					since: '2.7.0'
				},
				{
					name: 'Diktieren',
					text: 'Sprechen Sie, klicken Sie auf **Stoppen & kopieren**, und fügen Sie den Text überall ein, auf Wunsch übersetzt. Er erscheint weder in den Untertiteln noch im Transkript.'
				}
			],
			more: '[Eine Aufnahme transkribieren](recordings.md)'
		},
		{
			id: 'running',
			title: 'Für alle, die die Technik betreuen',
			lead: 'Jemand muss die Untertitel im Auge behalten, während die anderen zuhören. Das steht dafür bereit.',
			picture: {
				name: 'running',
				alt: 'Die Bedienung während einer Sitzung: Engine und Sprachen, der Pegel jeder Quelle, die geschätzten Kosten, die Größe der Untertitel, gespeicherte Positionen und ein Hinweis für das Publikum.'
			},
			features: [
				{
					name: 'Profile',
					text: 'Speichern Sie die ganze Einrichtung eines Raums oder einer Besprechung: Engine, Sprachen, Ton, Aussehen und Platz.'
				},
				{
					name: 'Pausen',
					text: '**Pause** schließt die Verbindung und damit auch die Abrechnung. Ein Hinweis wie „Gleich geht es weiter“ steht so lange an der Stelle der Untertitel.'
				},
				{
					name: 'Eine Kostenbremse',
					text: 'Die geschätzten Kosten sind immer zu sehen. Eine stille Sitzung kann von selbst pausieren, und eine Warnung kommt bei den Kosten oder der Dauer, die Sie festlegen.'
				},
				{
					name: 'Jede Stimme nur einmal',
					text: 'Über Lautsprecher hört das Mikrofon den Anruf mit. Die App kann weglassen, was sie schon untertitelt hat.'
				},
				{
					name: 'Tastenkombinationen',
					text: 'Für alles, was nicht warten kann. Zwei davon, Pause und Ausblenden, wirken auf Wunsch auch während einer Vollbildpräsentation.'
				},
				{
					name: 'Wenn etwas ausfällt',
					text: 'Die Meldung nennt, was stehen geblieben ist, ein Mikrofon oder eine Verbindung, und bietet die Schaltfläche zum Weitermachen.'
				},
				{
					name: 'Eine Oberfläche für Sie',
					text: 'Auf Deutsch, Englisch oder Französisch, hell oder dunkel, mit Text bis 150 % und allem Nötigen per Tastatur und Screenreader.'
				}
			],
			more: '[Eine Veranstaltung untertiteln](captioning-an-event.md) und [Barrierefreiheit](accessibility.md)'
		}
	],

	comingWith: (version: string) => `ab Version ${version}`,

	engines: {
		title: 'Welche Engine, und was sie kostet',
		lead: 'Die App ist kostenlos. Ein Cloud-Dienst rechnet direkt mit Ihnen ab, über Ihr Konto und Ihren Schlüssel; die App verkauft nichts und verdient nicht mit.',
		choices: [
			[
				'Keine Verbindung, oder nichts darf den Raum verlassen',
				'Whisper oder Cohere, auf Ihrem Computer'
			],
			['Die größte Auswahl an Sprachen', 'Gemini'],
			['Die günstigste Übersetzung oder eine asiatische Sprache', 'Qwen'],
			['Untertitel aus der Cloud, für einen langsamen Computer', 'Gemini oder Mistral'],
			['Sie zahlen schon für einen DeepL-Tarif', 'DeepL, noch experimentell']
		],
		caption:
			'Kosten für eine Stunde Ton aus einer Quelle, in US-Dollar. Eine zweite Quelle oder eine zweite Untertitelsprache zählt als weitere.',
		head: {
			engine: 'Engine',
			does: 'Was sie schreibt',
			cost: 'Pro Stunde',
			sound: 'Wohin der Ton geht'
		},
		free: 'Kostenlos',
		key: 'Schlüssel holen',
		subtitles: 'Untertitel',
		translation: 'Übersetzung',
		local: {
			name: 'Whisper und Cohere Transcribe',
			does: 'Untertitel in 99 Sprachen mit Whisper oder 14 mit Cohere, live oder aus einer Aufnahme. Übersetzung ins Englische mit Whisper.',
			sound:
				'Nirgendwohin. Nur der Download des Modells geht ins Internet, 31 MB bis 1,3 GB von Hugging Face (sowie Qualcomm AI Hub für Hexagon-NPU-Modelle auf Snapdragon).'
		},
		cloud: {
			gemini: {
				name: 'Google Gemini',
				does: `Übersetzung in ${count.gemini} Sprachen. Untertitel in der gesprochenen Sprache.`,
				sound:
					'An Google. Bei einem kostenlosen Schlüssel [kann Google ihn nutzen, um seine Produkte zu verbessern](https://aistudio.google.com/docs/terms), und Menschen können ihn anhören, außer im EWR, in der Schweiz und im Vereinigten Königreich.'
			},
			openai: {
				name: 'OpenAI',
				does: `Übersetzung in ${count.openai} Sprachen. Untertitel in der gesprochenen Sprache.`,
				sound: 'An OpenAI.'
			},
			deepl: {
				name: 'DeepL',
				does: `Übersetzung in ${count.deepl} Sprachen. Erfordert einen kostenpflichtigen API-Tarif und ist experimentell: In einer echten Sitzung lief es noch nicht.`,
				sound: 'An DeepL in Köln.'
			},
			qwen: {
				name: 'Qwen LiveTranslate',
				does: `Übersetzung in ${count.qwen} Sprachen, darunter Chinesisch, Kantonesisch, Japanisch, Koreanisch, Thailändisch, Vietnamesisch, Indonesisch, Hindi, Bengalisch und Urdu.`,
				sound: 'An Alibaba Cloud in Singapur.'
			},
			mistral: {
				name: 'Mistral',
				does: 'Untertitel in der gesprochenen Sprache, nach Mistrals Zählung in 46 Sprachen und Dialekten.',
				sound:
					'An Mistral, das ihn zur Verbesserung seiner Dienste nutzen kann, sofern Sie das nicht [ausschalten](https://help.mistral.ai/en/articles/455207-can-i-opt-out-of-my-input-or-output-data-being-used-for-training).'
			}
		},
		sources: `Preise von [Google](https://aistudio.google.com/docs/pricing), [OpenAI](https://developers.openai.com/api/docs/pricing), [Mistral](https://docs.mistral.ai/models/voxtral-mini-transcribe-realtime-3-1) und [Alibaba Cloud](https://www.alibabacloud.com/help/en/model-studio/model-pricing), geprüft am ${checked('gemini')}. DeepL veröffentlicht seinen Preis für Sprache nicht; dieser stammt von Dritten und wurde am ${checked('deepl')} geprüft. Gemini und Qwen kosten mehr, je mehr es zu übersetzen gibt, daher eine Spanne. Preise ändern sich: Die App zeigt den, den sie kennt, und den Tag seiner Prüfung.`,
		more: '[Eine Cloud-Engine wählen und einen Schlüssel holen](cloud-engines.md)'
	},

	privacy: {
		title: 'Wohin Ihre Worte gehen',
		lead: 'Der Entwickler betreibt keinen Server, führt keine Konten und sammelt keine Statistiken. Dazwischen sitzt also niemand.',
		points: [
			{
				name: 'Auf Ihrem Computer',
				text: 'Mit Whisper und Cohere bleiben Ton und Aufnahmen auf Ihrem Computer. Sprache, die noch wartet, liegt in einer temporären Datei, die die App löscht.'
			},
			{
				name: 'Mit einem Cloud-Dienst',
				text: 'Der Ton geht direkt an den Anbieter, über Ihr eigenes Konto. Die App fragt vor der ersten Sitzung mit jedem und sagt, was er mit dem Ton tun darf.'
			},
			{
				name: 'Ihre Schlüssel',
				text: 'Sie liegen in der Windows-Anmeldeinformationsverwaltung, im macOS-Schlüsselbund oder im Schlüsselbund von Linux und gehen nur an den Anbieter, zu dem sie gehören.'
			},
			{
				name: 'Ihre Transkripte',
				text: 'Auf die Festplatte kommt nichts, solange Sie nicht exportieren und weder Verlauf noch Wiederherstellungskopie einschalten. Zoom erhält Text, niemals Ton, und nur während Sie teilen.'
			}
		],
		more: '[Die Datenschutzerklärung lesen](privacy.md), auf Englisch'
	},

	questions: {
		title: 'Vor der Installation',
		list: [
			{
				name: 'Läuft sie mit Teams, Google Meet oder Webex?',
				text: 'Ja. Sie untertitelt alles, was Ihr Computer abspielt, braucht also nichts vom Meeting und nimmt nicht daran teil. Zoom kann die Untertitel auch selbst anzeigen.'
			},
			{
				name: 'Muss das Publikum etwas installieren?',
				text: 'Nein. Es liest die Untertitel auf Ihrem Bildschirm oder auf der Leinwand. Teilen Sie in einem Anruf den ganzen Bildschirm und nicht ein Fenster, denn die Untertitel haben ihr eigenes.'
			},
			{
				name: 'Wie genau ist sie?',
				text: 'Das hängt von Stimme, Mikrofon, Sprache und Engine ab. Probieren Sie es vor dem Termin mit Ihren Vortragenden und in Ihrem Raum aus.'
			},
			{
				name: 'Läuft sie auf meinem Computer?',
				text: 'Sie braucht Windows 11, einen Mac mit Apple-Chip und macOS 15 oder ein 64-Bit-Linux auf Intel oder AMD. Für Windows 10, Intel-Macs und Telefone gibt es keine Version.'
			},
			{
				name: 'Wer macht sie?',
				text: '[Frédérick Madore](https://www.frederickmadore.com/), unter der MIT-Lizenz. Der [Quellcode](https://github.com/fmadore/Live-translation) steht auf GitHub, und dort können Sie auch [ein Problem melden](https://github.com/fmadore/Live-translation/issues).'
			}
		]
	},

	guides: {
		title: 'Anleitungen',
		lead: 'Schritt für Schritt, und was hilft, wenn etwas nicht klappt. Die Anleitungen sind auf Englisch.',
		all: 'Alle Anleitungen, mit einer kurzen Beschreibung',
		groups: {
			start: 'Erste Schritte',
			engines: 'Engines und Sprachen',
			screen: 'Auf dem Bildschirm',
			session: 'Während einer Sitzung',
			transcripts: 'Transkripte'
		},
		titles: {
			installing: 'Installieren und aktualisieren',
			'captioning-an-event': 'Eine Veranstaltung untertiteln',
			troubleshooting: 'Problembehandlung',
			'local-whisper': 'Offline-Untertitel',
			'cloud-engines': 'Cloud-Engines und Schlüssel',
			'qwen-livetranslate': 'Qwen einrichten',
			'language-coverage': 'Untertitelsprachen',
			'names-and-terms': 'Namen und Begriffe',
			'caption-layout': 'Anordnung der Untertitel',
			'zoom-captions': 'Untertitel in Zoom',
			accessibility: 'Barrierefreiheit',
			usability: 'Bedienung und Profile',
			'application-capture': 'Eine einzelne Anwendung erfassen',
			recordings: 'Eine Aufnahme transkribieren',
			'transcript-export': 'Ein Transkript exportieren',
			'transcript-history': 'Transkripte behalten'
		}
	},

	download: {
		title: 'Download',
		version: (version: string, date: string) =>
			`Version ${version}, ${date}. [Neuerungen](changelog.md), auf Englisch`,
		stores:
			'Der Microsoft Store und der Mac App Store aktualisieren die App von selbst. Sie prüfen jede Version zuerst, daher kommt eine neue dort einige Tage nach GitHub an.',
		windows: {
			name: 'Windows',
			needs: 'Windows 11, Intel, AMD oder ARM',
			store: 'Microsoft Store',
			file: 'Installationsprogramm von GitHub',
			notes: [
				'Im Terminal: `winget install 9PFB8LR3RR9X`',
				'Das Installationsprogramm ist für Intel und AMD. Es ist nicht signiert, daher [zeigt Windows eine Warnung](installing.md#the-installer-from-github).',
				'Offline-Untertitel brauchen einen Prozessor mit AVX2, das manchen älteren und günstigen Modellen fehlt.'
			]
		},
		mac: {
			name: 'macOS',
			needs: 'macOS 15 oder neuer, Apple-Chip',
			store: 'Mac App Store',
			file: 'Disk-Image von GitHub',
			notes: [
				'Mit Homebrew: `brew install --cask fmadore/tap/live-translation`',
				'macOS fragt beim ersten Mal nach dem Mikrofon und dem Systemaudio. Den Bildschirm nimmt die App nie auf.'
			]
		},
		linux: {
			name: 'Linux',
			needs: '64 Bit, Intel oder AMD, PulseAudio oder PipeWire',
			notes: [
				'Die Untertitel bleiben unter X11 vor Folien im Vollbild, ab der Version nach 2.7.0 [auch unter Wayland](installing.md#linux).',
				'Eine einzelne Anwendung lässt sich ab der Version nach 2.7.0 erfassen.'
			]
		},
		help: '[Installieren, Schritt für Schritt](installing.md) und [Problembehandlung](troubleshooting.md)'
	},

	footer: {
		label: 'Mehr',
		privacy: 'Datenschutzerklärung',
		changelog: 'Neuerungen',
		support: 'Hilfe',
		source: 'Quellcode',
		developers: 'Für Entwickler',
		credit:
			'Eine App von [Frédérick Madore](https://www.frederickmadore.com/). Kostenlos und quelloffen, unter der [MIT-Lizenz](https://github.com/fmadore/Live-translation/blob/main/LICENSE), samt [Lizenzen Dritter](https://github.com/fmadore/Live-translation/tree/main/src-tauri/resources/licenses) (das Windows-ARM64-Store-Paket enthält Qualcomm-QNN-Laufzeitbibliotheken unter der Qualcomm AI Stack License).',
		zoom: 'Zoom ist eine Marke von Zoom Communications, Inc.; Qualcomm, Snapdragon und Hexagon sind Marken von Qualcomm Incorporated. Keines von beiden ist an dieser App beteiligt.'
	}
});
