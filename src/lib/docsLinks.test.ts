// GitHub Pages publishes `docs/` and nothing above it (issue #252). A Markdown link that climbs
// out of the folder — `](../ROADMAP.md)` from `docs/README.md` — works on github.com, which
// renders the whole repository, and is a 404 on the published site. Those links were fixed by
// hand once; this keeps them from coming back. A file outside `docs/` is linked by its GitHub
// URL instead (`https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md`).
//
// The public home page, `docs/index.html` and its French and German versions, is held to more:
// every relative link and image in it must resolve to a file in `docs/`, and every in-page anchor
// to an id on the page. `homePages.test.ts` holds the three to each other.

import { describe, expect, it } from 'vitest';
import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';

const DOCS = join(process.cwd(), 'docs');
const read = (...path: string[]) => readFileSync(join(DOCS, ...path), 'utf8');

/** The user guides, from the list the pages take their names and the links at their foot from. */
const GUIDES = [
	...read('_data', 'guides.yml').matchAll(/^- page: (.+)\.md\n\s+title: (.+)\n\s+blurb: (.+)$/gm)
].map(([, name, title, blurb]) => ({ name, title, blurb }));

function markdownFiles(dir: string): string[] {
	return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
		const path = join(dir, entry.name);
		if (entry.isDirectory()) return markdownFiles(path);
		return entry.name.endsWith('.md') ? [path] : [];
	});
}

/** A link to another site, a mail address or a place on the same page: nothing to resolve. */
function isExternal(target: string): boolean {
	return /^[a-z][a-z\d+.-]*:/i.test(target) || target.startsWith('//') || target.startsWith('#');
}

/** The file part of a link, without its fragment or query, decoded. */
function pathOf(target: string): string {
	return decodeURIComponent(target.split('#')[0].split('?')[0]);
}

/** Whether a link, written in `file`, points outside `docs/`. A root-relative link (`/x`) does
 *  too: on Pages the root is the account's site, not this repository's. */
function leavesDocs(file: string, target: string): boolean {
	if (isExternal(target)) return false;
	const path = pathOf(target);
	if (path === '') return false;
	if (path.startsWith('/')) return true;
	const rel = relative(DOCS, resolve(dirname(file), path));
	return rel === '..' || rel.startsWith(`..${sep}`);
}

/** Link targets in Markdown: inline links and images, reference definitions, and the `href` and
 *  `src` of inline HTML. Code is left out, since an example there is not a link. */
