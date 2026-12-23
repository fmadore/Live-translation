// What the README and the public home page say in numbers: the rates and the day each was checked,
// the engines' models and how many languages each translates into. The app has all of them in its
// own tables (`providers.ts`, `languages.json`), and the pages fell behind them one at a time.

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { supportsLanguage, TARGET_LANGUAGES } from './languages';
import { PROVIDER_META } from './providers';
import type { Provider } from './types';

const read = (path: string) =>
	readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\s+/g, ' ');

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

describe.each([{ path: 'docs/index.html', locale: 'en-GB' }])(
	'the home page $path',
	({ path, locale }) => {
		const page = read(path);
		const table = [
			.../<table class="engines">.*?<\/table>/.exec(page)![0].matchAll(/<tr>.*?<\/tr>/g)
		]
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
			const models = [...page.matchAll(/<span class="model mono">(.*?)<\/span>/g)].map(
				([, model]) => model.trim()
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
	}
);

describe('the README', () => {
	it('counts the languages each engine translates into', () => {
		const [gemini, qwen, deepl, openai] = TRANSLATORS.map(languagesOf);
		expect(read('README.md')).toContain(
			`Translate into ${gemini} languages with Gemini, ${qwen} with Qwen LiveTranslate, ` +
				`${deepl} with DeepL or ${openai} with OpenAI`
		);
	});
});
