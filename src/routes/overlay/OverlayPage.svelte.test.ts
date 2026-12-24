import { afterEach, expect, it, vi } from 'vitest';
import { render } from '@testing-library/svelte';
import { tick } from 'svelte';
import Page from './+page.svelte';
import type { Caption, OverlayConfig, OverlayStateMsg, StatusUpdate } from '#lib/types.js';

const handlers = vi.hoisted(() => ({
	caption: (_: Caption) => {},
	config: (_: OverlayConfig) => {},
	status: (_: StatusUpdate) => {}
}));
const reported = vi.hoisted(() => [] as OverlayStateMsg[]);
vi.mock('#lib/tauri.js', () => ({
	isTauri: () => true,
	api: {
		reportOverlayState: (state: OverlayStateMsg) => {
			reported.push(state);
			return Promise.resolve();
		},
		getOverlayPlacement: () => Promise.resolve({ x: 0, y: 0, width: 1280, height: 160 })
	},
	on: {
		caption: (callback: typeof handlers.caption) => {
			handlers.caption = callback;
			return Promise.resolve(() => {});
		},
		overlayConfig: (callback: typeof handlers.config) => {
			handlers.config = callback;
			return Promise.resolve(() => {});
		},
		status: (callback: typeof handlers.status) => {
			handlers.status = callback;
			return Promise.resolve(() => {});
		}
	}
}));

afterEach(() => {
	reported.length = 0;
	vi.useRealTimers();
	vi.unstubAllGlobals();
	localStorage.clear();
});

it('retains stable captions across pauses, cleans only displayed text, and clears on Stop', async () => {
	vi.useFakeTimers();
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	Object.defineProperty(document, 'fonts', {
		configurable: true,
		value: { ready: Promise.resolve(), addEventListener() {}, removeEventListener() {} }
	});
	localStorage.setItem('overlay.captionLayout', 'stable');
	const view = render(Page);
	await tick();
	handlers.config({ fontSize: 38, captionLayout: 'stable', cleanSpeech: true });
	const first: Caption = {
		turnId: 1,
		text: 'Um, hello.',
		sourceText: 'Euh, bonjour.',
		origin: 'system',
		final: true,
		startMs: 0,
		endMs: 1000
	};
	handlers.caption(first);
	await tick();
	expect(view.getByText('Hello.')).toBeTruthy();
	expect(first.text).toBe('Um, hello.');
	await vi.advanceTimersByTimeAsync(10000);
	await tick();
	expect(view.getByText('Hello.')).toBeTruthy();
	handlers.caption({ ...first, turnId: 2, text: 'Next sentence.' });
	await tick();
	expect(view.getByText('Hello. Next sentence.')).toBeTruthy();
	handlers.status({ state: 'idle' });
	await vi.advanceTimersByTimeAsync(4000);
	await tick();
	expect(view.container.querySelector('.captions')).toBeNull();
	view.unmount();
});

// Whisper's translate task returns English and no transcription of what was said. With the
// original speech switched on, such a caption is the caption alone: no empty second line.
it('shows no original line for a translation that has none, and one for a translation that has', async () => {
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	Object.defineProperty(document, 'fonts', {
		configurable: true,
		value: { ready: Promise.resolve(), addEventListener() {}, removeEventListener() {} }
	});
	const view = render(Page);
	await tick();
	handlers.config({ fontSize: 38, captionLayout: 'compact', showOriginal: true });
	const english: Caption = {
		turnId: 1,
		text: 'We begin.',
		sourceText: '',
		origin: 'system',
		final: true,
		startMs: 0,
		endMs: 1000
	};
	handlers.caption(english);
	await tick();
	// Fitted text is laid out by measurement, which jsdom cannot do: the structure is the test.
	expect(view.container.querySelectorAll('.captions .row')).toHaveLength(1);
	expect(view.container.querySelector('.original')).toBeNull();
	handlers.config({
		fontSize: 38,
		showOriginal: true,
		captionLanguage: 'fr',
		trackLanguages: { system: null }
	});
	handlers.caption({ ...english, origin: 'microphone', text: 'Bonjour.' });
	await tick();
	expect(view.container.querySelector('.captions [dir="auto"][lang=""]')).toBeInTheDocument();
	expect(view.container.querySelector('.captions [dir="ltr"][lang="fr"]')).toBeInTheDocument();
	handlers.caption({ ...english, text: 'שלום.', detectedLanguage: 'he' });
	await tick();
	expect(view.container.querySelector('.captions [dir="rtl"][lang="he"]')).toBeInTheDocument();
	handlers.caption({ ...english, turnId: 2, text: 'Next.', sourceText: 'Ensuite.' });
	await tick();
	expect(view.container.querySelector('.original')).not.toBeNull();
	view.unmount();
});

