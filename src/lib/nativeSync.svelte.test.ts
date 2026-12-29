// The operator window's mirrors to the core and the overlay, against Tauri's IPC mocks: the real
// `tauri.ts` runs, the test plays the core, and what is checked is what the window sends.

import { afterEach, beforeEach, expect, it } from 'vitest';
import { flushSync } from 'svelte';
import { get } from 'svelte/store';
import { mockTauri, type TauriMock } from './testing/tauriMock';
import { createOverlayController } from './overlayController.svelte';
import { syncNative } from './nativeSync.svelte';
import type { SessionClock } from './sessionClock.svelte';
import {
	applyStatus,
	beginSession,
	clearTranscript,
	options,
	pushCaption,
	trackEngines
} from './stores';
import { historyEnabled, sessionHistory } from './history';
import { on } from './tauri';
import { desktopKeys } from './globalShortcuts';
import { globalShortcuts } from './preferences';
import { de, en, setLocale } from './i18n';
import type { Caption, OverlayConfig } from './types';

let core: TauriMock;
let stop: (() => void) | undefined;
let unlisten: (() => void) | undefined;

beforeEach(() => {
	core = mockTauri();
});

afterEach(async () => {
	stop?.();
	unlisten?.();
	stop = unlisten = undefined;
	await core.dispose();
});

/** The operator page's part: a controller, its `overlay-state` listener and the mirrors. */
async function mount(clock = { elapsedMs: 0 } as SessionClock) {
	const overlay = createOverlayController();
	unlisten = await on.overlayState(overlay.applyState);
	stop = $effect.root(() =>
		syncNative({ desktop: true, overlay, clock, dictation: { holdsText: false } })
	);
	flushSync();
	return overlay;
}

const lastTray = () => core.callsTo('set_tray_state').at(-1);
const guards = () => core.callsTo('set_close_guard').map(({ guard }) => guard);
const spoken: Caption = {
	turnId: 1,
	text: 'The last words',
	sourceText: '',
	origin: 'microphone',
	final: false,
	startMs: 0,
	endMs: 1000
};

/** Every `overlay-config` push the operator window sends, as the overlay would hear them. */
async function overlayPushes() {
	const pushes: OverlayConfig[] = [];
	const stopListening = await on.overlayConfig((config) => pushes.push(config));
	const previous = unlisten;
	unlisten = () => {
		stopListening();
		previous?.();
	};
	return pushes;
}

// U5: the overlay reports ready once its listeners are in place, and the operator answers with
// everything the overlay may have missed by loading late.
it('answers the overlay being ready with a whole configuration', async () => {
	options.update((o) => ({ ...o, mode: 'translate', targetLanguage: 'fr' }));
	const pushes = await overlayPushes();
	const overlay = await mount();
	// The push on mount, before the overlay was listening.
	await expect.poll(() => pushes.length).toBeGreaterThan(0);
	pushes.length = 0;

	await core.emit('overlay-state', { ready: true });
	await expect.poll(() => pushes.length).toBe(1);
	expect(pushes[0]).toMatchObject({
		locale: 'en',
		captionLanguage: 'fr',
		interactive: false,
		moveExitsSeen: 0
	});
	expect(pushes[0].fontSize).toEqual(expect.any(Number));
	expect(overlay.moveOverlay).toBe(false);

	// Anything else on the channel is not a reason to push.
	await core.emit('overlay-state', { fontSize: 40 });
	await new Promise((resolve) => setTimeout(resolve, 20));
	expect(pushes).toHaveLength(1);
});

it('pushes a language override only for the source continued by Whisper', async () => {
	options.update((o) => ({ ...o, provider: 'gemini', mode: 'translate', targetLanguage: 'fr' }));
	const pushes = await overlayPushes();
	await mount();
	trackEngines.set({ system: 'whisper' });
	await expect
		.poll(() => pushes.at(-1))
		.toMatchObject({ captionLanguage: 'fr', trackLanguages: { system: null } });
	trackEngines.set({});
	await expect.poll(() => pushes.at(-1)?.trackLanguages).toEqual({});
});

it('carries move mode in the answer to a reloaded overlay', async () => {
	const pushes = await overlayPushes();
	const overlay = await mount();
	await overlay.toggleMoveOverlay();
	expect(overlay.moveOverlay).toBe(true);
	pushes.length = 0;
	await core.emit('overlay-state', { ready: true });
	await expect.poll(() => pushes.at(-1)).toMatchObject({ interactive: true });
});

// U5: the overlay's own Lock and a push sent before the operator heard of it cross on the way.
it('hands back the count of the overlay exits it has heard of', async () => {
	const pushes = await overlayPushes();
	const overlay = await mount();
	await overlay.toggleMoveOverlay();
	await core.emit('overlay-state', { interactive: false, placed: true, moveExits: 1 });
	await expect.poll(() => overlay.moveOverlay).toBe(false);
	pushes.length = 0;
	overlay.setFont(44);
	await expect.poll(() => pushes.at(-1)).toMatchObject({ moveExitsSeen: 1, interactive: false });
});

// B3: Alt+F4 on the overlay hides it in the core, which announces it; the tray's entry has to
// offer Show as well as the operator's toggle.
it('tells the tray the overlay is hidden once the core says so', async () => {
	const overlay = await mount();
	await expect.poll(lastTray).toMatchObject({ overlayVisible: true });
	await core.emit('overlay-state', { visible: false });
	await expect.poll(() => overlay.overlayVisible).toBe(false);
	flushSync();
	await expect.poll(lastTray).toMatchObject({ overlayVisible: false });
});

