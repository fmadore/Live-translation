// The Store screenshots of the operator window. The interface is the real one, in the
// production bundle; the core behind it is the style suite's stand-in, so no audio is captured
// and no provider is called. The two projects are the two listings: Windows in the Dark theme,
// macOS in the Light one. The Windows `2-overlay.png` is not taken here: it is a photograph of
// the overlay over a slide on a real desktop.
//
// The website's tour shows the same pictures, so each run also writes its copies.

import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { expect, test, type Page } from '@playwright/test';
import { FakeCore } from '../style/fakeCore';
import {
	LOCALES,
	openSettings,
	press,
	settle,
	startsWith,
	type Locale,
	type Operator
} from '../style/operator';
import { CONTENT } from './content';
import {
	at,
	caption,
	HAS_KEY,
	history,
	levels,
	onMac,
	open,
	scrollToTop,
	start,
	SUBTITLES,
	translation,
	webp,
	WHISPER_READY
} from './stage';

const file = (locale: Locale, name: string) =>
	`docs/store-screenshots/${onMac() ? 'mac/' : ''}${locale}/${name}.png`;

/** Write the copy of a picture that the website's home page shows in that language, as WebP: the
 *  Stores want PNG. */
async function copyForWebsite(page: Page, locale: Locale, name: string) {
	const png = file(locale, name);
	const copy = png.replace('store-screenshots', 'assets/tour').replace(/png$/, 'webp');
	mkdirSync(dirname(copy), { recursive: true });
	writeFileSync(copy, await webp(page, readFileSync(png)));
}

async function shoot(app: Operator, locale: Locale, name: string) {
	await settle(app);
	// No focus ring: the window is shown as a mouse leaves it.
	await app.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
	await app.page.screenshot({
		path: file(locale, name),
		animations: 'disabled',
		caret: 'hide'
	});
	await copyForWebsite(app.page, locale, name);
}

