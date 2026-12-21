// The operator page as the Mac App Store build shows it, against the same scripted core as
// `OperatorPage.svelte.test.ts`. A file of its own because `platform.ts` reads the system once,
// as it loads, so the user agent has to be a Mac's before the page is imported.

import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { emit } from '@tauri-apps/api/event';
import { mockTauri, type TauriMock } from '#lib/testing/tauriMock.js';

localStorage.clear();
vi.spyOn(navigator, 'userAgent', 'get').mockReturnValue('Macintosh; Mac OS X 15_0');
const { default: Page } = await import('./+page.svelte');

let core: TauriMock;

beforeEach(() => {
	vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
	core = mockTauri();
	core.handle('support_link_allowed', () => false);
});

afterEach(async () => {
	cleanup();
	await core.dispose();
	vi.restoreAllMocks();
});

// `list_tips` also has the core finish a tip an earlier run left behind and announce it, once:
// the page asks only when it can hear the announcement.
it('thanks for a tip the core finished while the window was loading', async () => {
	// Subscribing is a round trip to the core as well, and may be the slower one.
	const internals = (
		window as unknown as {
			__TAURI_INTERNALS__: { invoke: (cmd: string, ...rest: unknown[]) => Promise<unknown> };
		}
	).__TAURI_INTERNALS__;
	const answer = internals.invoke;
	internals.invoke = async (cmd, ...rest) => {
		if (cmd === 'plugin:event|listen') await new Promise((resolve) => setTimeout(resolve, 20));
		return answer(cmd, ...rest);
	};
	core.handle('list_tips', async () => {
		await emit('tip-completed', 'small');
		return {
			available: true,
			products: [{ tier: 'small', productId: 'tip.small', displayPrice: '$1.99' }]
		};
	});
	render(Page);
	await fireEvent.click(await screen.findByRole('button', { name: 'Leave a tip…' }));
	expect(
		await screen.findByText('Thank you for supporting Live Translation & Subtitles.')
	).toBeInTheDocument();
});