// Review E3: the tray's status line used to carry the clock to the second, so the whole tray
// state crossed IPC every second of a session. It now gives whole minutes, sent as they change.
it('tells the tray how long the session has run once a minute, not every second', async () => {
	let elapsedMs = $state(0);
	const clock = {
		get elapsedMs() {
			return elapsedMs;
		}
	} as SessionClock;
	applyStatus({ state: 'running', origin: 'microphone' });
	try {
		await mount(clock);
		await expect.poll(lastTray).toMatchObject({ labels: { status: 'Live · 0 min' } });
		const pushes = () => core.callsTo('set_tray_state').length;
		const before = pushes();
		for (const seconds of [1, 2, 30, 59]) {
			elapsedMs = seconds * 1000;
			flushSync();
		}
		await new Promise((resolve) => setTimeout(resolve, 20));
		expect(pushes()).toBe(before);

		elapsedMs = 60_000;
		flushSync();
		await expect.poll(lastTray).toMatchObject({ labels: { status: 'Live · 1 min' } });
		expect(pushes()).toBe(before + 1);
		elapsedMs = 61 * 60_000;
		flushSync();
		await expect.poll(lastTray).toMatchObject({ labels: { status: 'Live · 1 h 01 min' } });
	} finally {
		applyStatus({ state: 'idle' });
	}
});

// The macOS application menu (the core ignores it elsewhere): Tauri writes it in English.
it('sends the application menu in the interface language, again when it changes', async () => {
	const menus = () => core.callsTo('set_app_menu_labels');
	await mount();
	await expect.poll(menus).toEqual([{ labels: en.appMenu }]);
	try {
		setLocale('de');
		flushSync();
		await expect.poll(menus).toEqual([{ labels: en.appMenu }, { labels: de.appMenu }]);
	} finally {
		setLocale('en');
	}
});

// A sign-out is held up, and a close comes through the window, only while something would be
// lost: with History on, that is until the core has answered for the last line.
it('holds the app until the history has written the last line, and again for a late caption', async () => {
	let written!: () => void;
	core.handle('write_history', () => new Promise<void>((done) => (written = done)));
	historyEnabled.set(true);
	try {
		await mount();
		beginSession();
		applyStatus({ state: 'running', origin: 'microphone' });
		pushCaption(spoken);
		flushSync();
		applyStatus({ state: 'idle' });
		flushSync();
		await expect.poll(() => core.callsTo('write_history')).toHaveLength(1);
		// Sent as it changes, not with every turn.
		expect(guards()).toEqual([false, true]);

		written();
		await expect.poll(guards).toEqual([false, true, false]);

		// Nothing commits it until the next Start or a quit.
		pushCaption({ ...spoken, turnId: 2, text: 'Late' });
		await expect.poll(guards).toEqual([false, true, false, true]);
	} finally {
		core.handle('write_history', () => null);
		clearTranscript();
		await sessionHistory.retry();
		historyEnabled.set(false);
	}
});

// Its last words are on their way, and nothing else would hold the app for them.
it('holds the app until a run that ended by itself is over', async () => {
	await mount();
	beginSession();
	try {
		applyStatus({ state: 'running', origin: 'microphone' });
		await expect.poll(guards).toEqual([false, true]);
		applyStatus({ state: 'error', origin: 'microphone', message: { id: 'error.micStream' } });
		await new Promise((resolve) => setTimeout(resolve, 20));
		expect(guards()).toEqual([false, true]);
	} finally {
		applyStatus({ state: 'idle' });
	}
	await expect.poll(guards).toEqual([false, true, false]);
});

it('holds the app for captions that are in no file while History is off', async () => {
	await mount();
	pushCaption({ ...spoken, final: true });
	await expect.poll(guards).toEqual([false, true]);
	clearTranscript();
	await expect.poll(guards).toEqual([false, true, false]);
});

// Under Wayland the desktop holds the system-wide keys and asks the user about them, naming what
// each does. What it says may come before the push that asked for it has been answered.
it('names the system-wide keys, and follows what the desktop says of them', async () => {
	await mount();
	const pushed = () => core.callsTo('set_global_shortcuts');
	await expect.poll(pushed).toEqual([
		{
			enabled: false,
			sessionActive: false,
			names: {
				'toggle-pause': en.usability.shortcutPause,
				'toggle-overlay': en.usability.shortcutOverlay
			}
		}
	]);
	globalShortcuts.set(true);
	flushSync();
	await expect.poll(() => pushed().at(-1)).toMatchObject({ enabled: true });
	await core.emit('desktop-keys', { state: 'asking' });
	await expect.poll(() => get(desktopKeys)).toEqual({ state: 'asking' });
	expect(get(globalShortcuts)).toBe(true);

	// A no switches it off, so that the desktop does not ask at every launch, and stays to be read.
	await core.emit('desktop-keys', { state: 'refused' });
	await expect.poll(() => get(globalShortcuts)).toBe(false);
	flushSync();
	await expect.poll(() => pushed().at(-1)).toMatchObject({ enabled: false });
	expect(get(desktopKeys)).toEqual({ state: 'refused' });
	await core.emit('desktop-keys', null);
	await expect.poll(() => get(desktopKeys)).toBeNull();
});