for (const locale of LOCALES) {
	const say = CONTENT[locale];

	test.describe(locale, () => {
		test('1-whisper', async ({ page }) => {
			const app = await open(page, locale, SUBTITLES, { prepare: WHISPER_READY });
			await start(app, app.t.preflight.start.subtitles, ['system']);
			await levels(app, ['system']);
			await at(page, 40);
			for (const [i, text] of say.talk.entries())
				await app.core.emit('caption', caption('system', 4 + i * 9, text));
			await press(page, 'button', app.t.rail.stop);
			await app.core.emit('status', { state: 'idle' });
			await expect(
				page.getByRole('button', { name: app.t.preflight.start.subtitles })
			).toBeVisible();
			// The Mac's window is shorter: past the profiles, to where the engine is in view.
			if (onMac()) await scrollToTop(page, app.t.rail.step.whatToShow);
			await shoot(app, locale, '1-whisper');
		});

		test('2-overlay', async ({ page }) => {
			if (!onMac()) await copyForWebsite(page, locale, '2-overlay');
			test.skip(!onMac(), 'taken by hand on Windows');
			// The overlay's own window, see-through where the app leaves it so, then laid over the
			// slide where macOS would show it.
			const strip = { x: 84, y: 566, width: 1112, height: 176 };
			await page.setViewportSize({ width: strip.width, height: strip.height });
			const core = await FakeCore.install(page, 'overlay');
			await page.addInitScript(() => {
				localStorage.setItem('overlay.captionLayout', 'stable');
				localStorage.setItem('overlay.scrimOpacity', '0.92');
				localStorage.setItem('overlay.fontSize', '34');
			});
			await page.goto('/overlay/');
			await core.emit('status', { state: 'running', origin: 'system' });
			for (const [i, text] of say.slide.captions.entries())
				await core.emit('caption', caption('system', 10 + i * 9, text));
			await expect(page.locator('.captions')).toContainText(say.slide.captions[1].slice(-12));
			await page.evaluate(() => document.fonts.ready);
			const overlay = await page.screenshot({ omitBackground: true, animations: 'disabled' });

			await page.setViewportSize({ width: 1280, height: 800 });
			await page.goto('about:blank');
			await page.setContent(slide(say.slide, overlay.toString('base64'), strip));
			await page.locator('img').evaluate((img: HTMLImageElement) => img.decode());
			await page.screenshot({ path: file(locale, '2-overlay') });
			await copyForWebsite(page, locale, '2-overlay');
		});

		/** A Gemini session on system audio in two caption languages, under way. */
		async function bilingual(page: Page) {
			const app = await open(
				page,
				locale,
				translation(locale, { secondTargetLanguage: say.second.code }),
				{ prepare: HAS_KEY }
			);
			await start(app, app.t.preflight.start.translate, ['system']);
			await at(page, 168);
			for (const [i, sourceText] of say.spoken.talk.slice(0, 3).entries()) {
				const live = i === 2;
				const seconds = 140 + i * 9;
				// A sentence still being spoken has no full stop yet.
				const words = (text: string) => (live ? text.replace(/\.$/, '') : text);
				const first = caption('system', seconds, words(say.talk[i]), {
					sourceText: words(sourceText),
					final: !live
				});
				await app.core.emit('caption', first);
				await app.core.emit('caption', { ...first, lane: 1, text: words(say.second.talk[i]) });
			}
			await levels(app, ['system']);
			return app;
		}

		test('3-bilingual', async ({ page }) => {
			await shoot(await bilingual(page), locale, '3-bilingual');
		});

		test('4-engines-glossary', async ({ page }) => {
			const app = await open(
				page,
				locale,
				translation(locale, {
					secondTargetLanguage: say.second.code,
					glossary: [
						'UNESCO',
						'Université Joseph Ki-Zerbo',
						'IWAC',
						'Ouagadougou',
						'Bayreuth',
						'DAAD'
					]
				}),
				{ prepare: HAS_KEY }
			);
			const terms = page.getByRole('button', { name: startsWith(app.t.rail.glossary.heading) });
			if ((await terms.getAttribute('aria-expanded')) === 'false')
				await terms.dispatchEvent('click');
			await expect(terms).toHaveAttribute('aria-expanded', 'true');
			// The engines and the list both, which only fit with the second language folded away.
			const second = page.getByRole('button', { name: startsWith(app.t.language.second) });
			if ((await second.getAttribute('aria-expanded')) === 'true')
				await second.dispatchEvent('click');
			await scrollToTop(page, app.t.rail.step.engine, onMac() ? 4 : 12);
			await shoot(app, locale, '4-engines-glossary');
		});

		test('5-transcript-markers', async ({ page }) => {
			const app = await open(page, locale, translation(locale, { source: 'both' }), {
				prepare: HAS_KEY,
				stored: { 'transcript.exportFormat': 'srt' }
			});
			const { t, core } = app;
			await start(app, t.preflight.start.translate, ['system', 'microphone']);
			await at(page, 60);
			for (const [i, text] of say.talk.entries())
				await core.emit(
					'caption',
					caption('system', 10 + i * 9, text, { sourceText: say.spoken.talk[i] })
				);
			await press(page, 'tab', t.stage.view.transcript);
			await at(page, 95);
			await press(page, 'button', t.marker.add);
			await page.getByLabel(t.marker.field).fill(say.marker);
			await page.getByLabel(t.marker.field).press('Enter');
			await at(page, 114);
			await core.emit(
				'caption',
				caption('microphone', 98, say.question.caption, { sourceText: say.question.spoken })
			);
			await core.emit(
				'caption',
				caption('system', 104, say.answer.caption, { sourceText: say.answer.spoken })
			);
			await press(page, 'button', t.transcript.exportMenu);
			await press(page, 'button', t.transcript.find.open);
			await page.getByLabel(t.transcript.find.field).fill(say.find);
			await press(page, 'button', t.overlayNotice.openLabel);
			await page.getByLabel(t.overlayNotice.field).fill(say.notice);
			// The whole notice form; on the Mac's shorter window, without the meters above it.
			await scrollToTop(page, onMac() ? t.overlayControls.heading : t.rail.arriving);
			await levels(app, ['system', 'microphone']);
			await shoot(app, locale, '5-transcript-markers');
		});

		test('6-zoom-captions', async ({ page }) => {
			const app = await bilingual(page);
			await press(page, 'button', app.t.zoom.button);
			await expect(page.getByRole('dialog', { name: app.t.zoom.title })).toBeVisible();
			await page
				.getByLabel(app.t.zoom.link)
				.fill('https://wmcc.zoom.us/closedcaption?id=0&ns=U3RvcmU&expire=0&signature=example');
			await shoot(app, locale, '6-zoom-captions');
		});

		const settings = (
			page: Page,
			more: Record<string, string> = {},
			core?: (c: FakeCore) => void
		) =>
			open(page, locale, SUBTITLES, {
				prepare(c) {
					WHISPER_READY(c);
					core?.(c);
				},
				stored: more
			});

		test('7-appearance', async ({ page }) => {
			const app = await settings(page, {
				'overlay.scrimOpacity': '0.92',
				// Without saved positions the whole tab is in view.
				'overlay.presets': '[]'
			});
			await openSettings(app, app.t.design.captions);
			await shoot(app, locale, '7-appearance');
		});

		test('8-reading', async ({ page }) => {
			const app = await settings(page, {
				'overlay.captionLayout': 'stable',
				'overlay.cleanSpeech': 'true',
				'overlay.showOriginal': 'true'
			});
			await openSettings(app, app.t.design.reading);
			await shoot(app, locale, '8-reading');
		});

		test('9-history', async ({ page }) => {
			const app = await settings(page, { 'transcript.historyEnabled': 'true' }, (core) =>
				core.handle('list_history', () => history(locale))
			);
			await openSettings(app, app.t.history.heading);
			await press(page, 'button', startsWith(say.sessions[0]));
			await shoot(app, locale, '9-history');
		});

		test('10-app-settings', async ({ page }) => {
			const app = await settings(page, {
				'guard.idlePauseMinutes': '15',
				'guard.costWarningUsd': '5',
				'guard.durationWarningHours': '2'
			});
			await openSettings(app, app.t.design.app);
			await scrollToTop(page, app.t.window.heading, onMac() ? 26 : 12);
			await shoot(app, locale, '10-app-settings');
		});
	});
}

/** A plain slide on the talk, with the overlay window over it. */
function slide(
	{ title, subtitle, points }: (typeof CONTENT)[Locale]['slide'],
	overlay: string,
	{ x, y, width, height }: { x: number; y: number; width: number; height: number }
) {
	return `<!doctype html><style>
		body { margin: 0; padding: 78px 84px; background: #f7f8f4; color: #1f2a25;
			font: 30px/1.3 -apple-system, 'Segoe UI', Inter, sans-serif }
		header { margin-left: -31px; padding-left: 25px; border-left: 7px solid #12805c }
		h1 { margin: 0; font-size: 62px; line-height: 1.15; letter-spacing: -0.02em }
		p { margin: 12px 0 0; font-size: 27px; color: #66736d }
		ul { margin: 64px 0 0; padding-left: 32px }
		li { margin-bottom: 30px }
		li::marker { color: #12805c }
		img { position: fixed; left: ${x}px; top: ${y}px; width: ${width}px; height: ${height}px }
	</style>
	<header><h1>${title}</h1><p>${subtitle}</p></header>
	<ul>${points.map((point) => `<li>${point}</li>`).join('')}</ul>
	<img alt="" src="data:image/png;base64,${overlay}">`;
}
