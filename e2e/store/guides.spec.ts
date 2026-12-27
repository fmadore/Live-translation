// The pictures of the user guides (`docs/assets/guides`): the real interface in English, on
// Windows, over the same stand-in for the core as the Stores' screenshots. Each picture is one
// test, named as its file, and shows only the part its guide speaks of. The guides name the one
// in the Light theme; the public site shows a visitor in the dark the one with `-dark` after its
// name.

import { writeFileSync } from 'node:fs';
import { expect, test, type Locator, type Page } from '@playwright/test';
import type { WhisperModelId, WhisperModelInfo } from '../../src/lib/types';
import { FakeCore } from '../style/fakeCore';
import { openSettings, press, settle, startsWith, type Operator } from '../style/operator';
import { CONTENT } from './content';
import {
	at,
	caption,
	HAS_KEY,
	history,
	levels,
	open,
	scrollToTop,
	setTheme,
	start,
	SUBTITLES,
	translation,
	webp,
	WHISPER_READY
} from './stage';

const say = CONTENT.en;

interface Box {
	x: number;
	y: number;
	width: number;
	height: number;
}

async function save(page: Page, clip?: Box) {
	const png = await page.screenshot({ clip, animations: 'disabled', caret: 'hide' });
	const name = test.info().title + (setTheme() === 'dark' ? '-dark' : '');
	writeFileSync(`docs/assets/guides/${name}.webp`, await webp(page, png));
}

async function shoot(app: Operator, clip: () => Promise<Box>) {
	await settle(app);
	// No focus ring: the window is shown as a mouse leaves it.
	await app.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
	await save(app.page, await clip());
}

const box = async (part: Locator): Promise<Box> => {
	const found = await part.boundingBox();
	if (!found) throw new Error('nothing to show');
	return found;
};

/** As wide as `column`, from the top of `first` to the bottom of `last`. */
async function between(column: Locator, first: Locator, last: Locator, margin = 14): Promise<Box> {
	const [{ x, width }, top, bottom] = await Promise.all([box(column), box(first), box(last)]);
	const y = Math.max(0, top.y - margin);
	return { x, y, width, height: bottom.y + bottom.height + margin - y };
}

/** Tall enough for a whole column, so that nothing has to be scrolled to. */
const tall = (page: Page) => page.setViewportSize({ width: 1200, height: 2000 });

const rail = (page: Page) => page.locator('aside.rail');
const section = (page: Page, heading: string) =>
	rail(page).locator('section', { has: page.getByRole('heading', { name: heading }) });
const dialog = (page: Page, name: string) => page.getByRole('dialog', { name });

const model = (id: WhisperModelId, bytes: number, installed: boolean): WhisperModelInfo => ({
	id,
	bytes,
	installed,
	downloading: false,
	downloadedBytes: 0,
	inUse: false
});

test('whisper-download', async ({ page }) => {
	const app = await open(
		page,
		'en',
		{ ...SUBTITLES, whisperModel: 'base' },
		{ prepare: (core) => core.handle('whisper_models', () => [model('base', 59_707_625, false)]) }
	);
	const heading = page.getByRole('heading', { name: app.t.preflight.headingBlocked });
	await shoot(app, () => between(page.locator('main.stage'), heading, page.locator('.checklist')));
});

/** *Test this computer*, once it is done: a laptop whose graphics processor helps. */
test('computer-test', async ({ page }) => {
	await tall(page);
	/** The seconds for the 20.8-second recording, on the processor and on the other one. */
	const TIMES: Partial<Record<WhisperModelId, [number, number]>> = {
		base: [2.6, 2],
		small: [9.4, 4.4],
		turbo: [25, 12.1]
	};
	const timed = (seconds: number) => ({ audioMs: 20_800, tookMs: seconds * 1000 });
	const app = await open(
		page,
		'en',
		{ ...SUBTITLES, whisperModel: 'base' },
		{
			prepare(core) {
				core.handle('whisper_models', () => [
					model('base', 59_707_625, true),
					model('small', 190_085_487, true),
					model('turbo', 574_041_195, true),
					model('cohere', 1_404_711_296, false)
				]);
				core.handle('test_whisper_model', (args) => {
					const [processor, graphics] = TIMES[args.model as WhisperModelId]!;
					return {
						processor: timed(processor),
						graphics: { timed: timed(graphics), device: 'Intel(R) Arc(TM) Graphics', right: true },
						threads: 6,
						busy: false
					};
				});
			}
		}
	);
	const { computerTest } = app.t;
	await press(page, 'button', computerTest.test);
	const threads = page.getByText(computerTest.threads(6));
	await expect(threads).toBeVisible();
	const button = page.getByRole('button', { name: computerTest.test });
	await shoot(app, () => between(rail(page), button, threads, 10));
});

