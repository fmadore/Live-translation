// A dictation from Dictate to the clipboard, without the window: the real controllers and stores,
// wired as the page wires them, with the test playing the core.

import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { flushSync } from 'svelte';
import { get } from 'svelte/store';
import { mockTauri, type TauriMock } from './testing/tauriMock';
import { createDictationController } from './dictationController.svelte';
import { createDictationRun } from './dictationRun.svelte';
import { createLaunchController } from './launchController.svelte';
import { createSessionController } from './sessionController';
import { activityTimes, applyStatus, options, statusMessage } from './stores';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { whisperProgress } from './whisperProgress';
import type { Caption, StatusUpdate } from './types';

const micLost = {
	state: 'error',
	origin: 'microphone',
	message: { id: 'error.micStream' }
} satisfies StatusUpdate;
const said = (turnId: number, text: string): Caption => ({
	turnId,
	text,
	sourceText: '',
	final: true,
	origin: 'microphone',
	lane: 0,
	startMs: turnId * 1000,
	endMs: turnId * 1000 + 900
});

let core: TauriMock;
let teardown: (() => void) | undefined;

beforeEach(() => {
	core = mockTauri();
	// The core ends a session it is told to stop with a whole-session Idle.
	core.handle('stop_session', () => applyStatus({ state: 'idle' }));
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', mode: 'transcribe' });
	statusMessage.set('');
	whisperProgress.set({});
});

afterEach(async () => {
	teardown?.();
	applyStatus({ state: 'idle' });
	await core.dispose();
});

/** The page's part: the controllers a dictation goes through. */
function wire() {
	let parts!: ReturnType<typeof build>;
	const build = () => {
		const session = createSessionController();
		const dictation = createDictationController();
		const launch: ReturnType<typeof createLaunchController> = createLaunchController({
			browserMode: false,
			start: session.start,
			sessionBusy: session.busy,
			profileBusy: () => false,
			engineBlocker: () => null,
			applicationReady: () => true,
			settle: () => (dictation.active ? run.settle() : session.settle()),
			launching: () => {},
			onDictateBegin: dictation.begin,
			onDictateAbort: dictation.abort
		});
		const run = createDictationRun({ dictation, session, launch, whisperRuns: () => true });
		return { dictation, launch, run };
	};
	teardown = $effect.root(() => {
		parts = build();
	});
	flushSync();
	return parts;
}

/** A dictation whose microphone is open. */
async function dictating() {
	const parts = wire();
	await parts.launch.dictate();
	applyStatus({ state: 'running', origin: 'microphone' });
	flushSync();
	return parts;
}

/** Let the effects and whatever they start run. */
const settled = () => new Promise((resolve) => setTimeout(resolve));

/** What was written to the clipboard, in order. */
const copies = () => core.callsTo('write_clipboard').map((args) => args.text);

describe('Stop & copy', () => {
	it('waits for the last words when they arrive after the core answered', async () => {
		core.handle('stop_session', () => null);
		const { run } = await dictating();
		run.noteCaption(said(1, 'First.'));
		const stopped = run.stop();
		await expect.poll(() => core.callsTo('stop_session')).toHaveLength(1);
		run.noteCaption(said(2, 'And last.'));
		expect(copies()).toEqual([]);
		applyStatus({ state: 'idle' });
		await stopped;
		expect(copies()).toEqual(['First. And last.']);
	});
});

