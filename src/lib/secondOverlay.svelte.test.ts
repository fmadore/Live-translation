// The overlay on a second display through the overlay controller, against Tauri's IPC mocks: what
// the core is asked for, in which order, and what both overlays are told.

import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { get } from 'svelte/store';
import { mockTauri, type TauriMock } from './testing/tauriMock';
import { createOverlayController } from './overlayController.svelte';
import { OVERLAY_GEOMETRY_KEY, SECOND_GEOMETRY_KEY } from './overlayGeometry';
import {
	options,
	overlayFontSize,
	overlayPlaced,
	secondOverlay,
	secondOverlayLanguages,
	statusMessage,
	trackEngines
} from './stores';
import { DEFAULT_START_OPTIONS } from './startOptions';
import type { Placement } from './profiles';
import { api, on } from './tauri';
import type { OverlayConfig } from './types';

const LAPTOP = '0,0 2560x1600 150%';
const ROOM = '0,0 2560x1600 150%; 2560,0 1920x1080 100%';
const first: Placement = { x: 48, y: 1360, width: 2416, height: 240 };
const strip: Placement = { x: 2608, y: 880, width: 1824, height: 160 };
const chosen: Placement = { x: 2800, y: 40, width: 1200, height: 200 };

let core: TauriMock;
let layout: string;
/** Where the second overlay is, as the fake core has it; null while it has no display. */
let place: Placement | null;
let pushes: OverlayConfig[];

/** What the core was asked, without the questions that change nothing. */
const asked = () =>
	core.calls
		.filter(({ cmd }) => /^(set|show|recover)_/.test(cmd) && cmd !== 'set_overlay_config')
		.map(({ cmd, args }) => ({ cmd, ...args }));
const second = (on: boolean, leftAt: Placement | null = null) => ({
	cmd: 'set_second_overlay',
	on,
	leftAt,
	moving: false
});
const last = () => pushes.at(-1);

function controller() {
	return createOverlayController(api, (push) => push());
}

beforeEach(async () => {
	localStorage.clear();
	secondOverlay.set(false);
	secondOverlayLanguages.set('both');
	overlayPlaced.set(false);
	options.set({ ...DEFAULT_START_OPTIONS });
	trackEngines.set({});
	statusMessage.set('');
	layout = ROOM;
	place = strip;
	core = mockTauri();
	core.handle('display_layout', () => layout);
	core.handle('get_overlay_placement', (args) => (args.second ? place : first));
	core.handle('set_second_overlay', ({ on, leftAt }) => {
		if (!on) return null;
		if (place && leftAt) place = leftAt as Placement;
		return place;
	});
	pushes = [];
	await on.overlayConfig((config) => pushes.push(config));
});

afterEach(async () => {
	await core.dispose();
});

it('is off until it is asked for, and off it asks for nothing and says nothing', async () => {
	expect(get(secondOverlay)).toBe(false);
	const overlay = controller();
	await overlay.restorePlacement();
	await overlay.handleDisplaysChanged(LAPTOP);
	await overlay.toggleMoveOverlay();
	await overlay.toggleMoveOverlay();
	await overlay.applyPlacement(first);
	overlay.applyState({ interactive: false, placed: true, fontSize: 40, moveExits: 1 });
	overlay.applyState({ visible: false });
	await expect.poll(() => core.callsTo('get_overlay_placement')).toHaveLength(3);
	expect(core.callsTo('set_second_overlay')).toEqual([]);
	// No call names an overlay that is not there, and none of the pushes says a word of it.
	for (const { args } of core.calls) expect(args).not.toHaveProperty('second');
	expect(pushes.length).toBeGreaterThan(0);
	for (const config of pushes) {
		expect(config).not.toHaveProperty('second');
		expect(config).not.toHaveProperty('lane');
	}
	expect(localStorage.getItem(SECOND_GEOMETRY_KEY)).toBeNull();
});

it('opens and closes the second overlay with the setting, and keeps the setting', async () => {
	const overlay = controller();
	await overlay.second.setOn(true);
	expect(asked()).toEqual([second(true)]);
	expect(overlay.second.waiting).toBe(false);
	await expect.poll(() => last()?.second).toEqual({ interactive: false, moveExitsSeen: 0 });
	expect(localStorage.getItem('overlay.second')).toBe('true');
	await overlay.second.setOn(false);
	expect(asked()).toEqual([second(true), second(false)]);
	await expect.poll(last).not.toHaveProperty('second');
});

