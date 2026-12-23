// The app's pages outside it, opened in the default browser or in the system's settings.
//
// In the app the core opens them (`src-tauri/src/links.rs`), by name: it holds the addresses
// itself, so the interface cannot hand the shell one of its own. A link alone would do nothing
// there, because Tauri refuses the new window that `target="_blank"` asks for. A browser
// preview has no core and opens a tab instead.

import { asStatus, type AppError } from './errors';
import { PROVIDER_META } from './providers';
import { api, isTauri } from './tauri';
import type { AppPage } from './types';

/** The addresses as the core has them; `contract.test.ts` keeps the two in step. Each
 *  provider's own pages, for its keys and its prices, are in `PROVIDER_META`. */
export const PAGES: Record<Extract<AppPage, string>, string> = {
	support: 'https://buymeacoffee.com/fmadore',
	zoomGuide: 'https://live-translation.frederickmadore.com/zoom-captions.html',
	privacyPolicy: 'https://live-translation.frederickmadore.com/privacy.html'
};

/** Where `page` is on the web, or null for one that is not. */
export function pageAddress(page: AppPage): string | null {
	if (typeof page === 'string') return PAGES[page];
	if ('apiKeys' in page) return PROVIDER_META[page.apiKeys].keyUrl;
	return 'prices' in page ? PROVIDER_META[page.prices].priceUrl : null;
}

/** What a link to a page needs: its address, so that it reads as a link and shows on hover
 *  where it goes; the click that opens it; and what went wrong, kept as caught so that it is
 *  worded where it is shown and follows a change of interface language. */
export function createPageLink(page: () => AppPage) {
	let error = $state.raw<string | AppError | null>(null);

	async function open(event: MouseEvent) {
		event.preventDefault();
		error = null;
		try {
			if (isTauri()) await api.openPage(page());
			else window.open(pageAddress(page()) ?? undefined, '_blank', 'noopener,noreferrer');
		} catch (e) {
			error = asStatus(e);
		}
	}

	return {
		get href() {
			return pageAddress(page()) ?? undefined;
		},
		get error() {
			return error;
		},
		open
	};
}
