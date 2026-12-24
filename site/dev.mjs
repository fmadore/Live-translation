// Serves the site at http://localhost:4180 while it is being written: `npm run site:dev`. Every
// page is made again when a file changes, so reloading the browser shows it.

import { createServer as createHttpServer } from 'node:http';
import { extname, join } from 'node:path';
import { createServer } from 'vite';

const root = join(import.meta.dirname, '..');
process.chdir(root);
const PORT = 4180;

const TYPES = /** @type {Record<string, string>} */ ({
	'.css': 'text/css',
	'.html': 'text/html; charset=utf-8',
	'.ico': 'image/x-icon',
	'.jpg': 'image/jpeg',
	'.js': 'text/javascript',
	'.png': 'image/png',
	'.svg': 'image/svg+xml',
	'.txt': 'text/plain; charset=utf-8',
	'.webp': 'image/webp',
	'.woff2': 'font/woff2',
	'.xml': 'application/xml'
});

const vite = await createServer({
	root,
	configFile: false,
	logLevel: 'error',
	appType: 'custom',
	server: { middlewareMode: true, hmr: false, ws: false, watch: { ignored: ['**/src-tauri/**'] } }
});

const { latestRelease } = await vite.ssrLoadModule('/site/release.ts');
const release = await latestRelease().catch(() => null);

/** @type {Map<string, string | Buffer> | null} */
let site = null;
vite.watcher.on('all', () => (site = null));

createHttpServer((request, response) => {
	void (async () => {
		const { pathname } = new URL(request.url ?? '/', 'http://localhost');
		try {
			site ??= /** @type {Map<string, string | Buffer>} */ (
				(await vite.ssrLoadModule('/site/render.ts')).render(release)
			);
			const path = decodeURIComponent(pathname)
				.slice(1)
				.replace(/(^|\/)$/, '$1index.html');
			const found = site.get(path);
			response.writeHead(found === undefined ? 404 : 200, {
				'content-type': TYPES[found === undefined ? '.html' : extname(path)] ?? 'text/plain',
				'cache-control': 'no-store'
			});
			response.end(found ?? site.get('404.html'));
		} catch (error) {
			vite.ssrFixStacktrace(/** @type {Error} */ (error));
			response.writeHead(500, { 'content-type': 'text/plain; charset=utf-8' });
			response.end(/** @type {Error} */ (error).stack);
		}
	})();
}).listen(PORT, 'localhost', () => console.log(`http://localhost:${PORT}`));
