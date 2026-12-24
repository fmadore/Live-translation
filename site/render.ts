// The whole site, as the files to write. `build.mjs` writes them, `dev.mjs` serves them from
// memory, and the tests read them.

import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { LANGS } from './config';
import { de } from './content/de';
import { en, type Content } from './content/en';
import { fr } from './content/fr';
import { facts, type Facts } from './facts';
import { home } from './home';
import { DOCS } from './markdown';
import { pages } from './pages';
import type { Release } from './release';

const CONTENT = { en, fr, de } satisfies Record<string, (facts: Facts) => Content>;

/** Every file under a folder, by its path from there. */
function filesIn(folder: string): string[] {
	return readdirSync(folder, { recursive: true, encoding: 'utf8' })
		.filter((path) => statSync(join(folder, path)).isFile())
		.map((path) => path.replaceAll('\\', '/'));
}

export type Site = Map<string, string | Buffer>;

export function render(release: Release | null): Site {
	const site: Site = new Map();
	for (const lang of LANGS) {
		const known = facts(lang);
		const path = lang === 'en' ? 'index.html' : `${lang}/index.html`;
		site.set(path, home(lang, CONTENT[lang](known), known, release));
	}
	for (const [path, page] of pages(CONTENT.en(facts('en')), release)) site.set(path, page);

	const copy = (folder: string, to: string) => {
		for (const path of filesIn(folder)) site.set(to + path, readFileSync(join(folder, path)));
	};
	copy(join(process.cwd(), 'site', 'assets'), 'assets/');
	copy(join(process.cwd(), 'site', 'public'), '');
	copy(join(DOCS, 'assets', 'guides'), 'assets/guides/');
	return site;
}
