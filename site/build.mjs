// Writes the public site to site/dist, which .github/workflows/pages.yml publishes.
//
//   npm run site           asks GitHub for the latest release, and does without if it is away
//   npm run site -- --ci   stops if GitHub does not answer: a published page needs the files

import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { runnerImport } from 'vite';

const root = join(import.meta.dirname, '..');
process.chdir(root);

/** The generator is TypeScript, and reads the app's own: Vite runs it, without the app's settings.
 *  @template T @param {string} path @returns {Promise<T>} */
const load = async (path) =>
	/** @type {{ module: T }} */ (
		await runnerImport(join(root, path), { configFile: false, logLevel: 'error' })
	).module;

/** @type {typeof import('./release')} */
const { latestRelease } = await load('site/release.ts');
/** @type {typeof import('./render')} */
const { render } = await load('site/render.ts');

const release = await latestRelease().catch((/** @type {Error} */ error) => {
	if (process.argv.includes('--ci')) throw error;
	console.warn(`No latest release (${error.message}): the download links lead to its page.`);
	return null;
});

const dist = join(root, 'site', 'dist');
rmSync(dist, { recursive: true, force: true });
const site = render(release);
for (const [path, content] of site) {
	const file = join(dist, path);
	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(file, content);
}
console.log(`${site.size} files in site/dist, for ${release ? release.version : 'no release'}`);
