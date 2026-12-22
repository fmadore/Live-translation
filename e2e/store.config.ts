// `npm run screenshots:store`: the Microsoft Store screenshots of the operator window, in
// English, French and German, written over `docs/store-screenshots/<language>`. Not a test and
// not part of `verify`: run it after `npm run build` when the interface they show has changed,
// and look at every image before uploading it (`docs/store-screenshots/README.md`).
//
// In Edge, the engine WebView2 embeds; `BROWSER_PATH` names another Chromium where there is none.

import { defineConfig } from '@playwright/test';
import base from './style.config';

const executablePath = process.env.BROWSER_PATH;

export default defineConfig({
	...base,
	testDir: './store',
	use: {
		...base.use,
		...(executablePath ? { channel: undefined, launchOptions: { executablePath } } : {}),
		// The interface takes each system's wording from the user agent (`src/lib/platform.ts`),
		// and this listing is the Windows one, whatever machine takes the pictures.
		userAgent:
			'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) ' +
			'Chrome/144.0.0.0 Safari/537.36 Edg/144.0.0.0',
		// 1920 × 1080 at Windows' 125% scaling, the usual setting of a laptop.
		viewport: { width: 1536, height: 864 },
		deviceScaleFactor: 1.25
	}
});
