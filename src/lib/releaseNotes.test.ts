import { readFileSync, readdirSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// The text of a GitHub release is written by hand from the block in `docs/release-notes.md`, and
// the files it links are named by the release workflow. A link to a file of another name, or to
// the last version's, is only found by someone who came to install the app. The files made for
// the Microsoft Store are not signed, Windows refuses them, and up to 2.6.0 a third of all
// downloads were those: no link may lead to one.

const read = (path: string) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');

const VERSION = (JSON.parse(read('package.json')) as { version: string }).version;

/** Every file a release has, as the workflow names them before it publishes. */
const files = (version: string) =>
	[
		...read('.github/workflows/release.yml').matchAll(
			/^\s*"(Live\.Translation_[^"]+)"\s*= '[\w-]+'$/gm
		)
	].map(([, name]) => name.replace('${version}', version));

const forTheStore = (name: string) => /\.msix(bundle)?$/.test(name);

/** What the notes link to, as `version/file`. */
const linked = (notes: string) =>
	[...notes.matchAll(/\/releases\/download\/v([^)\s]+)\)/g)].map(([, path]) => path);

describe.each([
	['docs/release-notes.md', 'X.Y.Z'],
	[`docs/release-${VERSION}.md`, VERSION]
])('%s', (path, version) => {
	it('links every file made for installing, and none made for the Store', () => {
		const names = files(version);
		expect(names.filter(forTheStore)).toHaveLength(3);
		expect(linked(read(path)).sort()).toEqual(
			names
				.filter((name) => !forTheStore(name))
				.map((name) => `${version}/${name}`)
				.sort()
		);
	});
});

// The table of `docs/release-notes.md` is the one place that says which version each store has. A
// version missing from it is found only by someone who wonders why the table stops.
describe('the table of releases', () => {
	const rows = read('docs/release-notes.md')
		.split('\n')
		.filter((line) => /^\| \[?\d/.test(line))
		.map((line) => line.split(' | ').map((cell) => cell.replace(/^\| | \|$/g, '')));

	it('has a row for every version with notes, the newest first, and none without its cells', () => {
		const withNotes = rows
			.map(([version]) => /\((release-.+\.md)\)/.exec(version)?.[1])
			.filter(Boolean);
		const written = readdirSync(new URL('../../docs', import.meta.url))
			.filter((name) => /^release-\d.*\.md$/.test(name))
			.sort((a, b) => b.localeCompare(a, 'en', { numeric: true }));
		expect(withNotes).toEqual(written);
		expect(withNotes[0]).toBe(`release-${VERSION}.md`);
		expect(rows.filter((cells) => cells.length !== 5)).toEqual([]);
	});

	it('gives each store a date, or says why there is none', () => {
		const dates = rows.flatMap(([version, , microsoft, mac]) => [
			`${version}: ${microsoft}`,
			`${version}: ${mac}`
		]);
		const said = /: (?:\d{1,2} [A-Z][a-z]+ \d{4}|—|Not yet|Not recorded|Date not recorded)$/;
		expect(dates.filter((date) => !said.test(date))).toEqual([]);
	});
});

// A guide goes online with its feature, before the release, and says so: "the version after 2.6.0".
// Once that version is there, nobody should have to work out which it was.
describe('what a guide calls newer than the last release', () => {
	const newerThan = (page: string) =>
		[...page.matchAll(/\bversion\s+(?:after|qui\s+suit\s+la|nach)\s+(\d+\.\d+\.\d+)/gi)].map(
			([, version]) => version
		);

	it('is found in the three languages, across the end of a line', () => {
		const said = 'the version\nafter 1.2.3, la version qui suit la 1.2.4, der Version nach 1.2.5';
		expect(newerThan(said)).toEqual(['1.2.3', '1.2.4', '1.2.5']);
	});

	it('has its number once there is a next version', () => {
		const pages = readdirSync(new URL('../../docs', import.meta.url))
			.filter((name) => name.endsWith('.md') && !name.startsWith('app-review-'))
			.concat('../README.md', ...['en', 'fr', 'de'].map((lang) => `../site/content/${lang}.ts`));
		const stale = pages.flatMap((name) =>
			newerThan(read(`docs/${name}`))
				.filter((version) => version !== VERSION)
				.map((version) => `${name}: the version after ${version}`)
		);
		expect(stale).toEqual([]);
	});
});