it('restores caption expiry when leaving stable mode after its old timer elapsed', async () => {
	vi.useFakeTimers();
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	Object.defineProperty(document, 'fonts', {
		configurable: true,
		value: { ready: Promise.resolve(), addEventListener() {}, removeEventListener() {} }
	});
	localStorage.setItem('overlay.captionLayout', 'stable');
	const view = render(Page);
	await tick();
	handlers.caption({
		turnId: 1,
		text: 'A caption',
		sourceText: '',
		origin: 'system',
		final: true,
		startMs: 0,
		endMs: 1000
	});
	await tick();
	await vi.advanceTimersByTimeAsync(10000);
	handlers.config({ fontSize: 38, captionLayout: 'fit' });
	await tick();
	expect(view.container.querySelector('.captions')).not.toBeNull();
	await vi.advanceTimersByTimeAsync(4000);
	await tick();
	expect(view.container.querySelector('.captions')).toBeNull();
	view.unmount();
});

it('honors a custom hold time, in Stable reading for the last words of a session', async () => {
	vi.useFakeTimers();
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	Object.defineProperty(document, 'fonts', {
		configurable: true,
		value: { ready: Promise.resolve(), addEventListener() {}, removeEventListener() {} }
	});
	const view = render(Page);
	await tick();
	handlers.config({ fontSize: 38, captionLayout: 'fit', holdSeconds: 8, pace: 'steady' });
	const c: Caption = {
		startMs: 0,
		endMs: 1000,
		origin: 'system',
		turnId: 1,
		text: 'Final text',
		sourceText: 'Original',
		final: true
	};
	handlers.caption(c);
	await tick();
	expect(view.container.querySelector('.captions')).not.toBeNull();
	await vi.advanceTimersByTimeAsync(7999);
	await tick();
	expect(view.container.querySelector('.captions')).not.toBeNull();
	await vi.advanceTimersByTimeAsync(1);
	await tick();
	expect(view.container.querySelector('.captions')).toBeNull();
	handlers.config({ fontSize: 38, captionLayout: 'stable', pace: 'steady' });
	handlers.caption({ ...c, turnId: 2, final: false, text: 'Pending' });
	handlers.caption({ ...c, turnId: 2, final: false, text: 'Pending words' });
	handlers.status({ state: 'idle' });
	await vi.advanceTimersByTimeAsync(7999);
	await tick();
	expect(view.getByText('Pending words')).toBeTruthy();
	await vi.advanceTimersByTimeAsync(1);
	await tick();
	expect(view.container.querySelector('.captions')).toBeNull();
	expect(c.text).toBe('Final text');
	view.unmount();
});

it('starts from the stored word list and follows the lists the operator pushes', async () => {
	vi.useFakeTimers();
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	Object.defineProperty(document, 'fonts', {
		configurable: true,
		value: { ready: Promise.resolve(), addEventListener() {}, removeEventListener() {} }
	});
	// Stable reading paints text without measuring it, which jsdom cannot do.
	localStorage.setItem('overlay.captionLayout', 'stable');
	localStorage.setItem('overlay.cleanSpeech', 'true');
	localStorage.setItem('overlay.fillerWords', '["bah"]');
	const view = render(Page);
	await tick();
	const c: Caption = {
		turnId: 1,
		text: 'Bah, um, voilà.',
		sourceText: 'Bah, euh, voilà.',
		origin: 'system',
		final: true,
		startMs: 0,
		endMs: 1000
	};
	handlers.caption(c);
	await tick();
	expect(view.getByText('Um, voilà.')).toBeTruthy();
	// Validated on arrival: the phrase is dropped, and the duplicate collapses.
	handlers.config({
		fontSize: 38,
		captionLayout: 'stable',
		cleanSpeech: true,
		fillerWords: ['um', 'two words', 'BAH']
	});
	await tick();
	expect(view.getByText('Voilà.')).toBeTruthy();
	handlers.config({ fontSize: 38, captionLayout: 'stable', cleanSpeech: true, fillerWords: [] });
	await tick();
	expect(view.getByText('Bah, um, voilà.')).toBeTruthy();
	// A push without a usable list keeps the one in use.
	handlers.config({
		fontSize: 38,
		captionLayout: 'stable',
		cleanSpeech: true,
		fillerWords: 'um' as unknown as string[]
	});
	handlers.config({ fontSize: 38, captionLayout: 'stable', cleanSpeech: true });
	await tick();
	expect(view.getByText('Bah, um, voilà.')).toBeTruthy();
	expect(c).toMatchObject({ text: 'Bah, um, voilà.', sourceText: 'Bah, euh, voilà.' });
	view.unmount();
});

