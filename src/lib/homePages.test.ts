// The public home page in its three languages, and the README.
//
// What they say in numbers is the app's: the rates and the day each was checked, the engines'
// models and how many languages each translates into. The app has all of them in its own tables
// (`providers.ts`, `languages.json`), and the pages fell behind them one at a time.
//
// The French and German pages are the English one in other words: the same parts, links and
// pictures in the same order. A change made to one alone fails here.

import { readFileSync } from 'node:fs';
import { posix } from 'node:path';
import { describe, expect, it } from 'vitest';
import { supportsLanguage, TARGET_LANGUAGES } from './languages';
import { PROVIDER_META } from './providers';
import type { Provider } from './types';

const read = (path: string) =>
	readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\s+/g, ' ');

const SITE = 'https://live-translation.frederickmadore.com/';
const PAGES = [
	{ path: 'docs/index.html', lang: 'en', locale: 'en-GB', name: 'English' },
	{ path: 'docs/fr/index.html', lang: 'fr', locale: 'fr-FR', name: 'Français' },
	{ path: 'docs/de/index.html', lang: 'de', locale: 'de-DE', name: 'Deutsch' }
];

/** Where `target` leads from the page at `path`, within `docs/`. */
const inDocs = (path: string, target: string) =>
	posix.relative('docs', posix.join(posix.dirname(path), target));

/** The engines with a price, in the order of the page's table. */
const ROWS: Provider[][] = [
	['gemini', 'gemini-transcribe'],
	['openai', 'openai-transcribe'],
	['deepl'],
	['qwen'],
	['mistral']
];
const TRANSLATORS = ['gemini', 'qwen', 'deepl', 'openai'] as const;

const languagesOf = (provider: Provider) =>
	TARGET_LANGUAGES.filter((code) => supportsLanguage(provider, code)).length;

describe.each(PAGES)('the home page $path', ({ path, locale }) => {
	const page = read(path);
	const table = [.../<table class="engines">.*?<\/table>/.exec(page)![0].matchAll(/<tr>.*?<\/tr>/g)]
		.map(([row]) => row)
		.filter((row) => row.includes('scope="row"'));
	const sources = [
		.../<div class="sources">.*?<\/div>/.exec(page)![0].matchAll(/<li>.*?<\/li>/g)
	].map(([item]) => item);

	it('gives each engine the rate the app shows', () => {
		const plain = (rate: string | null) => (rate ?? '').replace(/[$\s]/g, '').replace(/,/g, '.');
		const shown = table.map((row) =>
			[...row.matchAll(/<span class="rate">(.*?)<\/span>/g)].map(([, rate]) => plain(rate))
		);
		expect(shown).toEqual(
			ROWS.map((engines) => engines.map((id) => plain(PROVIDER_META[id].hourlyRate)))
		);
	});

	it('names the models the app asks for', () => {
		const models = [...page.matchAll(/<span class="model mono">(.*?)<\/span>/g)].map(([, model]) =>
			model.trim()
		);
		// DeepL gives its Voice API no model name.
		const asked = ROWS.flat().filter((id) => id !== 'deepl');
		expect(models).toEqual(asked.map((id) => PROVIDER_META[id].modelId));
	});

	it('says when each rate was checked, as the app does', () => {
		const day = new Intl.DateTimeFormat(locale, { dateStyle: 'long', timeZone: 'UTC' });
		const names = ['Gemini', 'OpenAI', 'DeepL', 'Qwen', 'Mistral'];
		ROWS.forEach((engines, row) => {
			const source = sources.find((item) => item.includes(`<li> ${names[row]}`));
			for (const id of engines) {
				const checked = PROVIDER_META[id].rateChecked!;
				expect(source, `${names[row]}: ${checked}`).toContain(day.format(new Date(checked)));
			}
		});
	});

	it('counts the languages each engine translates into', () => {
		const card = /<section id="features".*?<\/section>/.exec(page)![0];
		for (const id of TRANSLATORS) {
			const count = new RegExp(`(?<!\\d)${languagesOf(id)}(?!\\d)`);
			expect(card, id).toMatch(count);
			expect(table[ROWS.findIndex((engines) => engines.includes(id))], id).toMatch(count);
		}
	});
});

