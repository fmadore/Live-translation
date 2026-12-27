import { beforeEach, describe, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';
import {
	activityTimes,
	applyStatus,
	beginSession,
	isRunning,
	micLevel,
	noteActivity,
	runningSince,
	sessionStartedAt,
	statusMessage,
	sessionState,
	stateWord,
	pauseRequested,
	clearTranscript,
	currentCaptions,
	flushTranscript,
	hasInFlightLines,
	inFlightLines,
	markTranscriptSaved,
	options,
	pushCaption,
	restoreTranscript,
	resumeRun,
	savedPath,
	transcript,
	transcriptDirty
} from './stores';
import { NOTHING_SAVED } from './document';
import { DEFAULT_START_OPTIONS } from './startOptions';
import type { Caption, TranscriptLine } from './types';

function caption(turnId: number, text: string, final = true): Caption {
	return {
		turnId,
		text,
		sourceText: `src ${text}`,
		final,
		origin: 'microphone',
		// One cue per turn, a second long, starting a turn apart.
		startMs: turnId * 1000,
		endMs: turnId * 1000 + 900
	};
}

beforeEach(() => {
	clearTranscript();
});

describe('what kind of run it is', () => {
	it.each([
		[{}, 'running', undefined],
		[{ dictate: true }, 'dictating', undefined],
		[{ provider: 'ondevice' }, 'demo', 'demo'],
		[
			{ provider: 'whisper', recording: { name: 'talk.mp3', durationMs: null } },
			'transcribing',
			'recording'
		]
	] as const)('shows in the word for its state and in its lines: %o', (setup, word, played) => {
		beginSession({ ...DEFAULT_START_OPTIONS, ...setup });
		applyStatus({ state: 'connecting', origin: 'microphone' });
		expect(get(stateWord)).toBe('connecting');
		applyStatus({ state: 'running', origin: 'microphone' });
		expect(get(stateWord)).toBe(word);
		pushCaption(caption(1, 'First'));
		expect(get(transcript)[0].played).toBe(played);
		applyStatus({ state: 'paused', origin: 'microphone' });
		expect(get(stateWord)).toBe('paused');
	});
});

describe('caption timing', () => {
	it('appends a restarted session after existing cues and retains only the latest partial', () => {
		beginSession();
		pushCaption(caption(1, 'First'));
		beginSession();
		pushCaption(caption(1, 'Par', false));
		pushCaption(caption(1, 'Partial replaced', false));
		flushTranscript();
		const lines = get(transcript);
		expect(lines).toHaveLength(2);
		expect(lines[0].text).toBe('Partial replaced');
		expect(lines[0].startMs).toBe(2900);
		expect(lines[0].endMs).toBe(3800);
		expect(lines[0].startMs).toBeGreaterThanOrEqual(lines[1].endMs!);
	});
	// The core stamps the cue; the store's only job is not to lose it on the way to the log.
	it('commits the cue the core stamped', () => {
		pushCaption(caption(3, 'a finished turn'));

		const [line] = get(transcript);
		expect(line.startMs).toBe(3000);
		expect(line.endMs).toBe(3900);
	});

	// An interim is replaced by the final of the same turn, and it is the final's interval
	// that describes the whole cue — the interim's end was only where the provider had got to.
	it('keeps the interval of the caption it actually committed', () => {
		pushCaption({ ...caption(1, 'partial', false), endMs: 1200 });
		pushCaption({ ...caption(1, 'partial then complete'), endMs: 1850 });

		const lines = get(transcript);
		expect(lines).toHaveLength(1);
		expect(lines[0]).toMatchObject({ text: 'partial then complete', startMs: 1000, endMs: 1850 });
	});

	// Two sources, one clock. Interleaving them in one document is only meaningful if their
	// offsets are comparable, which is why the session hands both the same `SessionClock`.
	it('puts both origins on one timeline', () => {
		pushCaption({ ...caption(1, 'from the room'), origin: 'microphone', startMs: 2000 });
		pushCaption({ ...caption(1, 'from the call'), origin: 'system', startMs: 2400 });

		const byOrigin = Object.fromEntries(get(transcript).map((l) => [l.origin, l.startMs]));
		expect(byOrigin.microphone).toBe(2000);
		expect(byOrigin.system).toBe(2400);
	});
});

// Issue #124: in continuous speech a turn streams for minutes before it is final, and the
// transcript reader and its Copy would otherwise be missing all of it.
describe('turns still being spoken', () => {
	it('are the interims only, numbered after every finalized line', () => {
		pushCaption(caption(1, 'said and done'));
		pushCaption({ ...caption(1, 'still going', false), origin: 'system' });

		const [line] = get(inFlightLines);
		expect(get(inFlightLines)).toHaveLength(1);
		expect(line).toMatchObject({ text: 'still going', origin: 'system', startMs: 1000 });
		expect(line.id).toBeGreaterThan(get(transcript)[0].id);
	});

	it('move past the id a commit takes', () => {
		pushCaption(caption(1, 'first', false));
		pushCaption(caption(2, 'second', false));

		expect(get(transcript)[0].text).toBe('first');
		expect(get(inFlightLines)[0]).toMatchObject({ text: 'second' });
		expect(get(inFlightLines)[0].id).toBeGreaterThan(get(transcript)[0].id);
	});

	it('are none once the turn is final', () => {
		pushCaption(caption(1, 'partial', false));
		pushCaption(caption(1, 'partial, then final'));
		expect(get(inFlightLines)).toEqual([]);
	});

	// Review E4: Copy's enabled state follows this rather than the lines themselves, which are
	// rebuilt with every delta.
	it('notify whether any exist only when that answer changes, not with every delta', () => {
		const seen: boolean[] = [];
		const stop = hasInFlightLines.subscribe((value) => seen.push(value));
		pushCaption(caption(1, 'one', false));
		pushCaption(caption(1, 'one two', false));
		pushCaption(caption(1, 'one two three', false));
		pushCaption(caption(1, 'one two three.'));
		stop();
		expect(seen).toEqual([false, true, false]);
	});
});

describe('a withdrawn turn', () => {
	// The core withdraws a room-microphone line that repeats the system audio with an empty
	// final (`src-tauri/src/echo.rs`).
	it('leaves the stage and is never logged', () => {
		pushCaption({ ...caption(1, 'remote speaker', false), origin: 'system' });
		pushCaption(caption(4, 'remote speaker as the room heard it', false));
		pushCaption(caption(4, ''));
		expect(Object.keys(get(currentCaptions))).toEqual(['system']);
		expect(get(inFlightLines).map((line) => line.origin)).toEqual(['system']);
		pushCaption(caption(5, 'a question from the room'));
		expect(get(transcript).map((line) => line.text)).toEqual(['a question from the room']);
	});

	it('gives the stage back to the finished one that it took the place of', () => {
		pushCaption(caption(3, 'a question from the room'));
		pushCaption({ ...caption(1, 'remote speaker', false), origin: 'system' });
		pushCaption(caption(4, 'a cough', false));
		pushCaption(caption(4, ''));
		const { microphone } = get(currentCaptions);
		expect(microphone).toMatchObject({ text: 'a question from the room', final: true });

		// One that never was called finished is, by then: it is in the log, and not in flight too.
		pushCaption(caption(5, 'an answer', false));
		pushCaption(caption(6, 'a cough', false));
		pushCaption(caption(6, ''));
		expect(get(currentCaptions).microphone).toMatchObject({ text: 'an answer', final: true });
		expect(get(inFlightLines).map((line) => line.origin)).toEqual(['system']);
		const logged = get(transcript).map((line) => line.text);
		expect(logged).toEqual(['an answer', 'a question from the room']);

		// Nor does what was on it before the source ended come back.
		currentCaptions.set({});
		pushCaption(caption(7, 'a cough', false));
		pushCaption(caption(7, ''));
		expect(get(currentCaptions)).toEqual({});
	});

	it('leaves a newer turn of the same source alone', () => {
		pushCaption(caption(5, 'the next turn', false));
		pushCaption(caption(4, ''));
		expect(get(currentCaptions).microphone?.text).toBe('the next turn');
	});
});

describe('source failure lifecycle', () => {
	it('settles a failed single-source session without losing its final caption', () => {
		applyStatus({ state: 'idle' });
		beginSession();
		applyStatus({ state: 'running', origin: 'microphone' });
		micLevel.set({ source: 'microphone', rms: 0.8, peak: 1 });
		pushCaption(caption(1, 'partial', false));
		pushCaption(caption(1, 'partial then final'));
		applyStatus({ state: 'error', origin: 'microphone', message: 'Provider rejected the session' });
		expect(get(isRunning)).toBe(false);
		expect(get(sessionState)).toBe('error');
		expect(get(sessionStartedAt)).toBeNull();
		expect(get(micLevel).rms).toBe(0);
		expect(get(transcript).map((line) => line.text)).toEqual(['partial then final']);
		beginSession();
		applyStatus({ state: 'connecting', origin: 'microphone' });
		expect(get(sessionState)).toBe('connecting');
		applyStatus({ state: 'idle' });
	});

	it('starts a run with nothing heard from the one before', () => {
		applyStatus({ state: 'idle' });
		beginSession();
		applyStatus({ state: 'running', origin: 'microphone' });
		noteActivity('microphone', 'caption');
		applyStatus({ state: 'error', origin: 'microphone' });
		beginSession();
		expect(get(activityTimes)).toEqual({});
		applyStatus({ state: 'idle' });
	});

	it('keeps the clock and healthy source active when only one of Both fails', () => {
		applyStatus({ state: 'idle' });
		beginSession();
		applyStatus({ state: 'running', origin: 'microphone' });
		applyStatus({ state: 'running', origin: 'system' });
		const startedAt = get(sessionStartedAt);
		applyStatus({ state: 'error', origin: 'microphone' });
		expect(get(isRunning)).toBe(true);
		expect(get(sessionStartedAt)).toBe(startedAt);
		applyStatus({ state: 'idle' });
	});
});

// Review U6: the wait for captions is measured from here.
describe('when a source last came to be running', () => {
	it('is set as it starts, and again on Resume and after a reconnect', () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		try {
			vi.setSystemTime(1_000);
			beginSession();
			expect(get(runningSince)).toEqual({});
			applyStatus({ state: 'connecting', origin: 'microphone' });
			expect(get(runningSince)).toEqual({});
			vi.setSystemTime(2_000);
			applyStatus({ state: 'running', origin: 'microphone' });
			expect(get(runningSince)).toEqual({ microphone: 2_000 });

			// Still running: a repeat is not a new start.
			vi.setSystemTime(3_000);
			applyStatus({ state: 'running', origin: 'microphone' });
			expect(get(runningSince).microphone).toBe(2_000);

			applyStatus({ state: 'paused', origin: 'microphone' });
			vi.setSystemTime(90_000);
			applyStatus({ state: 'running', origin: 'microphone' });
			expect(get(runningSince).microphone).toBe(90_000);

			applyStatus({ state: 'reconnecting', origin: 'microphone' });
			vi.setSystemTime(95_000);
			applyStatus({ state: 'running', origin: 'microphone' });
			expect(get(runningSince).microphone).toBe(95_000);

			applyStatus({ state: 'idle' });
			expect(get(runningSince)).toEqual({});
		} finally {
			vi.useRealTimers();
		}
	});

	it('follows the source rather than one of its caption languages', () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		try {
			vi.setSystemTime(1_000);
			beginSession();
			applyStatus({ state: 'running', origin: 'system', lane: 0 });
			applyStatus({ state: 'running', origin: 'system', lane: 1 });
			expect(get(runningSince).system).toBe(1_000);
			// The second language reconnects; the source is not running until it is back.
			applyStatus({ state: 'reconnecting', origin: 'system', lane: 1 });
			vi.setSystemTime(40_000);
			applyStatus({ state: 'running', origin: 'system', lane: 1 });
			expect(get(runningSince).system).toBe(40_000);
			applyStatus({ state: 'idle' });
		} finally {
			vi.useRealTimers();
		}
	});
});

