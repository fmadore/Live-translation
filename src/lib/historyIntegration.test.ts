import { afterEach, expect, it, vi } from 'vitest';
import { beginSession, pushCaption, clearTranscript, applyStatus } from './stores';
import { historyEnabled, sessionHistory, decodeSession } from './history';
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
	// The core stops the first run as the second starts: that Idle is the first run's.
	applyStatus({ state: 'idle' });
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

// A run whose every source ends by itself — a provider failure — has no Stop to close its
// record. It used to stay open until the next Start or quit, which stamped that moment as
// its end and claimed the whole gap as recorded time.
it('closes the record when every source of a run ends by itself', async () => {
	const files = new Map<string, string>();
	vi.spyOn(api, 'writeHistory').mockImplementation(async (id, raw) => {
		files.set(id, raw);
	});
	historyEnabled.set(true);
	beginSession();
	applyStatus({ state: 'running', origin: 'system' });
	pushCaption({
		turnId: 1,
		text: 'Before the failure',
		sourceText: '',
		origin: 'system',
		final: true,
		startMs: 0,
		endMs: 1000
	});
	applyStatus({ state: 'error', origin: 'system' });
	await sessionHistory.flush();
	const [[id, raw]] = [...files];
	expect(decodeSession(raw, id)?.endedAt).not.toBeNull();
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

// The previous run's Idle, landing after the next Start, is taken for that run's and so
// closes nothing: the new run's record stays open.
it('does not close a new run on the previous session’s late whole-session idle', async () => {
	const files = new Map<string, string>();
	vi.spyOn(api, 'writeHistory').mockImplementation(async (id, raw) => {
		files.set(id, raw);
	});
	historyEnabled.set(true);
	beginSession();
	applyStatus({ state: 'running', origin: 'system' });
	beginSession();
	applyStatus({ state: 'idle' });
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