/** The page as a list of its tags, without what a translation changes: the words, and in an
 *  address the language and the way up to it. */
function skeleton({ path, lang }: (typeof PAGES)[number]): string[] {
	const body = /<body>.*<\/body>/.exec(read(path))![0];
	return [...body.matchAll(/<(\/?[a-z\d]+)([^>]*)>/g)].map(([, tag, attributes]) => {
		const kept = [...attributes.matchAll(/ ([a-z-]+)(?:="([^"]*)")?/g)]
			.filter(([, name]) => !/^(alt|aria-label|aria-current|data-label|lang|hreflang)$/.test(name))
			.map(([, name, value = '']) => {
				if (name === 'width' && attributes.includes('get.microsoft.com')) return name;
				if (name !== 'href' && name !== 'src') return `${name}=${value}`;
				if (value.startsWith('#')) return `${name}=${value}`;
				if (/^https:/.test(value))
					return `${name}=${value.replace(/\/(en-us|fr|de)%20|\/(en-us|fr-fr|de-de)$/, '/LANG')}`;
				const target = inDocs(path, value);
				const home = target === '' || /^(fr|de)$/.test(target);
				return `${name}=${home ? 'HOME' : target.replace(`/${lang}/`, '/LANG/')}`;
			});
		return [tag, ...kept].join(' ');
	});
}

describe('the home page in its three languages', () => {
	const [english, ...translations] = PAGES;

	it.each(translations)('has the same parts, links and pictures in $path', (page) => {
		expect(skeleton(english).length).toBeGreaterThan(500);
		expect(skeleton(page)).toEqual(skeleton(english));
	});

	it.each(PAGES)('leads from $path to the others, and says so to search engines', (page) => {
		const html = read(page.path);
		expect(html).toContain(`<html lang="${page.lang}">`);
		expect(html).toContain(
			`<link rel="canonical" href="${SITE}${page.lang === 'en' ? '' : `${page.lang}/`}" />`
		);
		const links = [
			.../<nav class="languages".*?<\/nav>/
				.exec(html)![0]
				.matchAll(/<a href="(.*?)"(.*?)>(.*?)<\/a>/g)
		];
		expect(
			links.map(([, target, attributes, name]) => ({
				path: posix.join('docs', inDocs(page.path, target), 'index.html'),
				lang: /\blang="(.*?)"/.exec(attributes)?.[1],
				name,
				current: attributes.includes('aria-current="page"')
			}))
		).toEqual(
			PAGES.map(({ path, lang, name }) => ({ path, lang, name, current: lang === page.lang }))
		);
		expect(
			[...html.matchAll(/<link rel="alternate" hreflang="(.*?)" href="(.*?)" \/>/g)].map(
				([, lang, href]) => [lang, href]
			)
		).toEqual([
			['en', SITE],
			['fr', `${SITE}fr/`],
			['de', `${SITE}de/`],
			['x-default', SITE]
		]);
	});

	// They are in English only.
	it.each(translations)('says that the guides linked from $path are in English', ({ path }) => {
		const pages = [...read(path).matchAll(/<a\b[^>]*href="\.\.\/[a-z-]+\.html"[^>]*>/g)];
		expect(pages.length).toBeGreaterThan(15);
		expect(pages.filter(([link]) => !link.includes('hreflang="en"'))).toEqual([]);
	});
});

describe('the README', () => {
	it('counts the languages each engine translates into', () => {
		const [gemini, qwen, deepl, openai] = TRANSLATORS.map(languagesOf);
		expect(read('README.md')).toContain(
			`Translate into ${gemini} languages with Gemini, ${qwen} with Qwen LiveTranslate, ` +
				`${deepl} with DeepL or ${openai} with OpenAI`
		);
	});
});