describe('transcript capacity', () => {
	// The whole of issue #25: the log used to be `.slice(0, 1000)`d on every commit, so a long
	// event lost its own beginning without ever saying so.
	it('keeps every line of a session far past the old 1,000-line cap', () => {
		for (let i = 1; i <= 2500; i++) pushCaption(caption(i, `utterance ${i}`));

		const lines = get(transcript);
		expect(lines).toHaveLength(2500);
		// Newest first, so the oldest line is the one truncation used to eat.
		expect(lines[lines.length - 1].text).toBe('utterance 1');
		expect(lines[0].text).toBe('utterance 2500');
	});
});

describe('saved / unsaved state', () => {
	it('starts clean and goes unsaved on the first finalized line', () => {
		expect(get(transcriptDirty)).toBe(false);
		pushCaption(caption(1, 'hello'));
		expect(get(transcriptDirty)).toBe(true);
	});

	it('becomes saved once the log has been written', () => {
		pushCaption(caption(1, 'hello'));
		markTranscriptSaved(get(transcript), 'C:\\Docs\\transcript.md');

		expect(get(transcriptDirty)).toBe(false);
		expect(get(savedPath)).toBe('C:\\Docs\\transcript.md');
	});

	it('stays saved when the same document is saved a second time', () => {
		pushCaption(caption(1, 'hello'));
		markTranscriptSaved(get(transcript), 'C:\\Docs\\transcript.txt');
		markTranscriptSaved(get(transcript), 'C:\\Docs\\transcript.md');

		expect(get(transcriptDirty)).toBe(false);
		expect(get(savedPath)).toBe('C:\\Docs\\transcript.md');
	});

	it('goes unsaved again when the session continues after a save', () => {
		pushCaption(caption(1, 'hello'));
		markTranscriptSaved(get(transcript), 'C:\\Docs\\transcript.md');
		pushCaption(caption(2, 'and more'));

		expect(get(transcriptDirty)).toBe(true);
	});

	// Discarding has to reset the marker with the text. Ids keep climbing, so a stale marker
	// left behind would make the next run's first lines look as if they were already on disk.
	it('forgets the save marker when the log is cleared', () => {
		pushCaption(caption(1, 'hello'));
		markTranscriptSaved(get(transcript), 'C:\\Docs\\transcript.md');
		clearTranscript();

		expect(get(transcript)).toEqual([]);
		expect(get(savedPath)).toBe('');
		expect(get(transcriptDirty)).toBe(false);

		pushCaption(caption(2, 'a fresh session'));
		expect(get(transcriptDirty)).toBe(true);
	});
});

