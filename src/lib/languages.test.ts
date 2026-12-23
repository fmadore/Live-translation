import { get } from 'svelte/store';
import { languageFavourites } from './stores';
import { LANGUAGE_FAVOURITES_KEY } from './languages';
import { describe, expect, it, vi, afterEach } from 'vitest';
import {
	captionDirection,
	displayLanguageName,
	displayNames,
	captionLanguageError,
	languageRows,
	languageName,
	loadLanguageFavourites,
	nextFavourite,
	supportsLanguage,
	TARGET_LANGUAGES,
	unsupportedCaptionLanguage
} from './languages';
import { en } from './i18n/en';
import { DEFAULT_START_OPTIONS, normalizeStartOptions, loadStartOptions } from './startOptions';

afterEach(() => vi.unstubAllGlobals());

// That the generated Rust and TypeScript match `languages.json` is `npm run check:languages`,
// run by `npm run verify` and by CI before the tests: spawning Node and Prettier from here took
// over a second and once ran past the 5 s timeout under the full parallel run.
it('offers each engine the languages of the provider catalog', () => {
	expect(languageRows('gemini', [], '', 'en')).toHaveLength(78);
	expect(languageRows('openai', [], '', 'en')).toHaveLength(13);
	expect(languageRows('deepl', [], '', 'en')).toHaveLength(48);
	expect(languageRows('qwen', [], '', 'en')).toHaveLength(60);
	expect(languageRows('ondevice', [], '', 'en').map((r) => r.code)).toEqual(['en', 'fr']);
	expect(languageRows('whisper-translate', [], '', 'en').map((r) => r.code)).toEqual(['en']);
});

// Whisper's translate task writes English only. Another caption language is refused the way
// any engine refuses one it cannot write, and a second language saved for a cloud engine
// waits, unused, rather than blocking the start.
it('lets Whisper translate into English only, and says so for any other caption language', () => {
	const run = {
		mode: 'translate',
		provider: 'whisper-translate',
		targetLanguage: 'en',
		secondTargetLanguage: null
	} as const;
	expect(captionLanguageError(run, en, 'en')).toBe('');
	expect(captionLanguageError({ ...run, targetLanguage: 'fr' }, en, 'en')).toBe(
		'Whisper does not support French — choose another language.'
	);
	expect(unsupportedCaptionLanguage({ ...run, secondTargetLanguage: 'de' })).toBeUndefined();
	// Nothing to flip to: only one of the two favourites can be written.
	expect(nextFavourite('en', ['en', 'fr'], 'whisper-translate')).toBeUndefined();
});

describe('type-ahead search', () => {
	for (const query of ['fre', 'fr', 'franc', 'français', 'FRANCAIS', 'franç']) {
		it(`finds French first for ${query}`, () => {
			expect(languageRows('gemini', ['en', 'fr'], query, 'en')[0]?.code).toBe('fr');
		});
	}
	it('ranks prefixes above substrings and matches localized names, endonyms and tags', () => {
		expect(languageRows('gemini', ['en', 'fr'], 'it', 'en')[0]?.code).toBe('it');
		expect(languageRows('gemini', [], 'espanol', 'en')[0]?.code).toBe('es');
		expect(languageRows('gemini', [], 'allemand', 'fr')[0]?.code).toBe('de');
		expect(languageRows('gemini', [], '日本語', 'fr')[0]?.code).toBe('ja');
		expect(languageRows('gemini', [], 'pt-BR', 'de')[0]?.code).toBe('pt-BR');
		expect(languageRows('gemini', [], 'nb', 'en')[0]?.code).toBe('no');
		expect(languageRows('gemini', [], 'sw', 'fr')[0]?.code).toBe('sw');
	});
});

