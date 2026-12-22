// What the Store screenshots say, in each listing language: a neutral talk on community
// gardens. Nothing in it is a real meeting, key, account or person.

import type { Locale } from '../style/operator';

interface Content {
	/** The talk as this language's captions, and as the two languages of the bilingual shot. */
	talk: string[];
	/** The second caption language of the bilingual shots, and the talk in it. */
	second: { code: Locale; talk: string[] };
	/** The language spoken in the translated shots, and the talk in it. */
	spoken: { code: Locale; talk: string[] };
	question: { spoken: string; caption: string };
	answer: { spoken: string; caption: string };
	marker: string;
	/** A word of the talk, for Find. */
	find: string;
	notice: string;
	positions: [string, string];
	sessions: [string, string, string];
	/** The slide under the overlay, and the captions over it. */
	slide: {
		title: string;
		subtitle: string;
		points: [string, string, string];
		captions: [string, string];
	};
}

const EN = [
	'Good evening, everyone. Thank you for coming tonight to talk about community gardens.',
	'Over the past five years, our neighbourhood has turned three vacant lots into shared vegetable plots.',
	'Volunteers meet every Saturday morning to water the beds and share the harvest with the food bank.',
	'This spring we plan to add a rainwater tank and a small greenhouse so seedlings can start earlier.'
];
const FR = [
	'Bonsoir à toutes et à tous. Merci d’être venus ce soir pour parler des jardins partagés.',
	'Depuis cinq ans, notre quartier a transformé trois terrains vagues en potagers collectifs.',
	'Les bénévoles se retrouvent chaque samedi matin pour arroser et partager la récolte avec la banque alimentaire.',
	'Ce printemps, nous souhaitons ajouter une cuve d’eau de pluie et une petite serre pour démarrer les semis plus tôt.'
];
const DE = [
	'Guten Abend allerseits. Vielen Dank, dass Sie heute Abend gekommen sind, um über Gemeinschaftsgärten zu sprechen.',
	'In den letzten fünf Jahren hat unser Viertel drei brachliegende Grundstücke in gemeinsame Gemüsebeete verwandelt.',
	'Die Freiwilligen treffen sich jeden Samstagmorgen zum Gießen und teilen die Ernte mit der Tafel.',
	'In diesem Frühjahr möchten wir eine Regentonne und ein kleines Gewächshaus ergänzen, damit die Setzlinge früher starten.'
];

const QUESTION = {
	en: 'How can a new family get a plot?',
	fr: 'Comment une nouvelle famille peut-elle obtenir une parcelle ?',
	de: 'Wie bekommt eine neue Familie ein Beet?'
};
const ANSWER = {
	en: 'Come by on a Saturday: we keep a waiting list, and two plots open up each spring.',
	fr: 'Passez un samedi : nous tenons une liste d’attente, et deux parcelles se libèrent chaque printemps.',
	de: 'Kommen Sie an einem Samstag vorbei: Wir führen eine Warteliste, und jedes Frühjahr werden zwei Beete frei.'
};

export const CONTENT: Record<Locale, Content> = {
	en: {
		talk: EN,
		second: { code: 'de', talk: DE },
		spoken: { code: 'fr', talk: FR },
		question: { spoken: QUESTION.fr, caption: QUESTION.en },
		answer: { spoken: ANSWER.fr, caption: ANSWER.en },
		marker: 'Q&A — Questions from the room',
		find: 'harvest',
		notice: 'Short break — back in 5 minutes',
		positions: ['Projector bottom', 'Laptop top'],
		sessions: [
			'Community gardens — Annual seminar',
			'Opening keynote — Digital Humanities',
			'Urban mobility — Regional roundtable'
		],
		slide: {
			title: 'Community gardens',
			subtitle: 'What changes when neighbours grow food together',
			points: [
				'Three empty lots, now shared vegetable gardens',
				'Volunteers meet every Saturday morning',
				'Part of the harvest goes to the local food bank'
			],
			captions: [
				'Over the past five years, our neighbourhood has turned three empty lots into shared vegetable gardens.',
				'Volunteers meet every Saturday morning to water the beds and share the harvest.'
			]
		}
	},
	fr: {
		talk: FR,
		second: { code: 'de', talk: DE },
		spoken: { code: 'en', talk: EN },
		question: { spoken: QUESTION.en, caption: QUESTION.fr },
		answer: { spoken: ANSWER.en, caption: ANSWER.fr },
		marker: 'Questions — Échange avec la salle',
		find: 'récolte',
		notice: 'Courte pause — retour dans 5 minutes',
		positions: ['Projecteur bas', 'Portable haut'],
		sessions: [
			'Jardins partagés — Séminaire annuel',
			'Conférence inaugurale — Humanités numériques',
			'Mobilité urbaine — Table ronde régionale'
		],
		slide: {
			title: 'Jardins partagés',
			subtitle: 'Ce qui change quand un quartier cultive ensemble',
			points: [
				'Trois terrains vagues devenus potagers collectifs',
				'Rencontres des bénévoles chaque samedi matin',
				'Une part de la récolte offerte à la banque alimentaire'
			],
			captions: [
				'Depuis cinq ans, notre quartier a transformé trois terrains vagues en potagers collectifs.',
				'Chaque samedi matin, les bénévoles arrosent et partagent la récolte.'
			]
		}
	},
	de: {
		talk: DE,
		second: { code: 'en', talk: EN },
		spoken: { code: 'fr', talk: FR },
		question: { spoken: QUESTION.fr, caption: QUESTION.de },
		answer: { spoken: ANSWER.fr, caption: ANSWER.de },
		marker: 'Fragerunde — Fragen aus dem Publikum',
		find: 'Ernte',
		notice: 'Kurze Pause — in 5 Minuten zurück',
		positions: ['Beamer unten', 'Laptop oben'],
		sessions: [
			'Gemeinschaftsgärten — Jahresseminar',
			'Eröffnungsvortrag — Digital Humanities',
			'Mobilität in der Stadt — Regionales Forum'
		],
		slide: {
			title: 'Gemeinschaftsgärten',
			subtitle: 'Was sich verändert, wenn Nachbarn gemeinsam anbauen',
			points: [
				'Drei Brachflächen wurden zu gemeinsamen Gemüsebeeten',
				'Freiwillige treffen sich jeden Samstagmorgen',
				'Ein Teil der Ernte geht an die örtliche Tafel'
			],
			captions: [
				'In fünf Jahren hat unser Viertel drei Brachflächen in Gemüsebeete verwandelt.',
				'Jeden Samstagmorgen gießen Freiwillige die Beete und teilen die Ernte mit der Tafel.'
			]
		}
	}
};
