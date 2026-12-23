// The operator window's one bar stays on one line, in every language, at the size the window
// opens at and at the smallest it takes. In German it once wrapped at the first.

import { expect, test } from '@playwright/test';
import { DEFAULT_WINDOW, LOCALES, MINIMUM_WINDOW, openOperator } from './operator';

for (const locale of LOCALES)
	for (const state of ['idle-whisper', 'idle-translation', 'running'] as const)
		test(`the bar is one line: ${state} in ${locale}`, async ({ page }) => {
			await page.setViewportSize(DEFAULT_WINDOW);
			await openOperator(page, { state, locale, scale: 1 });
			const buttons = page.locator('.toolbar button');
			for (const size of [DEFAULT_WINDOW, MINIMUM_WINDOW]) {
				await page.setViewportSize(size);
				const middles = await buttons.evaluateAll((all) =>
					all.map((button) => {
						const { top, height } = button.getBoundingClientRect();
						return Math.round(top + height / 2);
					})
				);
				expect(new Set(middles).size, `${size.width}px: ${middles.join(', ')}`).toBe(1);
			}
		});