// Review E3: the picker built a new `Intl.DisplayNames` for every row on every keystroke.
it('names languages through one DisplayNames per locale, and from the catalog without one', () => {
	expect(displayNames('fr')).toBe(displayNames('fr'));
	expect(displayNames('fr')).not.toBe(displayNames('de'));
	expect(displayNames('fr', 'none')).not.toBe(displayNames('fr'));
	expect(displayNames('fr', 'none')?.of('zz')).toBeUndefined();
	expect(languageName('ja', 'fr')).toBe('japonais');
	// A tag the runtime refuses has no names of its own; the catalog's English stands in.
	expect(displayNames('not a locale')).toBeNull();
	expect(languageName('ja', 'not a locale')).toBe('Japanese');
});

it('seeds, restores, deduplicates and validates independent favourites, including an empty preference', () => {
	expect(loadLanguageFavourites(null)).toEqual(['en', 'fr']);
	expect(loadLanguageFavourites('["sw","ja","sw","bogus"]')).toEqual(['sw', 'ja']);
	expect(loadLanguageFavourites('[]')).toEqual([]);
	expect(loadLanguageFavourites('{')).toEqual(['en', 'fr']);
	// Through `persisted.ts`: storage that refuses access is the default pair, not a throw.
	vi.stubGlobal('localStorage', {
		getItem: () => {
			throw new Error('blocked');
		}
	});
	try {
		expect(loadLanguageFavourites()).toEqual(['en', 'fr']);
	} finally {
		vi.unstubAllGlobals();
	}
	expect(languageRows('openai', ['sw', 'ja'], '', 'en').slice(0, 2)).toMatchObject([
		{ code: 'sw', favourite: true, supported: false },
		{ code: 'ja', supported: true }
	]);
});

it('a search also finds languages the engine does not offer, disabled and ranked last', () => {
	// The unfiltered list stays the engine's own languages.
	expect(languageRows('deepl', [], '', 'en').some((r) => r.code === 'zu')).toBe(false);
	expect(languageRows('deepl', [], 'zul', 'en')).toMatchObject([
		{ code: 'zu', supported: false, favourite: false }
	]);
	// Italian, a supported substring match, leads Tamil, an unsupported exact one.
	const rows = languageRows('openai', [], 'ta', 'en');
	expect(rows[0]?.supported).toBe(true);
	expect(rows.find((r) => r.code === 'ta')).toMatchObject({ supported: false, rank: 0 });
	expect(rows.findIndex((r) => !r.supported)).toBeGreaterThan(
		rows.findLastIndex((r) => r.supported)
	);
});

it('keeps valid unsupported selections, restores every target, and rejects corrupt persisted values', () => {
	for (const code of TARGET_LANGUAGES) {
		vi.stubGlobal('localStorage', {
			getItem: () => JSON.stringify({ ...DEFAULT_START_OPTIONS, targetLanguage: code })
		});
		expect(loadStartOptions().targetLanguage).toBe(code);
	}
	vi.stubGlobal('localStorage', { getItem: () => '{"targetLanguage":"not-a-language"}' });
	expect(loadStartOptions().targetLanguage).toBe('en');
	const switched = normalizeStartOptions({
		...DEFAULT_START_OPTIONS,
		mode: 'translate',
		provider: 'openai',
		targetLanguage: 'sw'
	});
	expect(switched.targetLanguage).toBe('sw');
	expect(supportsLanguage(switched.provider, switched.targetLanguage)).toBe(false);
	expect(supportsLanguage('ondevice', 'de')).toBe(false);
	expect(supportsLanguage('mistral', 'sw')).toBe(true);
	expect(supportsLanguage('deepl', 'pt-BR')).toBe(true);
	expect(supportsLanguage('deepl', 'sw')).toBe(false);
});

