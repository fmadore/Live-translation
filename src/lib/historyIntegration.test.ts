import { afterEach, expect, it, vi } from 'vitest';
import { beginSession, pushCaption, clearTranscript, applyStatus, options } from './stores';
import { historyEnabled, sessionHistory, decodeSession } from './history';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { api } from './tauri';
import type { Caption } from './types';

afterEach(async () => {
	await sessionHistory.flush();
	historyEnabled.set(false);
	clearTranscript();
	vi.restoreAllMocks();
});

it('archives each run independently of clear and the combined document timeline, including trailing partials', async () => {
	const files = new Map<string, string>();
	vi.spyOn(api, 'writeHistory').mockImplementation(async (id, raw) => {
		files.set(id, raw);
	});
	historyEnabled.set(true);
	const caption: Caption = {
		turnId: 1,
		text: 'Um, first',
		sourceText: 'Euh, premier',
		origin: 'system',
		final: true,
		startMs: 0,
		endMs: 1000
	};
	beginSession();
	pushCaption(caption);
	await sessionHistory.finish();
	beginSession();
	pushCaption({ ...caption, text: 'Second', final: false });
	applyStatus({ state: 'idle' });
	await sessionHistory.finish();
	clearTranscript();
	const saved = [...files].map(([id, raw]) => decodeSession(raw, id)!);
	expect(saved).toHaveLength(2);
	expect(saved.map((s) => s.lines.map((l) => l.text))).toEqual([['Um, first'], ['Second']]);
	expect(saved.map((s) => s.lines[0].startMs)).toEqual([0, 0]);
	expect(saved[0].lines[0].sourceText).toBe('Euh, premier');
});

// The record closes with the run, so the words a failed source still had to send are in it, and
// at the moment that source failed: closed by the next Start or quit, as it once was, it claimed
// all the time in between.
it('closes the record of a run that ended by itself at that moment, with its last words', async () => {
	vi.useFakeTimers({ toFake: ['Date'] });
	try {
		const files = new Map<string, string>();
		vi.spyOn(api, 'writeHistory').mockImplementation(async (id, raw) => {
			files.set(id, raw);
		});
		vi.spyOn(api, 'appendHistory').mockImplementation(async (id, raw) => {
			files.set(id, files.get(id) + raw);
		});
		historyEnabled.set(true);
		options.set({ ...DEFAULT_START_OPTIONS, source: 'system' });
		const failed = Date.parse('2026-12-23T10:00:00Z');
		vi.setSystemTime(failed - 60_000);
		beginSession();
		applyStatus({ state: 'running', origin: 'system' });
		const caption: Caption = {
			turnId: 1,
			text: 'Before the failure',
			sourceText: '',
			origin: 'system',
			final: true,
			startMs: 0,
			endMs: 1000
		};
		pushCaption(caption);
		pushCaption({ ...caption, turnId: 2, text: 'And the', final: false });
		vi.setSystemTime(failed);
		applyStatus({ state: 'error', origin: 'system' });
		vi.setSystemTime(failed + 4000);
		pushCaption({ ...caption, turnId: 2, text: 'And the words after it' });
		applyStatus({ state: 'idle' });
		await sessionHistory.flush();
		const [[id, raw]] = [...files];
		expect(decodeSession(raw, id)).toMatchObject({
			endedAt: '2026-12-23T10:00:00.000Z',
			durationMs: 60_000,
			lines: [{ text: 'And the words after it' }, { text: 'Before the failure' }]
		});
	} finally {
		vi.useRealTimers();
	}
});

// Its captions are timed from when the run began, which a local model's load puts off.
it('records a run from when it began, not from the press on Start', async () => {
	vi.useFakeTimers({ toFake: ['Date'] });
	try {
		const files = new Map<string, string>();
		vi.spyOn(api, 'writeHistory').mockImplementation(async (id, raw) => {
			files.set(id, raw);
		});
		vi.spyOn(api, 'appendHistory').mockImplementation(async (id, raw) => {
			files.set(id, files.get(id) + raw);
		});
		historyEnabled.set(true);
		options.set({ ...DEFAULT_START_OPTIONS, source: 'system' });
		const began = Date.parse('2026-12-23T10:00:00Z');
		vi.setSystemTime(began - 8000);
		beginSession();
		vi.setSystemTime(began + 200);
		applyStatus({ state: 'running', origin: 'system', elapsedMs: 200 });
		vi.setSystemTime(began + 60_000);
		pushCaption({
			turnId: 1,
			text: 'A minute in',
			sourceText: '',
			origin: 'system',
			final: true,
			startMs: 58_000,
			endMs: 60_000
		});
		applyStatus({ state: 'idle' });

		// A dictation has no record, and leaves the last one's as it is.
		vi.setSystemTime(began + 600_000);
		beginSession({ ...DEFAULT_START_OPTIONS, dictate: true });
		applyStatus({ state: 'running', origin: 'microphone', elapsedMs: 0 });
		applyStatus({ state: 'idle' });
		await sessionHistory.flush();
		const [[id, raw]] = [...files];
		expect(files.size).toBe(1);
		expect(decodeSession(raw, id)).toMatchObject({
			startedAt: '2026-12-23T10:00:00.000Z',
			endedAt: '2026-12-23T10:01:00.000Z',
			durationMs: 60_000
		});
	} finally {
		vi.useRealTimers();
	}
});

