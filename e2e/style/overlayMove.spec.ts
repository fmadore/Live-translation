// Move mode in a small caption window. Its toolbar once kept its full width whatever the window
// was, and in a narrow or shallow one Lock, the way out, was cut off.

import { expect, test } from '@playwright/test';
import { FakeCore } from './fakeCore';

// The default strip; widths on either side of each point where the toolbar sheds a part; and the
// smallest placement, 320 × 160 physical pixels, at 100%, 150% and 200% display scaling.
const SIZES = [
	[1280, 160],
	[1010, 100],
	[1000, 120],
	[550, 160],
	[540, 80],
	[365, 160],
	[320, 160],
	[213, 107],
	[160, 80]
] as const;

for (const locale of ['en', 'fr', 'de'])
	test(`every control move mode shows is whole at any size (${locale})`, async ({ page }) => {
		const core = await FakeCore.install(page, 'overlay');
		await page.setViewportSize({ width: 1280, height: 160 });
		await page.goto('/overlay/');
		await core.emit('overlay-config', { interactive: true, locale });
		const controls = page.locator('.chrome button');
		await expect(controls).toHaveCount(4);
		for (const [width, height] of SIZES) {
			await page.setViewportSize({ width, height });
			const shown = await controls.evaluateAll((buttons) =>
				buttons
					.map((button) => ({
						name: button.textContent!.trim(),
						...button.getBoundingClientRect().toJSON()
					}))
					.filter((box) => box.width > 0)
			);
			const at = `${width} × ${height}`;
			// Lock is the last of them, and never goes.
			expect(shown.at(-1)!.name, at).toBe(await controls.last().innerText());
			for (const { name, left, top, right, bottom } of shown) {
				expect(Math.min(left, top), `${name} at ${at}`).toBeGreaterThanOrEqual(0);
				expect(right, `${name} at ${at}`).toBeLessThanOrEqual(width);
				expect(bottom, `${name} at ${at}`).toBeLessThanOrEqual(height);
			}
			// On one line, so none sits over another or over the pill.
			expect(new Set(shown.map(({ top, height: h }) => Math.round(top + h / 2))).size, at).toBe(1);
		}
	});

test('a press on the toolbar beside its controls drags the window', async ({ page }) => {
	const core = await FakeCore.install(page, 'overlay');
	await page.setViewportSize({ width: 320, height: 160 });
	await page.goto('/overlay/');
	await core.emit('overlay-config', { interactive: true, locale: 'en' });
	const toolbar = page.locator('.chrome .toolbar');
	await expect(toolbar).toBeVisible();
	const box = (await toolbar.boundingBox())!;
	await page.mouse.move(box.x + 3, box.y + box.height / 2);
	await page.mouse.down();
	await expect.poll(() => core.callsTo('start_overlay_drag').length).toBe(1);
	await page.mouse.up();
	await page.getByRole('button', { name: 'Lock' }).click();
	expect(core.callsTo('start_overlay_drag')).toHaveLength(1);
});