describe('finalizing the document at shutdown', () => {
	// A stop can arrive between a provider's last delta and its turn-complete. That text is
	// the operator's, and quitting must not be what loses it.
	it('commits an in-flight turn when the session ends', () => {
		pushCaption(caption(1, 'half a sentence', false));
		expect(get(transcript)).toHaveLength(0);

		flushTranscript();

		expect(get(transcript).map((l) => l.text)).toEqual(['half a sentence']);
		expect(get(transcriptDirty)).toBe(true);
	});

	it('commits the in-flight turn on a whole-session idle status too', () => {
		pushCaption(caption(1, 'trailing words', false));
		applyStatus({ state: 'idle' });

		expect(get(transcript).map((l) => l.text)).toEqual(['trailing words']);
	});

	it('is safe to flush twice', () => {
		pushCaption(caption(1, 'once only', false));
		flushTranscript();
		flushTranscript();

		expect(get(transcript)).toHaveLength(1);
	});
});

describe('restoring a recovered snapshot', () => {
	const recovered: TranscriptLine[] = [
		{ id: 2, text: 'second', sourceText: 'src second', origin: 'system' },
		{ id: 1, text: 'first', sourceText: 'src first', origin: 'microphone' }
	];

	it('loads the lines back and treats them as unsaved', () => {
		restoreTranscript(recovered);

		expect(get(transcript)).toEqual(recovered);
		expect(get(transcriptDirty)).toBe(true);
		expect(get(savedPath)).toBe('');
	});

	// Restored ids come from the crashed run. Continuing to caption must not mint an id that
	// collides with one of them, or the list keys and the save marker both go wrong.
	it('continues numbering above the recovered lines', () => {
		restoreTranscript(recovered);
		pushCaption(caption(9, 'after the crash'));

		const ids = get(transcript).map((l) => l.id);
		expect(new Set(ids).size).toBe(ids.length);
		expect(Math.max(...ids)).toBeGreaterThan(2);
	});

	// A window reloaded during a run restores what it had of it, then takes the run up. Its lines
	// are timed from the run's start, not from the end of those.
	it.each([
		['the run the lines are from', 40_000, 61_000],
		['one that followed others in the same document', 190_000, 191_000]
	])('continues the timeline of %s', (_, endMs, expected) => {
		restoreTranscript([{ ...recovered[0], startMs: endMs - 2000, endMs }, recovered[1]]);
		resumeRun({
			run: 0,
			elapsedMs: 60_000,
			options: get(options),
			paused: false,
			statuses: []
		});
		pushCaption({ ...caption(3, 'after the reload'), startMs: 61_000, endMs: 63_000 });
		expect(get(transcript)[0]).toMatchObject({ startMs: expected, endMs: expected + 2000 });
		applyStatus({ state: 'idle' });
	});

	it('leaves the marker unset so the very first save covers everything', () => {
		restoreTranscript(recovered);
		expect(get(transcriptDirty)).toBe(true);

		markTranscriptSaved(get(transcript), 'C:\\Docs\\recovered.md');
		expect(get(transcriptDirty)).toBe(false);
		expect(NOTHING_SAVED).toBe(0);
	});
});

