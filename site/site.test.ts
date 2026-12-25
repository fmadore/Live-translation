// The whole site as it is published, page by page: that its links lead somewhere, that it says
// what the app says, that it loads nothing from anyone else, and what it tells search engines.

import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { supportsLanguage, TARGET_LANGUAGES } from '../src/lib/languages';
import { PROVIDER_META, spokenLanguagesOf } from '../src/lib/providers';
import type { Provider, WhisperModelId } from '../src/lib/types';
import { homeOf, LANGS, ORIGIN, type Lang } from './config';
import { en } from './content/en';
import { facts, TRANSLATORS } from './facts';
import { GUIDES } from './guides';
import { home } from './home';
import { headingId } from './markdown';
import { changelog } from './pages';
import { isOut, latestRelease, readRelease } from './release';
import { render } from './render';

const LATEST = readRelease({
	tag_name: 'v2.6.0',
	published_at: '2026-12-22T09:14:00Z',
	assets: [
		'Live.Translation_2.6.0_x64-setup.exe',
		'Live.Translation_2.6.0_x64.msix',
		'Live.Translation_2.6.0_x64_en-US.msi',
		'Live.Translation_2.6.0_aarch64.dmg',
		'Live.Translation_2.6.0_amd64.deb',
		'Live.Translation_2.6.0_x86_64.rpm',
		'Live.Translation_2.6.0_amd64.AppImage'
	].map((name) => ({ name, size: 60_000_000, browser_download_url: `https://github.com/${name}` }))
});

const site = render(LATEST);
const root = (path: string) => readFileSync(join(import.meta.dirname, '..', path), 'utf8');

interface Page {
	path: string;
	html: string;
	ids: Set<string>;
}

/** Every page by its address, `/` and `/installing.html`. */
const all = new Map<string, Page>(
	[...site].flatMap(([file, content]) => {
		if (!file.endsWith('.html')) return [];
		const path = `/${file}`.replace(/\/index\.html$/, '/');
		const html = String(content);
		const ids = [...html.matchAll(/\bid="([^"]+)"/g)].map(([, id]) => id);
		return [[path, { path, html, ids: new Set(ids) }]];
	})
);
/** The old addresses that only send people on. */
const isRedirect = ({ html }: Page) => html.includes('http-equiv="refresh"');
const pages = [...all.values()].filter((page) => !isRedirect(page));
const listed = pages.filter(({ html }) => !html.includes('content="noindex"'));

const decode = (text: string) =>
	text
		.replace(/&quot;/g, '"')
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&amp;/g, '&');
const attributes = (html: string, name: string) =>
	[...html.matchAll(new RegExp(`\\s${name}="([^"]*)"`, 'g'))].map(([, value]) => decode(value));
const only = (html: string, pattern: RegExp) => {
	const found = [...html.matchAll(new RegExp(pattern, 'g'))];
	expect(found, String(pattern)).toHaveLength(1);
	return decode(found[0][1]);
};

/** What is wrong with an address on the site, if anything is. */
function lost(from: string, target: string): string | null {
	const { pathname, hash } = new URL(target, ORIGIN + from);
	const page = all.get(pathname);
	if (!page) return site.has(pathname.slice(1)) ? null : `${from}: ${target} is not a page`;
	// A page that sends people on names the place there itself.
	if (!hash || isRedirect(page) || page.ids.has(decodeURIComponent(hash.slice(1)))) return null;
	return `${from}: ${target} is not on that page`;
}
const isOurs = (from: string, target: string) => new URL(target, ORIGIN + from).origin === ORIGIN;

