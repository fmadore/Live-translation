// Voluntary support (issue #180). Everything the app does stays free; this is a link, shown
// in two quiet places — the App tab of Settings and the idle stage's credit line — and never
// while a session runs.

import { readable } from 'svelte/store';
import { isMac } from './platform';
import { api, isTauri } from './tauri';

/** Whether to show the link. Always on Windows and in a browser preview; on a Mac the core
 *  says, since the Mac App Store build does not offer it (App Review Guideline 3.1.1). Hidden
 *  on a Mac until it has answered, so the store build never shows it for a moment. */
export const supportShown = readable(!isMac || !isTauri(), (set) => {
	if (!isMac || !isTauri()) return;
	api.supportLinkAllowed().then(set, () => set(false));
});