// Starting a replacement drains the old session, and its Idle can arrive after the new run
// has begun. That stale Idle must not close the new run's record.
it('does not close a new run on the drained session’s late idle', async () => {
	const files = new Map<string, string>();
	vi.spyOn(api, 'writeHistory').mockImplementation(async (id, raw) => {
		files.set(id, raw);
	});
	historyEnabled.set(true);
	beginSession();
	applyStatus({ state: 'idle', origin: 'system' });
	applyStatus({ state: 'running', origin: 'system' });
	pushCaption({
		turnId: 1,
		text: 'Still running',
		sourceText: '',
		origin: 'system',
		final: true,
		startMs: 0,
		endMs: 1000
	});
	await sessionHistory.flush();
	const running = [...files]
		.map(([id, raw]) => decodeSession(raw, id))
		.find((session) => session?.lines.some((line) => line.text === 'Still running'));
	expect(running?.endedAt).toBeNull();
	applyStatus({ state: 'idle' });
});

// Stop closes the record once the core answers, and not at all when that call fails. The
// whole-session Idle is the core's word that the session is over, so it closes it too.
it('closes the record on the whole-session idle', async () => {
	const files = new Map<string, string>();
	vi.spyOn(api, 'writeHistory').mockImplementation(async (id, raw) => {
		files.set(id, raw);
	});
	historyEnabled.set(true);
	beginSession();
	applyStatus({ state: 'running', origin: 'system' });
	pushCaption({
		turnId: 1,
		text: 'Before the stop',
		sourceText: '',
		origin: 'system',
		final: true,
		startMs: 0,
		endMs: 1000
	});
	applyStatus({ state: 'idle' });
	await sessionHistory.flush();
	const [[id, raw]] = [...files];
	expect(decodeSession(raw, id)?.endedAt).not.toBeNull();
});

// A caption still in flight after the session stopped is committed by the next Start, into
// the record that has ended. It used to stretch that record's duration to the next Start:
// an entry for a talk stopped after three minutes read seventeen.
it('keeps a late caption without stretching the ended record to the next start', async () => {
	vi.useFakeTimers({ toFake: ['Date'] });
	try {
		const files = new Map<string, string>();
		vi.spyOn(api, 'writeHistory').mockImplementation(async (id, raw) => {
			files.set(id, raw);
		});
		vi.spyOn(api, 'appendHistory').mockImplementation(async (id, raw) => {
			files.set(id, files.get(id) + raw);
		});
		historyEnabled.set(true);
		const start = new Date('2026-09-19T10:00:00Z');
		vi.setSystemTime(start);
		beginSession();
		applyStatus({ state: 'running', origin: 'system' });
		const caption: Caption = {
			turnId: 1,
			text: 'The talk',
			sourceText: '',
			origin: 'system',
			final: true,
			startMs: 0,
			endMs: 1000
		};
		pushCaption(caption);
		vi.setSystemTime(+start + 180000);
		applyStatus({ state: 'idle' });
		pushCaption({ ...caption, turnId: 2, text: 'Late', final: false });
		vi.setSystemTime(+start + 1028000);
		beginSession();
		await sessionHistory.flush();
		const first = [...files]
			.map(([id, raw]) => decodeSession(raw, id))
			.find((session) => session?.lines.some((line) => line.text === 'The talk'));
		expect(first).toMatchObject({
			endedAt: '2026-09-19T10:03:00.000Z',
			durationMs: 180000,
			lines: [{ text: 'Late' }, { text: 'The talk' }]
		});
		applyStatus({ state: 'idle' });
	} finally {
		vi.useRealTimers();
	}
});