describe('every page', () => {
	it('is there: the home page three times, the guides and the pages beside them', () => {
		expect(pages.map(({ path }) => path).sort()).toEqual(
			[
				...LANGS.map(homeOf),
				...GUIDES.map(({ page }) => `/${page}.html`),
				'/404.html',
				'/changelog.html',
				'/guides.html',
				'/privacy.html'
			].sort()
		);
	});

	it('links to pages and headings that exist', () => {
		const problems = pages.flatMap(({ path, html }) =>
			attributes(html, 'href')
				.filter((target) => isOurs(path, target))
				.map((target) => lost(path, target))
				.filter(Boolean)
		);
		expect(problems).toEqual([]);
	});

	// The page's policy would block it, and docs/privacy.md says that the site does not.
	// For someone who hears the links one after the other, and for a search engine.
	it('has no link that only says “more” or “here”', () => {
		const vague = pages.flatMap(({ path, html }) =>
			[...html.matchAll(/<a\b[^>]*>([\s\S]*?)<\/a>/g)]
				.map(([, inside]) => inside.replace(/<[^>]+>/g, '').trim())
				.filter((text) => /^(more|here|this|start|above|below|read more|learn more)$/i.test(text))
				.map((text) => `${path}: ${text}`)
		);
		expect(vague).toEqual([]);
	});

	it('loads nothing from anyone else', () => {
		const loaded = pages.flatMap(({ path, html }) =>
			[
				...attributes(html, 'src'),
				...attributes(html, 'srcset'),
				...[...html.matchAll(/<link rel="(?:stylesheet|preload|icon)"[^>]*>/g)].flatMap(([link]) =>
					attributes(link, 'href')
				),
				...[...html.matchAll(/<link\s+rel="preload"[^>]*>/g)].flatMap(([link]) =>
					attributes(link, 'href')
				)
			].map((target) => ({ path, target }))
		);
		expect(loaded.length).toBeGreaterThan(100);
		expect(loaded.filter(({ path, target }) => !isOurs(path, target))).toEqual([]);
		expect(loaded.map(({ path, target }) => lost(path, target)).filter(Boolean)).toEqual([]);
		for (const style of ['base', 'home', 'guide'])
			expect(String(site.get(`assets/${style}.css`))).not.toMatch(/url\(\s*['"]?(?:https?:)?\/\//);
	});

	// What the policy forbids does nothing on the page, without a word to whoever wrote it.
	it('has no style or script of its own', () => {
		for (const { path, html } of pages) {
			expect(html, path).not.toMatch(/\sstyle="|\son[a-z]+="|<style/);
			const scripts = [...html.matchAll(/<script\b([^>]*)>/g)].map(([, given]) => given.trim());
			expect(
				scripts.filter(
					(given) => !/^src="\/assets\/site\.js|^type="application\/ld\+json"$/.test(given)
				),
				path
			).toEqual([]);
		}
	});

	it('describes its pictures and keeps their place', () => {
		const pictures = pages.flatMap(({ html }) =>
			[...html.matchAll(/<img\b[^>]*>/g)].map(([picture]) => picture)
		);
		expect(pictures.length).toBeGreaterThan(30);
		const wrong = pictures.filter(
			(picture) =>
				!/\balt="[^"]{20,}"/.test(picture) ||
				!/\bwidth="\d+"/.test(picture) ||
				!/\bheight="\d+"/.test(picture) ||
				!/\bsrc="[^"]+\.webp[?"]/.test(picture)
		);
		expect(wrong).toEqual([]);
	});

	it('has one title and no gap between the levels of its headings', () => {
		for (const { path, html } of pages) {
			const levels = [...html.replace(/<nav\b[\s\S]*?<\/nav>/g, '').matchAll(/<h([1-6])\b/g)].map(
				([, level]) => Number(level)
			);
			expect(
				levels.filter((level) => level === 1),
				path
			).toHaveLength(1);
			expect(levels[0], path).toBe(1);
			expect(
				levels.filter((level, i) => i > 0 && level > levels[i - 1] + 1),
				path
			).toEqual([]);
		}
	});

	it('gives each of its ids to one thing', () => {
		for (const { path, html, ids } of pages)
			expect(attributes(html, 'id').length, path).toBe(ids.size);
	});

	// The Mac App Store build hides the support link (App Review Guideline 3.1.1, see
	// src-tauri/src/support.rs), and the Stores link to this site, so it must not become a way
	// round that.
	it('carries no tip or payment link', () => {
		const links = pages.flatMap(({ path, html }) =>
			attributes(html, 'href').map((target) => ({ path, target }))
		);
		expect(
			links.filter(({ target }) =>
				/buymeacoffee|ko-fi|paypal|patreon|github\.com\/sponsors/i.test(target)
			)
		).toEqual([
			// Where the privacy policy says what that site does with what people give it.
			{ path: '/privacy.html', target: 'https://buymeacoffee.com/privacy-policy' }
		]);
	});
});

describe('what the site tells search engines', () => {
	const title = ({ html }: Page) => only(html, /<title>([^<]*)<\/title>/);
	const description = ({ html }: Page) => only(html, /<meta name="description" content="([^"]*)"/);

	it('names and describes each page in words of its own, at a length that is shown', () => {
		expect(new Set(listed.map(title)).size).toBe(listed.length);
		expect(new Set(listed.map(description)).size).toBe(listed.length);
		for (const page of listed) {
			// Google shows some 60 characters. The name of the app comes last, and may be cut off.
			expect(title(page).split(' · ')[0].length, page.path).toBeLessThanOrEqual(60);
			expect(title(page), page.path).toContain('Live Translation');
			expect(description(page).length, page.path).toBeGreaterThan(100);
			expect(description(page).length, page.path).toBeLessThanOrEqual(160);
		}
	});

	it('gives each page its address, and lists those in the sitemap', () => {
		for (const { path, html } of listed)
			expect(only(html, /<link rel="canonical" href="([^"]*)"/)).toBe(ORIGIN + path);
		const map = [...String(site.get('sitemap.xml')).matchAll(/<loc>([^<]+)<\/loc>/g)].map(
			([, url]) => url
		);
		expect(map.sort()).toEqual(listed.map(({ path }) => ORIGIN + path).sort());
		expect(pages.filter((page) => !listed.includes(page)).map(({ path }) => path)).toEqual([
			'/404.html'
		]);
		expect(String(site.get('robots.txt'))).toContain(`Sitemap: ${ORIGIN}/sitemap.xml`);
		// A page a crawler may not fetch is a page whose tag it never sees.
		expect(String(site.get('robots.txt'))).not.toMatch(/^Disallow:/m);
	});

	it('lists every guide for language models too', () => {
		const index = String(site.get('llms.txt'));
		expect(index).toMatch(/^# Live Translation & Subtitles\n\n> /);
		const links = [...index.matchAll(/\]\(([^)]+)\)/g)].map(([, url]) => url);
		for (const { page } of GUIDES) expect(links).toContain(`${ORIGIN}/${page}.html`);
		expect(
			links.filter((url) => url.startsWith(ORIGIN) && lost('/', url.slice(ORIGIN.length)))
		).toEqual([]);
	});

	it('ties the three home pages together', () => {
		for (const lang of LANGS) {
			const { html } = all.get(homeOf(lang))!;
			expect(html).toContain(`<html lang="${lang}">`);
			const links = html.matchAll(/<link rel="alternate" hreflang="(.*?)" href="(.*?)" \/>/g);
			expect([...links].map(([, to, href]) => [to, href])).toEqual([
				...LANGS.map((to) => [to, ORIGIN + homeOf(to)]),
				['x-default', `${ORIGIN}/`]
			]);
		}
	});

	it('gives structured data that can be read and names no one but the author', () => {
		for (const { path, html } of listed) {
			const data = /<script type="application\/ld\+json">([\s\S]*?)<\/script>/.exec(html);
			expect(data, path).not.toBeNull();
			const { '@graph': graph } = JSON.parse(data![1]) as { '@graph': Record<string, unknown>[] };
			expect(graph.length, path).toBeGreaterThan(0);
			// A rating or a review that nobody gave.
			expect(JSON.stringify(graph)).not.toMatch(/aggregateRating|"review"/);
		}
	});

	it.each(['', '-fr', '-de'])('has a picture for shared links, of the size it says%s', (lang) => {
		const card = site.get(`assets/social-card${lang}.jpg`) as Buffer;
		// The frame header of a JPEG: its marker, two bytes of length, one of depth, then the size.
		let at = 2;
		while (![0xc0, 0xc2].includes(card[at + 1])) at += 2 + card.readUInt16BE(at + 2);
		expect([card.readUInt16BE(at + 7), card.readUInt16BE(at + 5)]).toEqual([1200, 630]);
		// Some services drop a picture over 300 KB.
		expect(card.length).toBeLessThan(300_000);
	});
});