describe('Cancel', () => {
	const backlog = () =>
		whisperProgress.set({
			microphone: { origin: 'microphone', pendingMs: 60_000, finalizing: false, reachedMs: 0 }
		});
	const discarded = {
		id: 'error.whisperSession',
		detail: 'Remaining audio was discarded'
	} as const;

	it('drops the words and leaves the clipboard alone', async () => {
		const { dictation, run } = await dictating();
		run.noteCaption(said(1, 'Never mind.'));
		await run.cancel();
		expect(copies()).toEqual([]);
		expect(dictation.lastResult).toBeNull();
		// Whisper kept up, so there was nothing to drop, and its model stays loaded.
		expect(core.callsTo('discard_whisper_pending')).toHaveLength(0);
	});

	it('drops Whisper’s backlog, without reporting it as a failure', async () => {
		core.handle('stop_session', () => applyStatus({ state: 'idle', message: discarded }));
		const { run } = await dictating();
		backlog();
		await run.cancel();
		expect(core.callsTo('discard_whisper_pending')).toHaveLength(1);
		expect(get(statusMessage)).toBe('');
	});

	it('does not report it either when the core says so after its answer', async () => {
		core.handle('stop_session', () => {
			applyStatus({ state: 'error', origin: 'microphone', message: discarded });
			setTimeout(() => applyStatus({ state: 'idle', message: discarded }), 30);
		});
		const { run } = await dictating();
		backlog();
		await run.cancel();
		expect(get(statusMessage)).toBe('');
	});
});

describe('a dictation that ends by itself', () => {
	it('copies the words still on their way, and keeps saying why it ended', async () => {
		const { dictation, run } = await dictating();
		core.handle('stop_session', () => {
			run.noteCaption(said(2, 'And last.'));
			applyStatus({ state: 'idle' });
		});
		run.noteCaption(said(1, 'First.'));
		applyStatus(micLost);
		await expect.poll(copies).toEqual(['First. And last.']);
		expect(dictation.lastResult).toMatchObject({ copied: true });
		expect(get(statusMessage)).toEqual(micLost.message);
	});

	it('does not say that nothing was heard when the microphone never opened', async () => {
		const { dictation, run } = await dictating();
		applyStatus({ ...micLost, message: { id: 'error.micCapture' } });
		flushSync();
		// The device banner's Retry stops first.
		await run.stop();
		expect(dictation.active).toBe(false);
		expect(dictation.lastResult).toBeNull();
		expect(copies()).toEqual([]);
	});

	// The core can answer a start before its first status, and a failed one never sends any.
	it('is not one whose microphone has yet to report, nor one whose start failed', async () => {
		const { dictation, launch, run } = wire();
		await launch.dictate();
		await settled();
		expect(dictation.active).toBe(true);
		applyStatus({ state: 'running', origin: 'microphone' });
		await run.cancel();

		core.handle('start_session', () => Promise.reject({ id: 'error.whisperSession' }));
		await launch.dictate();
		await settled();
		expect(dictation.active).toBe(false);
		expect(core.callsTo('stop_session')).toHaveLength(1);
	});

	it('keeps its text when the retry does not start', async () => {
		core.handle('write_clipboard', () => Promise.reject({ id: 'error.clipboardWrite' }));
		const { dictation, launch, run } = await dictating();
		run.noteCaption(said(1, 'Before.'));
		applyStatus(micLost);
		await expect.poll(() => dictation.lastResult?.text).toBe('Before.');

		core.handle('start_session', () => Promise.reject({ id: 'error.whisperSession' }));
		await launch.relaunch(get(options));
		expect(dictation.lastResult?.text).toBe('Before.');
	});
});

describe('the captions of a dictation', () => {
	it('stay with it, and count as activity only when they say something', async () => {
		activityTimes.set({});
		const { dictation, run } = await dictating();
		expect(run.noteCaption(said(1, ''))).toBe(true);
		expect(get(activityTimes).microphone?.caption).toBeUndefined();
		expect(run.noteCaption(said(2, 'Heard.'))).toBe(true);
		expect(get(activityTimes).microphone?.caption).toEqual(expect.any(Number));
		expect(dictation.liveText).toBe('Heard.');

		// One that comes once it has ended is not left for the transcript.
		await run.stop();
		expect(run.noteCaption(said(3, 'Too late.'))).toBe(true);
		expect(copies()).toEqual(['Heard.']);
	});

	it('are left to the transcript in any other run', async () => {
		const { launch, run } = wire();
		await launch.start();
		expect(run.noteCaption(said(1, 'A meeting.'))).toBe(false);
	});
});
