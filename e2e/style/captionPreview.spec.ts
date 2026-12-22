// Settings › Captions shows the caption over a bright and a dark slide at its real size. The
// point is to compare the two, so both have to be in view without scrolling.
import { expect, test } from '@playwright/test';
import { DEFAULT_WINDOW, LOCALES, openOperator } from './operator';

test.use({ viewport: DEFAULT_WINDOW });

for (const locale of LOCALES)
	test(`both slides are in view at the Large room size › ${locale}`, async ({ page }) => {
		const { t } = await openOperator(page, { state: 'settings-captions', locale, scale: 1 });
		await page.getByRole('button', { name: t.usability.projector }).click();
		const slides = page.locator('.preview');
		await expect(slides).toHaveCount(2);
		for (const slide of await slides.all()) await expect(slide).toBeInViewport({ ratio: 1 });
	});
