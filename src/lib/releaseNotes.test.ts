import { readFileSync } from 'node:fs';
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
