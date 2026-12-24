// A prompt says what it asks before it is answered. With text at the largest size it is taller than
// the smallest window, and the focus on its safe answer once opened it scrolled past the question.

import { expect, test } from '@playwright/test';
import { MINIMUM_WINDOW, openOperator, press, SCALES } from './operator';

for (const scale of SCALES)
	test(`the consent prompt opens at its question at ${scale * 100}%`, async ({ page }) => {
		await page.setViewportSize(MINIMUM_WINDOW);
		const app = await openOperator(page, { state: 'idle-translation', locale: 'de', scale });
		const { t, core } = app;
		core.handle('has_api_key', () => true);
		await page.reload();
		await press(page, 'button', t.preflight.start.translate);
		const title = t.prompt.aiConsent.title(t.provider.vendor.gemini);
		const prompt = page.getByRole('dialog', { name: title });
		const heading = prompt.getByRole('heading', { name: title });
		await expect(heading).toBeInViewport({ ratio: 1 });
		const cancel = prompt.getByRole('button', { name: t.prompt.aiConsent.cancel });
		const fits = await prompt.evaluate((box) => box.scrollHeight <= box.clientHeight);
		await expect(fits ? cancel : heading).toBeFocused();
		// Tab still goes round inside the prompt, whichever way it starts.
		await page.keyboard.press('Shift+Tab');
		await expect(prompt.locator(':focus')).toHaveCount(1);
		await page.keyboard.press('Escape');
		await expect(prompt).toHaveCount(0);
		expect(core.callsTo('start_session')).toHaveLength(0);
	});
