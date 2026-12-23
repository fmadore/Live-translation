// The record of a run: which of the core's events are this run's, and when the core has ended it.

import { beforeEach, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';
import {
	applyStatus,
	applyUsage,
	beginSession,
	billingChanges,
	inThisRun,
	isRunning,
	noteNumber,
	options,
	reportedUsage,
	run,
	runElapsedMs,
	runOver,
	sessionStartedAt,
	statusMessage
} from './stores';
import { DEFAULT_START_OPTIONS } from './startOptions';
import type { RunStatus, StatusUpdate } from './types';

/** The newest run's number: they go on from one test to the next, as from one run to the next. */
let newest = 0;
const begin = () => {
	beginSession();
	newest += 1;
	return newest;
};
/** An event of run `number`, as the page hears it. */
const hear = (number: number, status: StatusUpdate & Partial<RunStatus>) =>
	inThisRun(applyStatus)({ ...status, run: number });
const usage = (number: number, costUsd: number) =>
	inThisRun(applyUsage)({ origin: 'system', costUsd, run: number });

const RUNNING = { state: 'running', origin: 'system' } as const;
const IDLE = { state: 'idle' } as const;

beforeEach(() => {
	options.set({ ...DEFAULT_START_OPTIONS, source: 'system' });
	applyStatus(IDLE);
	statusMessage.set('');
});

it('takes the first number above every earlier run’s, from an event or an answer', () => {
	const first = begin();
	expect(get(run)).toMatchObject({ phase: 'starting', number: null });
	hear(first, RUNNING);
	expect(get(run)).toMatchObject({ phase: 'running', number: first });

	const second = begin();
	hear(first, RUNNING);
	expect(get(run)).toMatchObject({ phase: 'starting', number: null });
	noteNumber(second);
	expect(get(run).number).toBe(second);
	noteNumber(first);
	expect(get(run).number).toBe(second);
});

// A start stops a session the core still holds, and events and answers travel separately: that
// session's Idle, with its failure, can arrive before or after the new run's first status.
it('does not take an earlier run’s end for its own', () => {
	const failure = { id: 'error.whisperSession', detail: 'decoder stalled' };
	const old = begin();
	hear(old, RUNNING);
	hear(old, { state: 'error', origin: 'system', message: failure });
	statusMessage.set('');

	const now = begin();
	hear(old, { ...IDLE, message: failure });
	expect(get(run).phase).toBe('starting');
	hear(now, RUNNING);
	hear(old, { ...IDLE, message: failure });
	hear(old, { state: 'error', origin: 'system', message: failure });
	expect(get(isRunning)).toBe(true);
	expect(get(statusMessage)).toBe('');

	hear(now, IDLE);
	expect(get(run).phase).toBe('over');
});

// A capture thread Stop gave up on can report minutes later, when nothing runs.
it('leaves out what comes from a run that is over', () => {
	const over = begin();
	hear(over, RUNNING);
	hear(over, IDLE);
	hear(over, { state: 'error', origin: 'system', message: { id: 'error.systemCapture' } });
	expect(get(run).phase).toBe('over');
	expect(get(statusMessage)).toBe('');
});

it('is ending once every source has ended, and says why until something else is said', () => {
	options.set({ ...DEFAULT_START_OPTIONS, source: 'microphone' });
	const failure = { id: 'error.micStream' };
	const said: unknown[] = [];
	const number = begin();
	hear(number, { state: 'running', origin: 'microphone' });
	const unsubscribe = statusMessage.subscribe((message) => said.push(message));
	hear(number, { state: 'error', origin: 'microphone', message: failure });
	expect(get(run).phase).toBe('ending');
	expect(get(isRunning)).toBe(false);
	// The core's Idle says nothing of a lost device, and repeats what Whisper said.
	hear(number, { ...IDLE, message: { ...failure } });
	expect(get(run).phase).toBe('over');
	// Never cleared and set again: a screen reader would read it out twice.
	expect(said).toEqual(['', failure]);
	expect(get(statusMessage)).toBe(failure);
	unsubscribe();
});

// The core's clock, which captions are timed by, starts once a local model has loaded.
it('is timed as its captions are: from its first status, as long ago as that says', () => {
	vi.useFakeTimers({ toFake: ['Date'] });
	try {
		const pressed = Date.parse('2026-12-23T10:00:00Z');
		vi.setSystemTime(pressed);
		const number = begin();
		vi.setSystemTime(pressed + 8050);
		expect(runElapsedMs()).toBe(0);
		hear(number, { ...RUNNING, elapsedMs: 50 });
		expect(get(sessionStartedAt)).toBe(pressed + 8000);
		vi.setSystemTime(pressed + 68_000);
		expect(runElapsedMs()).toBe(60_000);

		// A computer that slept for an hour: the core's clock stood still, this one did not.
		vi.setSystemTime(pressed + 68_000 + 3_600_000);
		hear(number, { state: 'reconnecting', origin: 'system', elapsedMs: 60_500 });
		expect(runElapsedMs()).toBe(60_500);
		// What it is billed counts to the same moment.
		expect(get(billingChanges)).toEqual([{ track: 'system', provider: null, atMs: 60_500 }]);
	} finally {
		vi.useRealTimers();
	}
});

it('has not ended while a source has yet to report', () => {
	options.set({ ...DEFAULT_START_OPTIONS, source: 'both' });
	const number = begin();
	hear(number, { state: 'error', origin: 'microphone', message: { id: 'error.micCapture' } });
	expect(get(run).phase).toBe('starting');
	hear(number, { state: 'connecting', origin: 'system' });
	expect(get(run).phase).toBe('running');
	hear(number, { state: 'error', origin: 'system' });
	expect(get(run).phase).toBe('ending');
});

it('does not charge a run for an earlier one, still draining', () => {
	const old = begin();
	hear(old, RUNNING);
	const now = begin();
	usage(old, 0.2);
	expect(get(reportedUsage)).toEqual({});
	hear(now, RUNNING);
	usage(old, 0.2);
	usage(now, 0.1);
	expect(get(reportedUsage).system?.costUsd).toBeCloseTo(0.1);
});

it('says what each run is for', () => {
	for (const [options, kind] of [
		[{}, 'live'],
		[{ rehearsal: 'fr' }, 'rehearsal'],
		[{ dictate: true }, 'dictation']
	] as const) {
		beginSession({ ...DEFAULT_START_OPTIONS, ...options });
		expect(get(run).kind).toBe(kind);
	}
});

// The core sends the Idle ahead of its answer to Stop, but the answer can arrive first.
it('waits for the run the core has stopped to be over here too', async () => {
	const stopped = begin();
	const over = vi.fn();
	// Answered before anything of the run was heard.
	const waiting = runOver(stopped).then(over);
	await new Promise((resolve) => setTimeout(resolve));
	expect(over).not.toHaveBeenCalled();
	hear(stopped, IDLE);
	await waiting;
	// Over already, or replaced: nothing is left to wait for.
	await runOver(stopped);
	begin();
	await runOver(stopped);
});