// The theme setting is the operator window's. The overlay's move-mode chrome sits over a slide
// nobody controls, so it keeps the dark tokens whatever the operator picked.
it('keeps the dark tokens when the operator picked the light theme', async () => {
	document.documentElement.removeAttribute('data-theme');
	localStorage.setItem('appearance.theme', 'light');
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	render(Page);
	await tick();
	expect(document.documentElement.hasAttribute('data-theme')).toBe(false);
});

// U5: an overlay that loads after the operator's first push would otherwise wait for the next
// change to learn its caption languages. It says when it can hear, and not before.
it('reports ready once its listeners are in place', async () => {
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	Object.defineProperty(document, 'fonts', {
		configurable: true,
		value: { ready: Promise.resolve(), addEventListener() {}, removeEventListener() {} }
	});
	const view = render(Page);
	await vi.waitFor(() => expect(reported).toEqual([{ ready: true }]));
	view.unmount();
});

// E2: every operator push carries the whole appearance, and a colour or backing drag pushes on
// every input event. Restarting the expiry timers on each one kept finished captions up for as
// long as the drag lasted.
it('keeps a caption to its hold time through pushes that do not change it', async () => {
	vi.useFakeTimers();
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	Object.defineProperty(document, 'fonts', {
		configurable: true,
		value: { ready: Promise.resolve(), addEventListener() {}, removeEventListener() {} }
	});
	const view = render(Page);
	await tick();
	const config: OverlayConfig = {
		fontSize: 38,
		captionLayout: 'fit',
		holdSeconds: 8,
		pace: 'immediate',
		scrimOpacity: 0.5
	};
	handlers.config(config);
	handlers.caption({
		startMs: 0,
		endMs: 1000,
		origin: 'system',
		turnId: 1,
		text: 'Final text',
		sourceText: '',
		final: true
	});
	await tick();
	await vi.advanceTimersByTimeAsync(5000);
	// A backing drag, three seconds before the caption is due to go.
	for (const scrimOpacity of [0.55, 0.6, 0.65]) handlers.config({ ...config, scrimOpacity });
	await vi.advanceTimersByTimeAsync(3000);
	await tick();
	expect(view.container.querySelector('.captions')).toBeNull();
	view.unmount();
});

/** A layout jsdom can do: a 1280 × 160 window whose caption probe wraps text at half an em a
 *  character and sets lines 1.34 em apart, at the size the stage hands its rows. Enough to run
 *  the real fitting search, which jsdom alone answers with nothing at all. */
function fakeStrip(width = 1280, height = 160) {
	vi.stubGlobal('innerWidth', width);
	vi.stubGlobal('innerHeight', height);
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	Object.defineProperty(document, 'fonts', {
		configurable: true,
		value: { ready: Promise.resolve(), addEventListener() {}, removeEventListener() {} }
	});
	const size = (el: Element) => {
		const stage = el.closest<HTMLElement>('.stage');
		const fs = parseFloat(stage?.style.getPropertyValue('--fs') ?? '') || 16;
		return el.closest('.original') ? fs * 0.6 : fs;
	};
	const regionWidth = width - 2 * 32;
	const clientWidth = vi
		.spyOn(HTMLElement.prototype, 'clientWidth', 'get')
		.mockImplementation(() => regionWidth);
	const rect = vi
		.spyOn(HTMLElement.prototype, 'getBoundingClientRect')
		.mockImplementation(function (this: HTMLElement) {
			const fs = size(this);
			const chars = this.classList.contains('probe') ? (this.textContent ?? '').length + 2 : 0;
			const lines = Math.ceil((chars * fs * 0.5) / regionWidth);
			return new DOMRect(0, 0, regionWidth, lines * fs * 1.34);
		});
	const realStyle = window.getComputedStyle.bind(window);
	vi.stubGlobal('getComputedStyle', (el: Element) => {
		const style = realStyle(el);
		if (!el.classList.contains('probe')) return style;
		return new Proxy(style, {
			get: (target, key) =>
				key === 'lineHeight' ? `${size(el) * 1.34}px` : Reflect.get(target, key, target)
		});
	});
	return () => {
		clientWidth.mockRestore();
		rect.mockRestore();
	};
}