test('application-capture', async ({ page }) => {
	await tall(page);
	const app = await open(
		page,
		'en',
		{ ...SUBTITLES, systemCapture: { kind: 'application', process: null } },
		{
			prepare(core) {
				WHISPER_READY(core);
				core.handle('list_applications', () => ({
					supported: true,
					applications: [
						{ process: { pid: 4120, createdAt: '1' }, name: 'Firefox' },
						{ process: { pid: 5236, createdAt: '1' }, name: 'Zoom Workplace' }
					]
				}));
			}
		}
	);
	await page.getByLabel(app.t.applications.choose).selectOption({ index: 2 });
	const step = section(page, app.t.rail.step.whereFrom);
	await shoot(app, () => between(rail(page), step, step));
});

/** *Transcribe a recording*, with a file chosen. */
async function recording(page: Page) {
	const app = await open(page, 'en', SUBTITLES, {
		prepare(core) {
			core.handle('whisper_models', () => [
				model('base', 59_707_625, true),
				model('small', 190_085_487, true),
				model('turbo', 574_041_195, false)
			]);
			core.handle('choose_recording', () => ({
				name: 'Community gardens — annual seminar.m4a',
				durationMs: 2_710_000
			}));
		}
	});
	await press(page, 'button', app.t.recording.open);
	await expect(dialog(page, app.t.recording.title)).toBeVisible();
	return app;
}

test('recording', async ({ page }) => {
	const app = await recording(page);
	await shoot(app, () => box(dialog(page, app.t.recording.title)));
});

test('recording-progress', async ({ page }) => {
	const app = await recording(page);
	const { core, t } = app;
	await press(page, 'button', t.recording.start);
	await expect.poll(() => core.callsTo('start_session').length).toBe(1);
	await core.emit('status', { state: 'connecting', origin: 'system' });
	await core.emit('status', { state: 'running', origin: 'system' });
	for (const [i, text] of say.talk.entries())
		await core.emit('caption', caption('system', 4 + i * 9, text));
	for (const [seconds, reachedMs] of [
		[60, 400_000],
		[150, 1_065_000]
	]) {
		await at(page, seconds);
		await core.emit('whisper-progress', {
			origin: 'system',
			pendingMs: 28_000,
			finalizing: false,
			reachedMs
		});
	}
	const progress = page.getByRole('region', { name: app.t.source.recording });
	const text = page.getByText(say.talk[3]);
	await shoot(app, () => between(page.locator('main.stage'), progress, text));
});

test('language-picker', async ({ page }) => {
	await tall(page);
	const app = await open(page, 'en', translation('en'), { prepare: HAS_KEY });
	const languages = rail(page).locator('[role="combobox"]').first();
	await languages.focus();
	await languages.fill('eng');
	await settle(app);
	const step = section(page, app.t.rail.step.roomReads);
	await save(page, await between(rail(page), step, step));
});

test('names-and-terms', async ({ page }) => {
	await tall(page);
	const app = await open(
		page,
		'en',
		translation('en', {
			glossary: ['UNESCO', 'Université Joseph Ki-Zerbo', 'IWAC', 'Ouagadougou', 'Bayreuth', 'DAAD']
		}),
		{ prepare: HAS_KEY }
	);
	const terms = page.getByRole('button', { name: startsWith(app.t.rail.glossary.heading) });
	if ((await terms.getAttribute('aria-expanded')) === 'false') await terms.dispatchEvent('click');
	await expect(terms).toHaveAttribute('aria-expanded', 'true');
	const step = section(page, app.t.rail.step.roomReads);
	await shoot(app, () => between(rail(page), step, step));
});

test('overlay-positions-notice', async ({ page }) => {
	await tall(page);
	const app = await open(page, 'en', translation('en', { source: 'both' }), { prepare: HAS_KEY });
	await start(app, app.t.preflight.start.translate, ['system', 'microphone']);
	await levels(app, ['system', 'microphone']);
	await press(page, 'button', app.t.overlayNotice.openLabel);
	await page.getByLabel(app.t.overlayNotice.field).fill(say.notice);
	const heading = page.getByRole('heading', {
		name: app.t.overlayControls.heading,
		exact: true
	});
	const last = page.getByRole('button', { name: startsWith(app.t.overlayControls.captionStyle) });
	await shoot(app, () => between(rail(page), heading, last));
});

test('transcript-marker', async ({ page }) => {
	const app = await open(page, 'en', translation('en', { source: 'both' }), { prepare: HAS_KEY });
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
	await core.emit('caption', caption('system', 125, say.answer.caption, { final: false }));
	await press(page, 'button', t.transcript.exportMenu);
	const stage = page.locator('main.stage');
	const last = page.getByText(say.answer.caption);
	await shoot(app, async () => {
		const shown = await between(stage, stage, last, 24);
		return { ...shown, y: shown.y + 24, height: shown.height - 24 };
	});
});