it('places the second overlay again once the first has its place', async () => {
	localStorage.setItem(OVERLAY_GEOMETRY_KEY, JSON.stringify([{ layout: ROOM, placement: first }]));
	secondOverlay.set(true);
	const overlay = controller();
	const placedFirst = { cmd: 'set_overlay_placement', placement: first };
	// Not before: the core looks where the first one is.
	let arrive = () => {};
	const travelling = new Promise<void>((resolve) => (arrive = resolve));
	core.handle('set_overlay_placement', () => travelling);
	const restored = overlay.restorePlacement();
	await expect.poll(asked).toEqual([placedFirst]);
	await new Promise((resolve) => setTimeout(resolve, 20));
	expect(asked()).toEqual([placedFirst]);
	arrive();
	await restored;
	await expect.poll(asked).toEqual([placedFirst, second(true)]);
	await overlay.handleDisplaysChanged(ROOM);
	await expect.poll(asked).toEqual([placedFirst, second(true), placedFirst, second(true)]);
	await overlay.applyPlacement(first);
	await expect.poll(() => asked().slice(4)).toEqual([placedFirst, second(true)]);
	// Done, and the overlay's own Lock.
	await overlay.toggleMoveOverlay();
	await overlay.toggleMoveOverlay();
	await expect.poll(() => core.callsTo('set_second_overlay')).toHaveLength(4);
	overlay.applyState({ interactive: false, placed: true });
	await expect.poll(() => core.callsTo('set_second_overlay')).toHaveLength(5);
});

it('moves on its own and is remembered on its own, for each set of displays', async () => {
	const before = JSON.stringify([{ layout: ROOM, placement: first }]);
	localStorage.setItem(OVERLAY_GEOMETRY_KEY, before);
	const overlay = controller();
	await overlay.second.setOn(true);
	await overlay.second.toggleMove();
	expect(overlay.second.moving).toBe(true);
	expect(overlay.moveOverlay).toBe(false);
	expect(core.callsTo('set_overlay_click_through')).toEqual([{ enabled: false, second: true }]);
	await expect.poll(last).toMatchObject({ interactive: false, second: { interactive: true } });
	place = chosen;
	// Dragged, and the displays change: the core is told that it is in the operator's hand, and not
	// where. If its display has gone, it is only where the system has moved it.
	await overlay.handleDisplaysChanged(ROOM);
	await expect
		.poll(() => core.callsTo('set_second_overlay').at(-1))
		.toEqual({ on: true, leftAt: null, moving: true });
	await overlay.second.toggleMove();
	expect(core.callsTo('set_overlay_click_through').at(-1)).toEqual({ enabled: true, second: true });
	await expect.poll(last).toMatchObject({ second: { interactive: false } });
	expect(JSON.parse(localStorage.getItem(SECOND_GEOMETRY_KEY)!)).toEqual([
		{ layout: ROOM, placement: chosen }
	]);
	// The first overlay's own memory and its pre-flight row have nothing to do with it.
	expect(localStorage.getItem(OVERLAY_GEOMETRY_KEY)).toBe(before);
	expect(get(overlayPlaced)).toBe(false);
	// The core is told, for the day a display goes, and asked again with it on these displays only.
	expect(core.callsTo('set_second_overlay').at(-1)).toEqual({
		on: true,
		leftAt: chosen,
		moving: false
	});
	layout = LAPTOP;
	await overlay.handleDisplaysChanged(LAPTOP);
	await expect.poll(() => core.callsTo('set_second_overlay').at(-1)?.leftAt).toBeNull();
});

it('hears what the second overlay says as said of that one alone', async () => {
	const overlay = controller();
	await overlay.second.setOn(true);
	await overlay.toggleMoveOverlay();
	await overlay.second.toggleMove();
	overlay.applyState({ second: true, interactive: false, moveExits: 1 });
	expect(overlay.second.moving).toBe(false);
	expect(overlay.moveOverlay).toBe(true);
	const fit = { fontSize: 20, rows: 3, squeezed: true, originalHidden: false, room: true };
	overlay.applyState({ second: true, fit });
	expect(overlay.second.fit).toEqual(fit);
	expect(overlay.overlayFit).toBeNull();
	// The caption size is one for both, so the other is told.
	overlay.applyState({ second: true, fontSize: 46 });
	expect(get(overlayFontSize)).toBe(46);
	await expect.poll(last).toMatchObject({
		fontSize: 46,
		interactive: true,
		moveExitsSeen: 0,
		second: { interactive: false, moveExitsSeen: 1 }
	});
	// Locked there: remembered for that one.
	place = chosen;
	overlay.applyState({ second: true, interactive: false, moveExits: 2, placed: true });
	await expect
		.poll(() => localStorage.getItem(SECOND_GEOMETRY_KEY))
		.toBe(JSON.stringify([{ layout: ROOM, placement: chosen }]));
	expect(get(overlayPlaced)).toBe(false);
});