const TRACKS = [
	{ origin: 'system', lane: 0 },
	{ origin: 'system', lane: 1 },
	{ origin: 'microphone', lane: 0 },
	{ origin: 'microphone', lane: 1 }
] as const;

/** The caption text each row shows, without its label or the hidden probe. */
function rowTexts(container: HTMLElement) {
	return Array.from(container.querySelectorAll('.captions .row')).map(
		(row) =>
			row.querySelector('.texts > .text-region > .line:not(.probe)')?.textContent?.trim() ?? ''
	);
}

// D1: both sources in two caption languages split the default 160 px strip four ways, 18 px a
// row against a 26.8 px line at the 20 px floor, and every row showed its label and no caption.
for (const { rows, original } of [
	{ rows: 3, original: false },
	{ rows: 4, original: false },
	{ rows: 4, original: true }
]) {
	it(`shows a caption in each of ${rows} rows of the default strip${original ? ' with the original on' : ''}`, async () => {
		const restore = fakeStrip();
		const view = render(Page);
		await tick();
		handlers.config({
			fontSize: 38,
			captionLayout: 'fit',
			pace: 'immediate',
			showOriginal: original,
			captionLanguage: 'fr',
			secondCaptionLanguage: 'de'
		});
		TRACKS.slice(0, rows).forEach(({ origin, lane }, i) =>
			handlers.caption({
				turnId: i + 1,
				text: `Caption ${i + 1} for this row, long enough to need a line of its own.`,
				sourceText: 'The speech as it was spoken.',
				origin,
				lane,
				final: true,
				startMs: 0,
				endMs: 1000
			})
		);
		await vi.waitFor(() => {
			const texts = rowTexts(view.container);
			expect(texts).toHaveLength(rows);
			for (const text of texts) expect(text).toMatch(/Caption \d/);
		});
		// The translation comes first: with no room for both, the original gives way.
		expect(view.container.querySelector('.original')).toBeNull();
		const fit = reported.findLast((state) => state.fit)?.fit;
		expect(fit).toMatchObject({ rows, squeezed: true, room: true, originalHidden: original });
		expect(fit?.fontSize).toBeGreaterThanOrEqual(20);
		expect(fit?.fontSize).toBeLessThan(38);
		view.unmount();
		restore();
	});
}

it('names each speaker once over both their languages, and nobody when one is on screen', async () => {
	const restore = fakeStrip();
	const view = render(Page);
	await tick();
	handlers.config({
		fontSize: 38,
		captionLayout: 'fit',
		pace: 'immediate',
		captionLanguage: 'fr',
		secondCaptionLanguage: 'de'
	});
	const labels = () =>
		Array.from(view.container.querySelectorAll('.speaker')).map((speaker) =>
			Array.from(speaker.querySelectorAll('.label')).map((label) => label.textContent)
		);
	const say = (track: (typeof TRACKS)[number], turnId: number) =>
		handlers.caption({
			turnId,
			text: `Caption ${turnId}.`,
			sourceText: '',
			...track,
			final: true,
			startMs: 0,
			endMs: 1000
		});
	say(TRACKS[0], 1);
	await tick();
	expect(labels()).toEqual([[]]);
	say(TRACKS[1], 2);
	await tick();
	expect(labels()).toEqual([['FR', 'DE']]);
	say(TRACKS[2], 3);
	say(TRACKS[3], 4);
	await tick();
	expect(labels()).toEqual([
		['Remote', 'FR', 'DE'],
		['Room', 'FR', 'DE']
	]);
	view.unmount();
	restore();
});