describe('the addresses that others use', () => {
	/** The site's addresses in a file, without the punctuation that ends a sentence. */
	const addresses = (text: string) =>
		[...text.matchAll(/https:\/\/live-translation\.frederickmadore\.com(\/[\w/.#-]*)?/g)].map(
			([, path]) => (path ?? '/').replace(/[.]$/, '')
		);
	const files = (folder: string, kind: RegExp) =>
		readdirSync(join(import.meta.dirname, '..', folder), { recursive: true, encoding: 'utf8' })
			.map((path) => `${folder}/${path.replaceAll('\\', '/')}`)
			.filter(
				(path) => kind.test(path) && !/\/(target|gen|binaries|store-screenshots)\//.test(path)
			);

	it.each([
		['the app', files('src', /\.(ts|svelte)$/).concat(files('src-tauri/src', /\.rs$/))],
		['the documentation', files('docs', /\.md$/).concat('README.md', 'CITATION.cff')]
	])('are still there for %s', (_, from) => {
		const used = from.flatMap((file) => addresses(root(file)).map((path) => ({ file, path })));
		expect(used.length).toBeGreaterThan(5);
		expect(
			used.map(({ file, path }) => lost('/', path) && `${file}: ${path}`).filter(Boolean)
		).toEqual([]);
	});

	it('of the old site send people on, to GitHub for the notes for developers', () => {
		const to = (path: string) => /content="0; url=([^"]*)"/.exec(all.get(path)!.html)?.[1];
		expect(to('/linux.html')).toBe('/installing.html#linux');
		expect(lost('/linux.html', to('/linux.html')!)).toBeNull();
		expect(to('/architecture.html')).toBe(
			'https://github.com/fmadore/Live-translation/blob/main/docs/architecture.md'
		);
		expect(to('/decisions/2026-11-05-mac-app-store.html')).toMatch(/docs\/decisions\/2026/);
	});
});

describe('the home pages', () => {
	/** A page as a list of its tags, without what a translation changes. */
	const skeleton = (lang: Lang) => {
		const main = /<main[\s\S]*<\/main>/
			.exec(all.get(homeOf(lang))!.html)![0]
			// In the order of the alphabet, by names that differ.
			.replace(/<details class="all-languages">[\s\S]*?<\/details>/, '');
		return (
			[...main.matchAll(/<(\/?[a-z\d]+)([^>]*)>/g)]
				.map(([, tag, given]) => {
					const kept = [...given.matchAll(/ (id|class|href|data-system)="([^"]*)"/g)]
						.map(([, name, value]) => `${name}=${value}`)
						.join(' ');
					return `${tag} ${kept}`.trim();
				})
				// Bold, code and quotation are the sentence's own, and so are the two rows of the demo.
				.filter((tag) => !/^\/?(strong|em|code)\b/.test(tag))
		);
	};

	it.each(['fr', 'de'] as const)('say the same things in the same order in %s', (lang) => {
		expect(skeleton(lang)).toEqual(skeleton('en'));
	});

	it.each(['fr', 'de'] as const)('say in %s that the guides are in English', (lang) => {
		const { html } = all.get(homeOf(lang))!;
		const links = [...html.matchAll(/<a\b[^>]*href="\/[a-z-]+\.html[^"]*"[^>]*>/g)];
		expect(links.length).toBeGreaterThan(GUIDES.length);
		expect(links.filter(([link]) => !link.includes('hreflang="en"'))).toEqual([]);
	});

	it.each(LANGS)('list in %s as many languages as they say, each with a service', (lang) => {
		const list = only(
			all.get(homeOf(lang))!.html,
			/<details class="all-languages">([\s\S]*?)<\/details>/
		);
		const rows = list.split('<tbody>')[1].split('</tr>').slice(0, -1);
		expect(rows).toHaveLength(Number(only(list, /<summary>[^<\d]*(\d+)/)));
		expect(rows.filter((row) => !row.includes('class="yes"'))).toEqual([]);
	});

	it('lead straight to the files of the latest release', () => {
		for (const lang of LANGS) {
			const { html } = all.get(homeOf(lang))!;
			for (const { url } of Object.values(LATEST.files))
				if (!url.endsWith('.msi')) expect(html).toContain(`href="${url}"`);
			expect(html).toContain('2.6.0');
		}
	});

	it('say from which version a feature is there, until that version is out', () => {
		// The page alone: making the whole site twice opens so many files that it timed out on Windows.
		const known = facts('en');
		const page = (version: string) =>
			home('en', en(known), known, { version, date: '2026-12-24', files: {} });
		// A feature of its own, and a sentence about one that was there before.
		expect(page('2.6.0')).toMatch(/<h3>[^<]+ <small>from version 2\.7\.0</);
		expect(page('2.6.0')).toMatch(/<p>[^<]+ <small>from version 2\.7\.0</);
		expect(page('2.7.0')).not.toContain('from version 2.7.0');
	});

	it('say so of the same features in every language', () => {
		const marked = LANGS.map(
			(lang) => all.get(homeOf(lang))!.html.match(/<small>[^<]* 2\.7\.0</g)?.length
		);
		expect(marked).toEqual(LANGS.map(() => marked[0]));
	});
});

// The home page reads these from the app. The two pages of Markdown are read on GitHub as well, and
// have them in their text.
describe('the numbers written by hand', () => {
	const count = (id: Provider) =>
		TARGET_LANGUAGES.filter((code) => supportsLanguage(id, code)).length;
	const guide = root('docs/cloud-engines.md');
	const row = (name: string) => guide.split('\n').find((line) => line.startsWith(`| ${name}`))!;

	it.each<[string, Provider | null, Provider | null]>([
		['Google Gemini', 'gemini-transcribe', 'gemini'],
		['Qwen', null, 'qwen'],
		['DeepL', null, 'deepl'],
		['OpenAI', 'openai-transcribe', 'openai'],
		['Mistral', 'mistral', null]
	])('of the guide to cloud engines are the app’s, for %s', (name, subtitles, translation) => {
		const [, , first, second, languages] = row(name).split('|');
		expect(first.trim()).toBe(subtitles ? PROVIDER_META[subtitles].hourlyRate : '—');
		if (translation) {
			expect(second.trim()).toMatch(
				new RegExp(`^${PROVIDER_META[translation].hourlyRate!.replace(/[$.]/g, '\\$&')}(,|$)`)
			);
			expect(languages.trim()).toBe(`${count(translation)} languages`);
		} else expect([second.trim(), languages.trim()]).toEqual(['—', '—']);
	});

	it('of the guide to cloud engines were checked on the days it says', () => {
		const day = (id: Provider) =>
			new Intl.DateTimeFormat('en-GB', { dateStyle: 'long', timeZone: 'UTC' }).format(
				new Date(PROVIDER_META[id].rateChecked!)
			);
		const text = guide.replace(/\s+/g, ' ');
		expect(text).toContain(`checked on ${day('gemini')}, and on ${day('deepl')} for DeepL`);
		for (const id of ['openai', 'qwen', 'mistral', 'gemini-transcribe'] as const)
			expect(day(id), id).toBe(day('gemini'));
	});

	it('of the guide to caption languages are the app’s', () => {
		const [translation, subtitles] = root('docs/language-coverage.md').split('\n## Subtitles');
		const cell = (text: string, name: string) =>
			text
				.split('\n')
				.find((line) => line.startsWith(`| ${name}`))
				?.split('|')[2]
				.trim();
		const spoken = (id: Provider, model?: WhisperModelId) =>
			String(spokenLanguagesOf(id, model)?.length);
		expect(cell(translation, 'Google Gemini')).toBe(`${count('gemini')} languages`);
		expect(cell(translation, 'Qwen')).toBe(`${count('qwen')} languages`);
		expect(cell(translation, 'DeepL')).toMatch(new RegExp(`^${count('deepl')} languages`));
		expect(cell(translation, 'OpenAI')).toBe(`${count('openai')} languages`);
		expect(cell(subtitles, 'Whisper')).toBe(spoken('whisper'));
		expect(cell(subtitles, 'Cohere')).toBe(spoken('whisper', 'cohere'));
		expect(cell(subtitles, 'Google Gemini')).toBe(spoken('gemini-transcribe'));
		expect(cell(subtitles, 'Mistral')).toBe(spoken('mistral'));
		expect(cell(subtitles, 'OpenAI')).toBe(spoken('openai-transcribe'));
	});

	it('of the README count the languages of each engine', () => {
		const [gemini, qwen, deepl, openai] = TRANSLATORS.map(count);
		expect(root('README.md').replace(/\s+/g, ' ')).toContain(
			`Translate into ${gemini} languages with Gemini, ${qwen} with Qwen LiveTranslate, ` +
				`${deepl} with DeepL or ${openai} with OpenAI`
		);
	});
});

describe('the parts of the generator', () => {
	it('compare versions number by number', () => {
		expect(isOut('2.7.0', { ...LATEST, version: '2.10.0' })).toBe(true);
		expect(isOut('2.7.0', { ...LATEST, version: '2.7.0' })).toBe(true);
		expect(isOut('2.7.1', { ...LATEST, version: '2.7.0' })).toBe(false);
		expect(isOut('2.7.0', null)).toBe(false);
	});

	it('take the installer for a file to download, not the packages of the Store', () => {
		expect(LATEST.version).toBe('2.6.0');
		expect(LATEST.date).toBe('2026-12-22');
		expect(LATEST.files.exe?.url).toMatch(/x64-setup\.exe$/);
		expect(Object.keys(LATEST.files)).toHaveLength(6);
	});

	it('give a heading the id that GitHub gives it', () => {
		expect(headingId('If the key is refused')).toBe('if-the-key-is-refused');
		expect(headingId('What macOS asks: the “first” time')).toBe('what-macos-asks-the-first-time');
	});

	it('list every version of the table that has a day, those without notes of their own as well', () => {
		const table = root('docs/release-notes.md');
		const out = [...table.matchAll(/^\| \[?([\d.]+)\]?[^|]*\| \[/gm)].map(([, version]) => version);
		expect(out).toContain('1.4.2');
		const listed = [...changelog(table, null).matchAll(/^## Version ([\d.]+)$/gm)];
		expect(listed.map(([, version]) => version)).toEqual(out);
	});

	it('list a version once it is out, with the day GitHub gives until the table has one', () => {
		const notes = [
			'| [2.7.0](release-2.7.0.md) | Not yet | Not yet | Not yet | Recordings |',
			'| [2.6.0](release-2.6.0.md) | [22 December 2026](https://example.com/2.6.0) | — | — | Zoom |'
		].join('\n');
		expect(changelog(notes, LATEST)).not.toContain('2.7.0');
		const out = changelog(notes, { version: '2.7.0', date: '2026-12-28', files: {} });
		expect(out).toContain('## Version 2.7.0\n\n28 December 2026. [Full notes and files](');
		expect(out).toContain(
			'## Version 2.6.0\n\n22 December 2026. [Full notes and files](https://example.com/2.6.0)\n\nZoom'
		);
	});
});

describe('the latest release', () => {
	afterEach(() => vi.unstubAllGlobals());

	it('is asked of GitHub with the token it is given', async () => {
		const asked = vi.fn(() =>
			Promise.resolve(
				Response.json({ tag_name: 'v2.6.0', published_at: '2026-12-22T19:00:00Z', assets: [] })
			)
		);
		vi.stubGlobal('fetch', asked);
		await expect(latestRelease('a-token')).resolves.toEqual({
			version: '2.6.0',
			date: '2026-12-22',
			files: {}
		});
		expect(asked).toHaveBeenCalledExactlyOnceWith(
			'https://api.github.com/repos/fmadore/Live-translation/releases/latest',
			expect.objectContaining({
				headers: expect.objectContaining({ authorization: 'Bearer a-token' }) as object
			})
		);
	});

	// `npm run site -- --ci` then stops, in place of publishing a page without its downloads.
	it('is an error when GitHub does not give it', async () => {
		vi.stubGlobal('fetch', () => Promise.resolve(new Response('', { status: 403 })));
		await expect(latestRelease('')).rejects.toThrow('GitHub answered 403');
	});
});