it('finds the caption language an engine cannot write, the second one included', () => {
	const run = {
		mode: 'translate',
		provider: 'openai',
		targetLanguage: 'en',
		secondTargetLanguage: null
	} as const;
	expect(unsupportedCaptionLanguage(run)).toBeUndefined();
	expect(unsupportedCaptionLanguage({ ...run, targetLanguage: 'sw' })).toBe('sw');
	// Kept in the saved setup across an engine change, so it can be the one that fails.
	expect(unsupportedCaptionLanguage({ ...run, secondTargetLanguage: 'sw' })).toBe('sw');
	expect(
		unsupportedCaptionLanguage({ ...run, provider: 'gemini', secondTargetLanguage: 'sw' })
	).toBeUndefined();
	// Subtitles have no second language, so a stale one there is not a reason to refuse.
	expect(
		unsupportedCaptionLanguage({ ...run, mode: 'transcribe', secondTargetLanguage: 'sw' })
	).toBeUndefined();

	expect(captionLanguageError(run, en, 'en')).toBe('');
	expect(captionLanguageError({ ...run, secondTargetLanguage: 'sw' }, en, 'en')).toBe(
		en.language.unsupported(en.engine.openai, 'Swahili')
	);
});

it('swaps only the first two supported pins, including from outside the pair', () => {
	expect(nextFavourite('en', ['en', 'fr', 'de'], 'openai')).toBe('fr');
	expect(nextFavourite('de', ['ja', 'fr', 'de'], 'openai')).toBe('ja');
	expect(nextFavourite('ja', ['ja', 'fr'], 'openai')).toBe('fr');
	expect(nextFavourite('fr', ['sw', 'fr'], 'openai')).toBeUndefined();
	expect(nextFavourite('en', ['fr'], 'gemini')).toBeUndefined();
});

it('falls back to the catalog when Intl is unavailable or returns the code', () => {
	// Locales no other test has asked for: each is named through its own cached DisplayNames.
	vi.stubGlobal('Intl', {
		DisplayNames: class {
			of(code: string) {
				return code;
			}
		}
	});
	expect(languageName('ja', 'en-AU')).toBe('Japanese');
	vi.stubGlobal('Intl', {});
	expect(languageName('pt-BR', 'fr-CH')).toBe('Portuguese (Brazil)');
});

it('names a reported language, and shows the code of one it cannot name', () => {
	expect(displayLanguageName('de', 'en')).toBe('German');
	// Not well formed: `Intl.DisplayNames` throws on each.
	for (const code of ['', 'a', 'not a tag', 'en_'])
		expect(displayLanguageName(code, 'en')).toBe(code);
});

it('uses RTL for Arabic-script and Hebrew captions, and auto for detected languages', () => {
	for (const code of ['ar', 'he', 'iw', 'fa', 'ur', 'sd', 'ps', 'yi', 'AR', 'ar-EG', 'he_IL'])
		expect(captionDirection(code)).toBe('rtl');
	expect(captionDirection('ja')).toBe('ltr');
	expect(captionDirection()).toBe('auto');
});

it('writes favourites separately and restores their pin order after reload', () => {
	const values = new Map<string, string>();
	const storage = {
		getItem: (key: string) => values.get(key) ?? null,
		setItem: (key: string, value: string) => {
			values.set(key, value);
		}
	};
	vi.stubGlobal('localStorage', storage);
	const previous = get(languageFavourites);
	try {
		languageFavourites.set(['ja', 'sw', 'fr']);
		expect(values.has(LANGUAGE_FAVOURITES_KEY)).toBe(true);
		expect(loadLanguageFavourites()).toEqual(['ja', 'sw', 'fr']);
		languageFavourites.set(['ja', 'fr']);
		expect(loadLanguageFavourites()).toEqual(['ja', 'fr']);
		expect(values.has('session.options')).toBe(false);
	} finally {
		languageFavourites.set(previous);
	}
});

it('offers DeepL’s regional variants beside the language they belong to', () => {
	const found = (query: string) =>
		languageRows('deepl', [], query, 'en')
			.filter((row) => row.supported)
			.map((row) => row.code);
	expect(found('french')).toEqual(['fr', 'fr-CA']);
	expect(found('spanish')).toEqual(['es', 'es-419']);
	expect(found('english')).toEqual(['en', 'en-GB']);
	// No other engine tells them apart.
	for (const provider of ['gemini', 'openai', 'qwen'] as const)
		for (const code of ['en-GB', 'fr-CA', 'es-419'] as const)
			expect(supportsLanguage(provider, code)).toBe(false);
});