test('transcript-history', async ({ page }) => {
	const app = await open(page, 'en', SUBTITLES, {
		prepare(core) {
			WHISPER_READY(core);
			core.handle('list_history', () => history('en'));
		},
		stored: { 'transcript.historyEnabled': 'true' }
	});
	await openSettings(app, app.t.history.heading);
	await press(page, 'button', startsWith(say.sessions[0]));
	// Down to the end of the captions: the original speech under them does not fit.
	const original = page.getByText(say.spoken.talk[0]).last();
	await shoot(app, async () => {
		const all = await box(dialog(page, app.t.settings.heading));
		return { ...all, height: (await box(original)).y - all.y };
	});
});

test('reading-settings', async ({ page }) => {
	const app = await open(page, 'en', SUBTITLES, {
		prepare: WHISPER_READY,
		stored: { 'overlay.captionLayout': 'stable', 'overlay.cleanSpeech': 'true' }
	});
	await openSettings(app, app.t.design.reading);
	const words = page.locator('.fillers .chip-list input');
	await shoot(app, async () => {
		const all = await box(dialog(page, app.t.settings.heading));
		const last = await box(words);
		return { ...all, height: last.y + last.height + 7 - all.y };
	});
});

test('spending-guard', async ({ page }) => {
	const app = await open(page, 'en', SUBTITLES, {
		prepare: WHISPER_READY,
		stored: {
			'guard.idlePauseMinutes': '15',
			'guard.costWarningUsd': '5',
			'guard.durationWarningHours': '2'
		}
	});
	await openSettings(app, app.t.design.app);
	await scrollToTop(page, app.t.guard.heading);
	const guard = page.locator('.rail-section', {
		has: page.getByRole('heading', { name: app.t.guard.heading })
	});
	await shoot(app, async () => {
		const { x, width } = await box(dialog(page, app.t.settings.heading));
		const { y, height } = await box(guard);
		return { x: x + 8, y: y - 8, width: width - 16, height: height + 24 };
	});
});

test('zoom-captions-dialog', async ({ page }) => {
	await page.setViewportSize({ width: 1200, height: 1000 });
	const app = await open(
		page,
		'en',
		translation('en', { source: 'both', secondTargetLanguage: 'fr' }),
		{ prepare: HAS_KEY }
	);
	await start(app, app.t.preflight.start.translate, ['system', 'microphone']);
	await press(page, 'button', app.t.zoom.button);
	const zoom = dialog(page, app.t.zoom.title);
	await expect(zoom).toBeVisible();
	await page
		.getByLabel(app.t.zoom.link)
		.fill('https://wmcc.zoom.us/closedcaption?id=0&ns=U3RvcmU&expire=0&signature=example');
	await shoot(app, () => box(zoom));
});

/** The overlay's own window, `height` pixels high. */
async function overlay(page: Page, height: number, stored: Record<string, string>) {
	await page.setViewportSize({ width: 1280, height });
	await page.addInitScript((pairs) => {
		for (const [key, value] of Object.entries(pairs)) localStorage.setItem(key, value);
	}, stored);
}

/** The overlay as it is over a light slide, whatever the theme of the other window. */
async function shootOverSlide(page: Page) {
	await page.evaluate(() => document.fonts.ready);
	const { width, height } = page.viewportSize()!;
	const strip = await page.screenshot({ omitBackground: true, animations: 'disabled' });
	await page.setViewportSize({ width: width + 80, height: height + 64 });
	await page.goto('about:blank');
	await page.setContent(
		`<body style="margin: 32px 40px; background: #f3f1ea"><img alt="" width="${width}" src="data:image/png;base64,${strip.toString('base64')}">`
	);
	await page.locator('img').evaluate((img: HTMLImageElement) => img.decode());
	await save(page);
}

const ONCE = 'the overlay has no theme';

test('stable-reading-overlay', async ({ page }) => {
	test.skip(setTheme() === 'dark', ONCE);
	const core = await FakeCore.install(page, 'overlay');
	await overlay(page, 204, {
		'overlay.captionLayout': 'stable',
		'overlay.scrimOpacity': '0.92',
		'overlay.fontSize': '34'
	});
	await page.goto('/overlay/');
	await core.emit('status', { state: 'running', origin: 'system' });
	for (const [i, text] of say.slide.captions.entries())
		await core.emit('caption', caption('system', 10 + i * 9, text));
	await expect(page.locator('.captions')).toContainText(say.slide.captions[1].slice(-12));
	await shootOverSlide(page);
});

test('two-languages-overlay', async ({ page }) => {
	test.skip(setTheme() === 'dark', ONCE);
	// Four rows, from the captions the page shows by itself where there is no core.
	await overlay(page, 270, { 'overlay.fontSize': '34' });
	await page.goto('/overlay/?language=bilingual-both');
	await expect(page.locator('.captions .name')).toHaveText(['Remote', 'Room']);
	await shootOverSlide(page);
});
