// `npm run screenshots:store`: the Microsoft Store and Mac App Store screenshots, in English,
// French and German, written over `docs/store-screenshots`, and the website's copies of the
// English ones, over `docs/assets/tour`. Not a test and not part of `verify`: run it after
// `npm run build` when the interface they show has changed, and look at every image before
// uploading it (`docs/store-screenshots/README.md`).
//
// In Edge, the engine WebView2 embeds; `BROWSER_PATH` names another Chromium where there is none.
// The interface takes each system's wording from the user agent (`src/lib/platform.ts`), so each
// project's is that of its own system, whatever machine takes the pictures.

import { defineConfig } from '@playwright/test';
import base from './style.config';

const executablePath = process.env.BROWSER_PATH;
const ENGINE = 'AppleWebKit/537.36 (KHTML, like Gecko) Chrome/144.0.0.0 Safari/537.36';

export default defineConfig({
	...base,
	testDir: './store',
	use: {
		...base.use,
		...(executablePath ? { channel: undefined, launchOptions: { executablePath } } : {})
	},
	projects: [
		{
			name: 'windows',
			use: {
				userAgent: `Mozilla/5.0 (Windows NT 10.0; Win64; x64) ${ENGINE} Edg/144.0.0.0`,
				// 1920 × 1080 at Windows' 125% scaling, the usual setting of a laptop.
				viewport: { width: 1536, height: 864 },
				deviceScaleFactor: 1.25
			}
		},
		{
			name: 'mac',
			use: {
				userAgent: `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) ${ENGINE}`,
				// 2560 × 1600 on a Retina display, one of the sizes App Store Connect takes.
				viewport: { width: 1280, height: 800 },
				deviceScaleFactor: 2,
				colorScheme: 'light'
			}
		}
	]
});