// With a second overlay, each display can have a language to itself. Both are this page: the
// address says which one it is, and each reads its own part of the same push.
it.each([
	{ address: '/overlay', own: [0, 2], moving: false },
	{ address: '/overlay?second', own: [1, 3], moving: true }
])('shows the language and the move mode of its own display: $address', async (overlay) => {
	const restore = fakeStrip();
	history.replaceState(null, '', overlay.address);
	const view = render(Page);
	await tick();
	const push: OverlayConfig = {
		fontSize: 38,
		captionLayout: 'fit',
		pace: 'immediate',
		showOriginal: true,
		captionLanguage: 'fr',
		secondCaptionLanguage: 'de'
	};
	const captions = TRACKS.map((_, i) => `Caption ${i + 1}.`);
	handlers.config(push);
	TRACKS.forEach((track, i) =>
		handlers.caption({
			turnId: i + 1,
			text: captions[i],
			sourceText: 'As it was spoken.',
			...track,
			final: true,
			startMs: 0,
			endMs: 1000
		})
	);
	await vi.waitFor(() => expect(rowTexts(view.container)).toEqual(captions));
	handlers.config({ ...push, lane: 0, second: { lane: 1 } });
	const own = overlay.own.map((i) => captions[i]);
	await vi.waitFor(() => expect(rowTexts(view.container)).toEqual(own));
	// Whichever language it is, it is the only one here: no code before it, and what was said
	// under it.
	expect(view.getAllByText(/^(FR|DE|Remote|Room)$/).map((label) => label.textContent)).toEqual([
		'Remote',
		'Room'
	]);
	expect(view.container.querySelectorAll('.original')).toHaveLength(2);
	handlers.config({ ...push, second: {} });
	await vi.waitFor(() => expect(rowTexts(view.container)).toEqual(captions));
	handlers.config({ ...push, interactive: false, second: { interactive: true } });
	await tick();
	expect(view.container.querySelector('.stage.interactive') !== null).toBe(overlay.moving);
	view.unmount();
	history.replaceState(null, '', '/');
	restore();
});

it('reports a fit that needs no notice when one row has room, and an empty one at Stop', async () => {
	const restore = fakeStrip();
	const view = render(Page);
	await tick();
	handlers.config({ fontSize: 38, captionLayout: 'fit', pace: 'immediate' });
	handlers.caption({
		turnId: 1,
		text: 'One speaker.',
		sourceText: '',
		origin: 'system',
		final: true,
		startMs: 0,
		endMs: 1000
	});
	await vi.waitFor(() => expect(rowTexts(view.container)).toEqual(['One speaker.']));
	expect(reported.findLast((state) => state.fit)?.fit).toEqual({
		fontSize: 38,
		rows: 1,
		squeezed: false,
		originalHidden: false,
		room: true
	});
	const before = reported.length;
	// The same fit again is not sent again.
	handlers.config({ fontSize: 38, captionLayout: 'fit', pace: 'immediate', scrimOpacity: 0.6 });
	await tick();
	expect(reported.slice(before).filter((state) => state.fit)).toEqual([]);
	handlers.status({ state: 'idle' });
	await tick();
	expect(reported.at(-1)?.fit).toMatchObject({ rows: 0, squeezed: false });
	view.unmount();
	restore();
});

// F6: the operator's notice for a break replaces the captions, as text, checked again here, and
// the captions are back the moment a push clears it.
it('shows a break notice in place of the captions, as plain text, until a push clears it', async () => {
	vi.stubGlobal(
		'ResizeObserver',
		class {
			observe() {}
			unobserve() {}
			disconnect() {}
		}
	);
	Object.defineProperty(document, 'fonts', {
		configurable: true,
		value: { ready: Promise.resolve(), addEventListener() {}, removeEventListener() {} }
	});
	const view = render(Page);
	await tick();
	handlers.config({ fontSize: 38, captionLayout: 'fit' });
	handlers.caption({
		turnId: 1,
		text: 'Still talking.',
		sourceText: '',
		origin: 'system',
		final: false,
		startMs: 0,
		endMs: 1000
	});
	await tick();
	expect(view.container.querySelectorAll('.captions .row .texts')).toHaveLength(1);
	const markup = '<img src=x onerror="alert(1)"> Back\nsoon ' + 'x'.repeat(200);
	handlers.config({ fontSize: 38, captionLayout: 'fit', notice: markup });
	await tick();
	const notice = view.container.querySelector('.captions.notice .line:not(.probe)');
	expect(notice?.textContent).toMatch(/^<img src=x onerror="alert\(1\)"> Back soon x+$/);
	expect(Array.from(notice?.textContent ?? '')).toHaveLength(80);
	expect(view.container.querySelector('img')).toBeNull();
	// The captions are not drawn under it, and the operator is told nothing about their fit.
	expect(view.container.querySelector('.texts')).toBeNull();
	// A push without it — every push carries the whole configuration — clears it.
	handlers.config({ fontSize: 38, captionLayout: 'fit' });
	await tick();
	expect(view.container.querySelector('.notice')).toBeNull();
	expect(view.container.querySelectorAll('.captions .row .texts')).toHaveLength(1);
	// Anything but text is no notice.
	handlers.config({ fontSize: 38, notice: { html: 'x' } as unknown as string });
	await tick();
	expect(view.container.querySelector('.notice')).toBeNull();
	view.unmount();
});
