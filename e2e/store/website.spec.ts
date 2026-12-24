// The pictures of the home page, in site/assets/app: the parts of the window a visitor is told
// about, close enough to be read, in each language of the site and in the app's two themes. A
// `-phone` one shows less, or a narrow window, where the app puts its columns on top of each other.
// And the picture that comes with a shared link, in site/assets/social-card.jpg and its two
// translations.
// `npm run screenshots:website`. The speech is the sample talk of the Store screenshots.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { SHOWN, TALK } from '../../site/content/talk';
import type { WhisperModelId, WhisperModelInfo } from '../../src/lib/types';
import {
	LOCALES,
	openSettings,
	press,
	settle,
	type Locale,
	type Operator,
	type Theme
} from '../style/operator';
import { CONTENT } from './content';
import { at, caption, HAS_KEY, levels, open, start, SUBTITLES, translation, webp } from './stage';

interface Box {
	x: number;
	y: number;
	width: number;
	height: number;
}

const WIDE = { width: 1200, height: 1000 };
const PHONE = { width: 420, height: 1400 };
/** Wider, for a part of the window whose text is large: in the page it is as large as the rest. */
const LARGE_PHONE = { width: 560, height: 1400 };
const THEMES: Theme[] = ['light', 'dark'];

const MODELS: WhisperModelInfo[] = (
	[
		['tiny', 32_152_673, false],
		['base', 59_707_625, true],
		['small', 190_085_487, true],
		['turbo', 574_041_195, false]
	] as [WhisperModelId, number, boolean][]
).map(([id, bytes, installed]) => ({
	id,
	bytes,
	installed,
	downloading: false,
	downloadedBytes: 0,
	inUse: false
}));

async function box(part: Locator): Promise<Box> {
	const found = await part.boundingBox();
	if (!found) throw new Error('nothing to photograph');
	return found;
}
/** From the top of one part to the bottom of another, at the first one's width, with some of the
 *  ground around them. */
async function between(first: Locator, last: Locator, x: number, y = x): Promise<Box> {
	const [a, b] = [await box(first), await box(last)];
	return {
		x: a.x - x,
		y: a.y - y,
		width: a.width + 2 * x,
		height: b.y + b.height - a.y + 2 * y
	};
}

const rail = (page: Page) => page.locator('aside.rail');

