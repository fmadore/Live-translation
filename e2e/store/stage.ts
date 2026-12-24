// The operator window as the pictures show it, for the Stores (`screenshots.spec.ts`) and for the
// guides (`guides.spec.ts`): the real interface over the style suite's stand-in for the core, a
// session's clock and captions, and the picture as WebP.

import { expect, test, type Page } from '@playwright/test';
import type { Caption, Origin, StartOptions } from '../../src/lib/types';
import type { FakeCore } from '../style/fakeCore';
import { openWindow, press, type Locale, type Operator, type Theme } from '../style/operator';
import { CONTENT } from './content';

const START = new Date('2026-12-22T17:00:00Z');

export const WHISPER_READY = (core: FakeCore) =>
	core.handle('whisper_models', () => [
		{
			id: 'small',
			bytes: 190_085_487,
			installed: true,
			downloading: false,
			downloadedBytes: 0,
			inUse: false
		}
	]);

/** Whether this is the Mac App Store's set. */
export const onMac = () => test.info().project.name === 'mac';

/** The app's theme in this set of pictures. */
export const setTheme = (): Theme =>
	test.info().project.use.colorScheme === 'light' ? 'light' : 'dark';

export const HAS_KEY = (core: FakeCore) => core.handle('has_api_key', () => true);

export const SUBTITLES: Partial<StartOptions> = {
	mode: 'transcribe',
	provider: 'whisper',
	whisperModel: 'small',
	source: 'system'
};

export function translation(
	locale: Locale,
	more: Partial<StartOptions> = {}
): Partial<StartOptions> {
	return {
		mode: 'translate',
		provider: 'gemini',
		source: 'system',
		targetLanguage: locale,
		...more
	};
}

export function open(
	page: Page,
	locale: Locale,
	options: Partial<StartOptions>,
	{
		prepare,
		stored,
		theme = setTheme()
	}: {
		prepare?: (core: FakeCore) => void;
		stored?: Record<string, string>;
		theme?: Theme;
	} = {}
): Promise<Operator> {
	const [first, second] = CONTENT[locale].positions;
	return openWindow(page, {
		locale,
		theme,
		now: START,
		prepare(core) {
			// The Mac App Store build offers no link to a donation page (App Review 3.1.1).
			if (onMac()) core.handle('support_link_allowed', () => false);
			prepare?.(core);
		},
		stored: {
			'session.options': JSON.stringify(options),
			'overlay.placed': 'true',
			'overlay.presets': JSON.stringify([
				{ id: '1', name: first, placement: { x: 160, y: 860, width: 1600, height: 180 } },
				{ id: '2', name: second, placement: { x: 160, y: 40, width: 1600, height: 180 } }
			]),
			'privacy.aiConsent': JSON.stringify(['Gemini']),
			...stored
		}
	});
}

/** Move the session's clock, and wait for the timer to show it: the cost estimate and the
 *  markers read it too. */
export async function at(page: Page, seconds: number) {
	await page.clock.setFixedTime(new Date(START.getTime() + seconds * 1000));
	const shown = [Math.floor(seconds / 60), seconds % 60].map((n) => String(n).padStart(2, '0'));
	await expect(page.locator('header')).toContainText(shown.join(':'));
}

export async function start({ page, core, t }: Operator, name: string, origins: Origin[]) {
	await press(page, 'button', name);
	await expect.poll(() => core.callsTo('start_session').length).toBe(1);
	for (const origin of origins) {
		await core.emit('status', { state: 'connecting', origin });
		await core.emit('status', { state: 'running', origin });
	}
	await expect(page.getByRole('button', { name: t.rail.stop })).toBeVisible();
}

const LEVELS = { system: { rms: 0.32, peak: 0.5 }, microphone: { rms: 0.1, peak: 0.2 } };

export async function levels({ core }: Operator, origins: Origin[]) {
	for (const source of origins) await core.emit('audio-level', { source, ...LEVELS[source] });
}

let turn = 0;
export function caption(
	origin: Origin,
	seconds: number,
	text: string,
	more: Partial<Caption> = {}
) {
	return {
		turnId: ++turn,
		origin,
		lane: 0,
		final: true,
		startMs: seconds * 1000,
		endMs: (seconds + 6) * 1000,
		sourceText: '',
		text,
		...more
	} satisfies Caption;
}

/** Scroll the column or dialog the heading is in until it stands just below the top edge. */
export const scrollToTop = (page: Page, heading: string, margin = 12) =>
	page.getByRole('heading', { name: heading, exact: true }).evaluate((el, px) => {
		el.style.scrollMarginTop = `${px}px`;
		el.scrollIntoView({ block: 'start', behavior: 'instant' });
	}, margin);

/** A PNG picture as WebP, which takes well under half the bytes. */
export async function webp(page: Page, png: Buffer): Promise<Buffer> {
	const blank = await page.context().newPage();
	const data = await blank.evaluate(async (source) => {
		const image = new Image();
		image.src = `data:image/png;base64,${source}`;
		await image.decode();
		const canvas = document.createElement('canvas');
		canvas.width = image.naturalWidth;
		canvas.height = image.naturalHeight;
		canvas.getContext('2d')?.drawImage(image, 0, 0);
		return canvas.toDataURL('image/webp', 0.86).split(',')[1];
	}, png.toString('base64'));
	await blank.close();
	return Buffer.from(data, 'base64');
}

/** Three saved sessions, in the log format `history.ts` writes. */
export function history(locale: Locale) {
	const { sessions, talk, spoken, question, answer } = CONTENT[locale];
	const saved = [
		{ startedAt: '2026-12-10T17:00:00Z', minutes: 72, translated: true },
		{ startedAt: '2026-12-08T09:00:00Z', minutes: 65, translated: false },
		{ startedAt: '2026-12-04T14:30:00Z', minutes: 50, translated: true }
	];
	const lines = [
		...talk.map((text, i) => ({ text, sourceText: spoken.talk[i], origin: 'system' })),
		{ text: question.caption, sourceText: question.spoken, origin: 'microphone' },
		{ text: answer.caption, sourceText: answer.spoken, origin: 'system' }
	];
	return {
		removed: [],
		sessions: saved.map(({ startedAt, minutes, translated }, i) => {
			const id = `3f6c1a2e-8b4d-4c1e-9a7f-2d5e6b8c9a0${i}`;
			const endedAt = new Date(Date.parse(startedAt) + minutes * 60_000).toISOString();
			const contents = [
				{
					version: 2,
					id,
					title: sessions[i],
					startedAt,
					mode: translated ? 'translate' : 'transcribe',
					sourceLanguage: translated ? spoken.code : locale,
					targetLanguage: translated ? locale : null
				},
				...lines.map((line, n) => ({
					line: {
						id: n + 1,
						...line,
						sourceText: translated ? line.sourceText : '',
						startMs: 4000 + n * 9000,
						endMs: 10_000 + n * 9000
					}
				})),
				{ savedAt: endedAt, durationMs: minutes * 60_000, endedAt }
			]
				.map((record) => `${JSON.stringify(record)}\n`)
				.join('');
			return { id, length: contents.length, contents };
		})
	};
}
