// What the site says in numbers is the app's, read from the app's own tables: the rates and the
// day each was checked, the models, and the languages each engine translates into. A page that
// repeated them by hand fell behind one number at a time.

import { displayLanguageName, supportsLanguage, TARGET_LANGUAGES } from '../src/lib/languages';
import { PROVIDER_META } from '../src/lib/providers';
import type { Provider } from '../src/lib/types';
import type { Lang } from './config';

const LOCALE: Record<Lang, string> = { en: 'en-GB', fr: 'fr-FR', de: 'de-DE' };

/** The engines that translate, in the order of the columns of the language table. */
export const TRANSLATORS = ['gemini', 'qwen', 'deepl', 'openai'] as const;
export type Translator = (typeof TRANSLATORS)[number];

const languagesOf = (id: Provider) => TARGET_LANGUAGES.filter((code) => supportsLanguage(id, code));

/** A rate as the app shows it, `$1.25–2.21`, written the way the language writes money. */
function money(rate: string, lang: Lang): string {
	if (lang === 'en') return rate;
	return `${rate.replace('$', '').replace(/\./g, ',')}\u00a0$`;
}

export function day(date: string, lang: Lang): string {
	return new Intl.DateTimeFormat(LOCALE[lang], { dateStyle: 'long', timeZone: 'UTC' }).format(
		new Date(date)
	);
}

export function facts(lang: Lang) {
	const count = Object.fromEntries(TRANSLATORS.map((id) => [id, languagesOf(id).length])) as Record<
		Translator,
		number
	>;
	const languages = TARGET_LANGUAGES.map((code) => ({
		code: code as string,
		name: displayLanguageName(code, lang),
		engines: TRANSLATORS.filter((id) => supportsLanguage(id, code))
	}))
		.filter(({ engines }) => engines.length > 0)
		.sort((a, b) => a.name.localeCompare(b.name, lang));

	return {
		/** How many languages each engine translates into. */
		count,
		/** Every caption language that some engine translates into, by name, and which do. There are
		 *  more than any one engine has: some have variants, such as British English. */
		languages,
		rate(id: Provider): string {
			const rate = PROVIDER_META[id].hourlyRate;
			if (!rate) throw new Error(`${id} has no rate`);
			return money(rate, lang);
		},
		model: (id: Provider): string => PROVIDER_META[id].modelId,
		keyUrl(id: Provider): string {
			const url = PROVIDER_META[id].keyUrl;
			if (!url) throw new Error(`${id} needs no key`);
			return url;
		},
		priceUrl: (id: Provider): string | null => PROVIDER_META[id].priceUrl,
		/** The day the rate was last compared with the provider's page. */
		checked(id: Provider): string {
			const date = PROVIDER_META[id].rateChecked;
			if (!date) throw new Error(`${id} has no rate to check`);
			return day(date, lang);
		}
	};
}

export type Facts = ReturnType<typeof facts>;