for (const locale of LOCALES)
	for (const theme of THEMES)
		test.describe(`${locale} ${theme}`, () => {
			const say = CONTENT[locale];

			async function save(app: Operator, name: string, clip: Box) {
				await settle(app);
				await app.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
				const png = await app.page.screenshot({ clip, animations: 'disabled', caret: 'hide' });
				const path = `site/assets/app/${locale}/${name}-${theme}.webp`;
				mkdirSync(dirname(path), { recursive: true });
				writeFileSync(path, await webp(app.page, png));
			}

			const offline = (page: Page) =>
				open(page, locale, SUBTITLES, {
					theme,
					stored: { 'overlay.presets': '[]' },
					prepare(core) {
						core.handle('whisper_models', () => MODELS);
						core.handle('choose_recording', () => ({
							name: 'interview.m4a',
							durationMs: 2_710_000
						}));
					}
				});

			test('setup', async ({ page }) => {
				const app = await offline(page);
				await save(app, 'setup', { x: 0, y: 0, width: WIDE.width, height: 740 });
				await page.setViewportSize(PHONE);
				await save(app, 'setup-phone', { x: 0, y: 0, width: PHONE.width, height: 505 });
			});

			test('engines', async ({ page }) => {
				await page.setViewportSize({ width: WIDE.width, height: 1700 });
				const app = await offline(page);
				const step = rail(page).locator('section').nth(3);
				await save(app, 'engines', await between(step, step, 24, 12));
				await save(app, 'engines-phone', await between(step, step.locator('.engines'), 24, 12));
			});

			test('languages', async ({ page }) => {
				const app = await open(
					page,
					locale,
					translation(locale, { secondTargetLanguage: say.second.code }),
					{ prepare: HAS_KEY, theme }
				);
				await start(app, app.t.preflight.start.translate, ['system']);
				await at(page, 168);
				for (const [i, sourceText] of say.spoken.talk.slice(0, 3).entries()) {
					const live = i === 2;
					const words = (text: string) => (live ? text.replace(/\.$/, '') : text);
					const first = caption('system', 140 + i * 9, words(say.talk[i]), {
						sourceText: words(sourceText),
						final: !live
					});
					await app.core.emit('caption', first);
					await app.core.emit('caption', { ...first, lane: 1, text: words(say.second.talk[i]) });
				}
				await levels(app, ['system']);
				const parts = [page.locator('.stage-head'), page.locator('.turn-text').last()] as const;
				await save(app, 'languages', await between(...parts, 24, 14));
				await page.setViewportSize(LARGE_PHONE);
				await save(app, 'languages-phone', await between(...parts, 16));
			});

			test('transcript and running session', async ({ page }) => {
				const app = await open(page, locale, translation(locale, { source: 'both' }), {
					prepare: HAS_KEY,
					theme,
					stored: { 'transcript.exportFormat': 'docx', 'transcript.exportTimes': 'true' }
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
				await at(page, 114);
				await press(page, 'button', t.marker.add);
				await page.getByLabel(t.marker.field).fill(say.marker);
				await page.getByLabel(t.marker.field).press('Enter');
				await at(page, 131);
				await core.emit('caption', caption('microphone', 118, say.question.caption));
				await core.emit('caption', caption('system', 125, say.answer.caption));
				await levels(app, ['microphone', 'system']);
				await press(page, 'button', t.transcript.exportMenu);
				const parts = [page.locator('.monitor .head'), page.locator('.log li').last()] as const;
				await save(app, 'transcript', await between(...parts, 24));
				await page.setViewportSize(PHONE);
				await press(page, 'button', t.transcript.exportMenu);
				// The buttons above it end close to its first line.
				const log = await between(page.locator('.log'), parts[1], 16, 8);
				await save(app, 'transcript-phone', { ...log, height: log.height + 6 });
				await page.setViewportSize(WIDE);
				const column = await box(rail(page));
				const downTo = async (part: Locator) => {
					const last = await box(part);
					return { ...column, height: last.y + last.height + 14 - column.y };
				};
				const notice = rail(page).getByRole('button', { name: t.overlayNotice.openLabel });
				await save(app, 'running', await downTo(notice));
				await save(app, 'running-phone', await downTo(rail(page).locator('.cost-card')));
			});

			test('recording', async ({ page }) => {
				const app = await offline(page);
				await press(page, 'button', app.t.recording.open);
				const dialog = page.getByRole('dialog', { name: app.t.recording.title });
				await expect(dialog).toBeVisible();
				await save(app, 'recording', await box(dialog));
			});

			test('appearance', async ({ page }) => {
				const app = await offline(page);
				await openSettings(app, app.t.design.captions);
				const dialog = page.getByRole('dialog', { name: app.t.settings.heading });
				// Down to the contrast it measures: what follows is about the place of the overlay.
				const top = async (last: Locator) => {
					const [whole, end] = [await box(dialog), await box(last)];
					return { ...whole, height: end.y + end.height + 10 - whole.y };
				};
				await save(app, 'appearance', await top(dialog.locator('.preview').last()));
				await page.setViewportSize(PHONE);
				await save(app, 'appearance-phone', await top(dialog.getByRole('combobox').first()));
			});
		});

for (const locale of LOCALES)
	test(`shared link ${locale}`, async ({ browser }) => {
		const page = await browser.newPage({
			viewport: { width: 1200, height: 630 },
			deviceScaleFactor: 1
		});
		await page.setContent(card(locale));
		await page.evaluate(() => document.fonts.ready);
		const name = locale === 'en' ? 'social-card' : `social-card-${locale}`;
		await page.screenshot({ path: `site/assets/${name}.jpg`, type: 'jpeg', quality: 88 });
		await page.close();
	});

/** The slide of the home page with its captions, large enough for a link's preview, over the
 *  app's name. */
function card(locale: Locale): string {
	const { spoken, captions } = SHOWN[locale];
	const font = readFileSync('site/assets/fonts/archivo-latin-wght-normal.woff2', 'base64');
	const logo = readFileSync('site/public/favicon.svg', 'utf8');
	const plots = readFileSync('site/content/plots.svg', 'utf8');
	return `<!doctype html><style>
		@font-face { font-family: Archivo; font-weight: 100 900;
			src: url(data:font/woff2;base64,${font}) }
		* { box-sizing: border-box; margin: 0 }
		body { height: 630px; background: #0e1013; font-family: Archivo }
		.slide { position: relative; height: 532px; padding: 54px 60px; overflow: hidden;
			background: #f4f1e8; color: #26301f }
		.slide svg { position: absolute; top: 0; right: 60px; width: 300px }
		h1 { font-size: 80px; font-weight: 700; line-height: 1; letter-spacing: -0.03em }
		h1 + p { margin-top: 18px; color: #55604a; font-size: 30px }
		.strip { position: absolute; inset: auto 40px 28px; display: grid; gap: 14px;
			padding: 38px 40px 28px; color: #fff; font-size: 41px; font-weight: 600; line-height: 1.2;
			background: linear-gradient(to top, rgb(10 11 14 / 0.94) calc(100% - 26px), transparent) }
		.strip p { text-wrap: pretty }
		footer { display: flex; align-items: center; gap: 18px; height: 98px; padding-inline: 60px;
			color: #f2f4f7; font-size: 34px; font-weight: 640; letter-spacing: -0.01em }
		footer svg { width: 52px; height: 52px }
		footer span { margin-left: auto; color: #a9b1bd; font-size: 28px; font-weight: 450 }
	</style>
	<div class="slide">
		${plots}
		<h1>${TALK[spoken].title}</h1>
		<p>${TALK[spoken].subtitle}</p>
		<div class="strip">${captions.map((it) => `<p>${TALK[it].captions[0]}</p>`).join('')}</div>
	</div>
	<footer>${logo} Live Translation &amp; Subtitles <span>Windows, Mac, Linux</span></footer>`;
}
