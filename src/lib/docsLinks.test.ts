// The guides in `docs/` are read in two places: on GitHub, and on the public site, which is built
// from them (`site/README.md`). A Markdown link that climbs out of the folder, `](../ROADMAP.md)`
// from `docs/README.md`, works on github.com only. Those links were fixed by hand once (issue #252);
// this keeps them from coming back. A file outside `docs/` is linked by its GitHub URL instead
// (`https://github.com/fmadore/Live-translation/blob/main/ROADMAP.md`).
//
// `site/site.test.ts` checks the links again on the pages made from them.

import { describe, expect, it } from 'vitest';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';

const DOCS = join(process.cwd(), 'docs');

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
 *  too: GitHub takes it from the root of github.com. */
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

/** What `headingIds` found, by page. Hundreds of links name a heading, of a few dozen pages, and on
 *  Windows opening each page again for each of them took longer than a test has. */
const idsOf = new Map<string, Set<string>>();

/** The places a link can name in a Markdown page: the ids that GitHub and the site both make from its
 *  headings, a second heading of the same words numbered. */
function headingIds(page: string): Set<string> {
	const known = idsOf.get(page);
	if (known) return known;
	const ids = new Set<string>();
	idsOf.set(page, ids);
	const prose = readFileSync(page, 'utf8').replace(/^(```|~~~)[\s\S]*?^\1/gm, '');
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
	return headingIds(page).has(decodeURIComponent(id));
}

describe('Markdown links in docs/', () => {
	it('finds the documentation it checks', () => {
		expect(markdownFiles(DOCS).length).toBeGreaterThan(20);
	});

	it('never leave docs/, which is all the site is built from', () => {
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