it('retracts an empty final instead of archiving its speculative filler', () => {
	clearTranscript();
	pushCaption({
		turnId: 99,
		startMs: 0,
		endMs: 1000,
		origin: 'microphone',
		text: 'Um, uh',
		sourceText: '',
		final: false
	});
	pushCaption({
		turnId: 99,
		startMs: 0,
		endMs: 1000,
		origin: 'microphone',
		text: '',
		sourceText: '',
		final: true
	});
	flushTranscript();
	expect(get(transcript)).toEqual([]);
});

describe('a paused session', () => {
	it('is still running, shows as paused, and is cleared with the run', () => {
		beginSession();
		pauseRequested.set(true);
		applyStatus({ state: 'paused', origin: 'microphone' });
		applyStatus({ state: 'paused', origin: 'system' });
		expect(get(sessionState)).toBe('paused');
		expect(get(isRunning)).toBe(true);
		// One source reconnecting outranks the pause in the pill.
		applyStatus({ state: 'reconnecting', origin: 'system' });
		expect(get(sessionState)).toBe('reconnecting');
		applyStatus({ state: 'idle' });
		expect(get(isRunning)).toBe(false);
		expect(get(pauseRequested)).toBe(false);
	});
});

describe('reconnecting status message', () => {
	const reconnecting = {
		id: 'error.providerReconnecting',
		detail: 'Mistral closed the connection (close code 1001: CloudFlare WebSocket proxy restarting)'
	};

	it('clears once the reconnecting source is running again', () => {
		applyStatus({ state: 'idle' });
		beginSession();
		applyStatus({ state: 'running', origin: 'system' });
		applyStatus({ state: 'reconnecting', origin: 'system', message: reconnecting });
		expect(get(statusMessage)).toEqual(reconnecting);

		// A follow-up reconnect attempt carries no message of its own and keeps the reason visible.
		applyStatus({ state: 'reconnecting', origin: 'system' });
		expect(get(statusMessage)).toEqual(reconnecting);

		applyStatus({ state: 'running', origin: 'system' });
		expect(get(statusMessage)).toBe('');
		applyStatus({ state: 'idle' });
	});

	it('stays up until the last reconnecting source or lane recovers', () => {
		applyStatus({ state: 'idle' });
		beginSession();
		applyStatus({ state: 'running', origin: 'microphone', lane: 0 });
		applyStatus({ state: 'running', origin: 'system', lane: 0 });
		applyStatus({ state: 'running', origin: 'system', lane: 1 });

		applyStatus({ state: 'reconnecting', origin: 'microphone', lane: 0, message: reconnecting });
		applyStatus({ state: 'reconnecting', origin: 'system', lane: 1, message: reconnecting });

		// First source back: the other lane is still reconnecting.
		applyStatus({ state: 'running', origin: 'microphone', lane: 0 });
		expect(get(statusMessage)).toEqual(reconnecting);

		// Second lane back: nothing is reconnecting any more.
		applyStatus({ state: 'running', origin: 'system', lane: 1 });
		expect(get(statusMessage)).toBe('');
		applyStatus({ state: 'idle' });
	});

	it('clears if the operator pauses while reconnecting', () => {
		applyStatus({ state: 'idle' });
		beginSession();
		applyStatus({ state: 'reconnecting', origin: 'system', message: reconnecting });
		applyStatus({ state: 'paused', origin: 'system' });
		expect(get(statusMessage)).toBe('');
		applyStatus({ state: 'idle' });
	});

	it('leaves unrelated errors and notices alone when a source reports running', () => {
		const failure = { id: 'error.micStream', detail: 'Device disconnected' };
		applyStatus({ state: 'idle' });
		beginSession();
		applyStatus({ state: 'running', origin: 'microphone' });
		applyStatus({ state: 'reconnecting', origin: 'system', message: reconnecting });
		applyStatus({ state: 'error', origin: 'microphone', message: failure });
		applyStatus({ state: 'running', origin: 'system' });
		expect(get(statusMessage)).toEqual(failure);

		const notice = () => 'System audio continued with offline Whisper';
		statusMessage.set(notice);
		applyStatus({ state: 'running', origin: 'system' });
		expect(get(statusMessage)).toBe(notice);
		applyStatus({ state: 'idle' });
	});
});