function markdownTargets(source: string): string[] {
	const prose = source.replace(/^(```|~~~)[\s\S]*?^\1/gm, '').replace(/`[^`\n]*`/g, '');
	const inline = [...prose.matchAll(/\]\(\s*<?([^)\s>]+)>?(?:\s+["'(][^)]*)?\)/g)].map((m) => m[1]);
	const references = [...prose.matchAll(/^\s{0,3}\[[^\]]+\]:\s*<?(\S+?)>?(?:\s|$)/gm)].map(
		(m) => m[1]
	);
	const html = [...prose.matchAll(/\b(?:href|src)\s*=\s*["']([^"']+)["']/g)].map((m) => m[1]);
	return [...inline, ...references, ...html];
}

/** The places a link can name in a Markdown page: the ids that GitHub and Pages both make from its
 *  headings, a second heading of the same words numbered. */
function headingIds(source: string): Set<string> {
	const ids = new Set<string>();
	const prose = source.replace(/^(```|~~~)[\s\S]*?^\1/gm, '');
	for (const [, heading] of prose.matchAll(/^#{1,6} +(.+?)\s*$/gm)) {
		const id = heading
			.replace(/\]\([^)]*\)/g, ']')
			.toLowerCase()
			.replace(/[^\p{L}\p{M}\p{N}\-_ ]/gu, '')
			.replace(/ /g, '-');
		let unique = id;
		for (let n = 1; ids.has(unique); n++) unique = `${id}-${n}`;
		ids.add(unique);
	}
	return ids;
}

/** Whether a relative link in a Markdown `file` leads to a file that exists and, when it names a
 *  heading, to that heading. The archive is not kept up to date: where a page it names has changed
 *  its headings since, the page is enough. */
function leadsSomewhere(file: string, target: string): boolean {
	const path = pathOf(target);
	const page = path ? resolve(dirname(file), path) : file;
	if (!existsSync(page)) return false;
	const id = target.split('#')[1];
	if (!id || !page.endsWith('.md')) return true;
	if (file.startsWith(join(DOCS, 'archive')) && dirname(page) !== dirname(file)) return true;
	return headingIds(readFileSync(page, 'utf8')).has(decodeURIComponent(id));
}

describe('Markdown links in docs/', () => {
	it('finds the documentation it checks', () => {
		expect(markdownFiles(DOCS).length).toBeGreaterThan(20);
	});

	it('never leave docs/, which is all GitHub Pages publishes', () => {
		const leaving = markdownFiles(DOCS).flatMap((file) =>
			markdownTargets(readFileSync(file, 'utf8'))
				.filter((target) => leavesDocs(file, target))
				.map((target) => `${relative(DOCS, file).split(sep).join('/')}: ${target}`)
		);
		expect(leaving).toEqual([]);
	});

	it('lead to pages and headings that exist, and so do those of the README', () => {
		const lost = [...markdownFiles(DOCS), join(process.cwd(), 'README.md')].flatMap((file) =>
			markdownTargets(readFileSync(file, 'utf8'))
				.filter((target) => target.startsWith('#') || !isExternal(target))
				.filter((target) => !leadsSomewhere(file, target))
				.map((target) => `${relative(DOCS, file).split(sep).join('/')}: ${target}`)
		);
		expect(lost).toEqual([]);
	});

	it('are found in each form the check reads', () => {
		const file = join(DOCS, 'example.md');
		const source = [
			'See the [roadmap](../ROADMAP.md "Roadmap") and ![art](../art.png).',
			'[security]: ../SECURITY.md',
			'<a href="../LICENSE">licence</a>',
			'Stays: [privacy](privacy.md#contact), [site](https://example.com/../x), [top](#top).',
			'Code is not a link: `[x](../code.md)`',
			'```md',
			'[y](../fence.md)',
			'```'
		].join('\n');
		const leaving = markdownTargets(source).filter((target) => leavesDocs(file, target));
		expect(leaving).toEqual(['../ROADMAP.md', '../art.png', '../SECURITY.md', '../LICENSE']);
		expect(leavesDocs(join(DOCS, 'decisions', 'x.md'), '../macos.md')).toBe(false);
		expect(leavesDocs(file, '/Live-translation/privacy')).toBe(true);
	});
});

describe.each(['index.html', 'fr/index.html', 'de/index.html'])('the home page %s', (name) => {
	const folder = join(DOCS, dirname(name));
	const page = read(name);
	// Attributes only, so the comment at the top of the file, which names paths, is not read.
	const body = page.replace(/<!--[\s\S]*?-->/g, '');
	const targets = [
		...[...body.matchAll(/\b(?:href|src)\s*=\s*"([^"]*)"/g)].map((m) => m[1]),
		...[...body.matchAll(/url\(\s*'([^']+)'\s*\)/g)].map((m) => m[1])
	];
	const ids = new Set([...body.matchAll(/\bid\s*=\s*"([^"]+)"/g)].map((m) => m[1]));

	/** What Pages serves for a relative link: the file itself, the Markdown page Jekyll renders
	 *  as `name.html`, or a folder's index. */
	function served(target: string): boolean {
		const path = resolve(folder, pathOf(target));
		if (existsSync(path) && statSync(path).isFile()) return true;
		if (path.endsWith('.html') && existsSync(path.replace(/\.html$/, '.md'))) return true;
		return ['index.html', 'README.md'].some((index) => existsSync(join(path, index)));
	}

	it('links to files that are published with it', () => {
		const relativeTargets = targets.filter((target) => !isExternal(target) && pathOf(target));
		expect(relativeTargets.length).toBeGreaterThan(10);
		expect(relativeTargets.filter((target) => leavesDocs(join(DOCS, name), target))).toEqual([]);
		expect(relativeTargets.filter((target) => !served(target))).toEqual([]);
	});

	it('links within the page to ids that exist', () => {
		const anchors = targets.filter((target) => target.startsWith('#') && target.length > 1);
		expect(anchors.length).toBeGreaterThan(0);
		expect(anchors.filter((anchor) => !ids.has(anchor.slice(1)))).toEqual([]);
	});

	it('lists the guides the site has, and in English as the pages name them', () => {
		const guides = /<section id="guides"[\s\S]*?<\/section>/.exec(body)?.[0] ?? '';
		const shown = [
			...guides.matchAll(
				/<a href="(?:\.\.\/)?([a-z-]+)\.html"[^>]*>\s*<strong>(.+?)<\/strong>\s*<span\s*>([\s\S]+?)<\/span\s*>/g
			)
		].map(([, name, title, blurb]) => ({ name, title, blurb: blurb.replace(/\s+/g, ' ') }));
		expect(GUIDES.length).toBeGreaterThan(10);
		expect(shown.map((guide) => guide.name)).toEqual(GUIDES.map((guide) => guide.name));
		if (name === 'index.html') expect(shown).toEqual(GUIDES);
	});

	// A screenshot as the Stores want it, in PNG, is more than twice the size.
	it('shows its pictures as WebP, and so do the guides', () => {
		const pictures = [
			...targets,
			...GUIDES.flatMap(({ name }) => markdownTargets(read(`${name}.md`)))
		].filter((target) => !isExternal(target) && /\.(png|jpe?g|gif|webp)$/.test(target));
		expect(pictures.length).toBeGreaterThan(30);
		expect(
			pictures.filter((picture) => !/\.webp$|(^|\/)apple-touch-icon\.png$/.test(picture))
		).toEqual([]);
	});

	it('describes every image', () => {
		const images = [...body.matchAll(/<img\b[^>]*>/g)].map((m) => m[0]);
		expect(images.length).toBeGreaterThan(0);
		expect(images.filter((image) => !/\balt="[^"]+"/.test(image))).toEqual([]);
	});

	// The Mac App Store build hides the support link (App Review Guideline 3.1.1, see
	// src-tauri/src/support.rs), and the Stores may link to this page, so it must not become a
	// way round that.
	it('carries no tip or payment link', () => {
		expect(body).not.toMatch(/buymeacoffee|ko-fi|paypal|patreon/i);
	});
});

// GitHub Pages renders the layout, so only its text can be read here.
describe('what the site tells search engines', () => {
	const layout = read('_layouts', 'default.html');

	it('leads them to the pages for users, not to the notes for developers', () => {
		expect(layout).toMatch(
			/\{%- if guide or is_privacy %\}\s*<link rel="canonical"[^>]+>\s*\{%- else %\}\s*<meta name="robots" content="noindex" \/>\s*\{%- endif %\}/
		);
		expect([...read('sitemap.xml').matchAll(/<loc>\{\{ (\S+)/g)].map((m) => m[1])).toEqual([
			"'/'",
			"'/fr/'",
			"'/de/'",
			'guide.page',
			"'/privacy.html'"
		]);
		// A page a crawler may not fetch is a page whose tag it never sees.
		expect(read('robots.txt')).not.toMatch(/^Disallow:/m);
	});

	it('describes each page, not the app on every page', () => {
		expect(layout.match(/ content="\{\{ page_description \| escape_once \}\}"/g)).toHaveLength(2);
		expect(new Set(GUIDES.map((guide) => guide.blurb)).size).toBe(GUIDES.length);
	});
});