it('leaves move mode on both when the captions are hidden from the keyboard', async () => {
	const overlay = controller();
	await overlay.second.setOn(true);
	await overlay.toggleMoveOverlay();
	await overlay.second.toggleMove();
	overlay.applyState({ visible: false });
	expect(overlay.overlayVisible).toBe(false);
	expect([overlay.moveOverlay, overlay.second.moving]).toEqual([false, false]);
	await expect
		.poll(() => core.callsTo('set_overlay_click_through').slice(2))
		.toEqual([{ enabled: true }, { enabled: true, second: true }]);
});

it('waits while no display is free, and comes back when one is', async () => {
	const overlay = controller();
	await overlay.second.setOn(true);
	await overlay.second.toggleMove();
	overlay.applyState({
		second: true,
		moveExits: 1,
		fit: { fontSize: 20, rows: 3, squeezed: true, originalHidden: false, room: true }
	});
	layout = LAPTOP;
	place = null;
	await overlay.handleDisplaysChanged(LAPTOP);
	await expect.poll(() => overlay.second.waiting).toBe(true);
	// Nothing left to place, or to say of its captions.
	await expect.poll(() => overlay.second.moving).toBe(false);
	expect(overlay.second.fit).toBeNull();
	const calls = core.calls.length;
	await overlay.second.toggleMove();
	expect(core.calls).toHaveLength(calls);
	layout = ROOM;
	place = strip;
	await overlay.handleDisplaysChanged(ROOM);
	await expect.poll(() => overlay.second.waiting).toBe(false);
	// A new window, which counts its exits from move mode from the start.
	await expect.poll(() => last()?.second).toEqual({ interactive: false, moveExitsSeen: 0 });
});

it('says why when the second overlay cannot be opened', async () => {
	core.handle('set_second_overlay', () => {
		throw { id: 'overlay-window', detail: 'no' };
	});
	const overlay = controller();
	await overlay.second.setOn(true);
	expect(get(statusMessage)).toMatchObject({ id: 'overlay-window' });
	expect(overlay.second.waiting).toBe(true);
});

describe('with two caption languages', () => {
	beforeEach(() =>
		options.set({
			...DEFAULT_START_OPTIONS,
			provider: 'openai',
			mode: 'translate',
			targetLanguage: 'fr',
			secondTargetLanguage: 'de'
		})
	);
	/** The lane each overlay was last told to show; undefined for both languages. */
	const lanes = () => [last()?.lane, last()?.second?.lane];

	it('shows both on each display, or one each, either way round', async () => {
		const overlay = controller();
		await overlay.second.setOn(true);
		await expect.poll(() => pushes).toHaveLength(1);
		expect(lanes()).toEqual([undefined, undefined]);
		overlay.second.setLanguages('each');
		await expect.poll(lanes).toEqual([0, 1]);
		expect(localStorage.getItem('overlay.second.languages')).toBe('each');
		overlay.second.setLanguages('swapped');
		await expect.poll(lanes).toEqual([1, 0]);
		await overlay.second.setOn(false);
		await expect.poll(lanes).toEqual([undefined, undefined]);
	});

	it('shows all there is on each while only one language is translated', async () => {
		secondOverlayLanguages.set('each');
		const overlay = controller();
		await overlay.second.setOn(true);
		await expect.poll(lanes).toEqual([0, 1]);
		options.update((current) => ({ ...current, secondTargetLanguage: null }));
		overlay.pushOverlayConfig();
		await expect.poll(lanes).toEqual([undefined, undefined]);
	});

	// The display that waits for the other language would stay blank.
	it('shows all there is on each while a source is continued with Whisper', async () => {
		secondOverlayLanguages.set('each');
		const overlay = controller();
		await overlay.second.setOn(true);
		await expect.poll(lanes).toEqual([0, 1]);
		trackEngines.set({ system: 'whisper-translate', microphone: 'openai' });
		overlay.pushOverlayConfig();
		await expect.poll(lanes).toEqual([undefined, undefined]);
	});

	// Or the room would never see the language of the display that is gone.
	it('shows both on the first while the second has no display', async () => {
		secondOverlayLanguages.set('swapped');
		place = null;
		const overlay = controller();
		await overlay.second.setOn(true);
		await expect.poll(() => pushes).toHaveLength(1);
		expect(lanes()).toEqual([undefined, undefined]);
	});
});
