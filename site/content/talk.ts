// The talk on the slide at the top of the home page, and on the picture that comes with a shared
// link: a neutral one on community gardens, as in the app's Store screenshots. Each page shows it
// spoken in a language that is not the page's own.

import type { Lang } from '../config';

interface Talk {
	title: string;
	subtitle: string;
	captions: string[];
}

export const TALK: Record<Lang, Talk> = {
	en: {
		title: 'Community gardens',
		subtitle: 'What changes when neighbours grow food together',
		captions: [
			'In five years, our neighbourhood has turned three vacant lots into vegetable gardens.',
			'Every Saturday morning, volunteers water the beds and share the harvest.',
			'This spring we would like to add a rainwater tank and a small greenhouse.'
		]
	},
	fr: {
		title: 'Jardins partagés',
		subtitle: 'Ce qui change quand un quartier cultive ensemble',
		captions: [
			'En cinq ans, notre quartier a transformé trois terrains vagues en potagers.',
			'Chaque samedi matin, les bénévoles arrosent et partagent la récolte.',
			'Ce printemps, nous aimerions ajouter une cuve d’eau de pluie et une petite serre.'
		]
	},
	de: {
		title: 'Gemeinschaftsgärten',
		subtitle: 'Was sich ändert, wenn ein Viertel gemeinsam gärtnert',
		captions: [
			'In fünf Jahren hat unser Viertel drei Brachflächen in Gemüsebeete verwandelt.',
			'Jeden Samstagmorgen gießen Freiwillige die Beete und teilen die Ernte.',
			'In diesem Frühjahr möchten wir eine Regentonne und ein kleines Gewächshaus ergänzen.'
		]
	}
};

/** The language spoken, and the two that its captions are in. */
export const SHOWN: Record<Lang, { spoken: Lang; captions: [Lang, Lang] }> = {
	en: { spoken: 'fr', captions: ['en', 'de'] },
	fr: { spoken: 'en', captions: ['fr', 'de'] },
	de: { spoken: 'fr', captions: ['de', 'en'] }
};
