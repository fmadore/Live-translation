import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';

const mocks = vi.hoisted(() => ({
	saveTranscript: vi.fn(),
	clearRecovery: vi.fn(),
	ackClose: vi.fn(),
	confirmClose: vi.fn(),
	discardWhisperPending: vi.fn(),
	writeHistory: vi.fn(),
	appendHistory: vi.fn(),
	deleteHistory: vi.fn()
}));

vi.mock('./tauri', () => ({ isTauri: () => true, api: mocks }));

const { endsLiveSession, prepareClose, resolveClose } = await import('./quit');
const {
	addMarker,
	applyStatus,
	beginSession,
	clearTranscript,
	linesAtRisk,
	pushCaption,
	restoreTranscript,
	savedPath,
	transcript,
	transcriptAtRisk,
	transcriptDirty
} = await import('./stores');
const { exportFormat } = await import('./exportFormat');
const { historyEnabled, sessionHistory } = await import('./history');
import type { Caption } from './types';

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

/** Put the session into the state the operator sees while captions are streaming. */
function startRunning() {
	applyStatus({ state: 'running', origin: 'microphone' });
}

/** The stop an answer is given, when no session is left for it to end. */
const noStop = vi.fn(async () => {});

beforeEach(() => {
	vi.clearAllMocks();
	applyStatus({ state: 'idle' });
	clearTranscript();
	exportFormat.set('markdown');
	mocks.saveTranscript.mockResolvedValue('C:\\Docs\\Live-translation\\transcript.md');
	mocks.clearRecovery.mockResolvedValue(undefined);
	mocks.ackClose.mockResolvedValue(undefined);
	mocks.confirmClose.mockResolvedValue(undefined);
	mocks.discardWhisperPending.mockReset().mockResolvedValue(undefined);
});

describe('preparing to close', () => {
	it('saves a marker before the first caption on quit', async () => {
		addMarker('Opening speaker', 2000);
		exportFormat.set('srt');
		expect(await resolveClose('save', noStop)).toBe(true);
		expect(mocks.saveTranscript).toHaveBeenCalledWith(
			expect.stringContaining('Opening speaker'),
			expect.stringMatching(/\.md$/)
		);
	});
	it('preserves the marker as a NOTE when WebVTT is selected', async () => {
		addMarker('Opening speaker', 2000);
		exportFormat.set('vtt');
		expect(await resolveClose('save', noStop)).toBe(true);
		expect(mocks.saveTranscript).toHaveBeenCalledWith(
			expect.stringContaining('NOTE 0:00:02 Opening speaker'),
			expect.stringMatching(/\.vtt$/)
		);
	});
	it('does not quit or clear recovery when Save As is cancelled', async () => {
		pushCaption(caption(1, 'Keep me'));
		mocks.saveTranscript.mockResolvedValue(null);
		expect(await resolveClose('save', noStop)).toBe(false);
		expect(mocks.confirmClose).not.toHaveBeenCalled();
		expect(mocks.clearRecovery).not.toHaveBeenCalled();
		expect(get(transcriptDirty)).toBe(true);
	});
	it('quits straight away when nothing is running and nothing is unsaved', async () => {
		const stop = vi.fn().mockResolvedValue(undefined);

		await expect(prepareClose(stop)).resolves.toEqual({ endedSession: false, prompt: false });
		expect(stop).not.toHaveBeenCalled();
		expect(mocks.confirmClose).toHaveBeenCalledTimes(1);
	});

	// The core releases the window if nothing claims the close within a few seconds, and a
	// session stop takes longer than that — so the claim has to go out before the drain.
	it('claims the close before it starts stopping anything', async () => {
		startRunning();
		const order: string[] = [];
		mocks.ackClose.mockImplementation(async () => void order.push('ack'));
		const stop = vi.fn().mockImplementation(async () => void order.push('stop'));

		await prepareClose(stop);

		expect(order).toEqual(['ack', 'stop']);
	});

	// Criterion: an active-session shutdown stops capture and drains the provider tails before
	// the document is called finished.
	it('stops the session first, then quits when the drain produced nothing to save', async () => {
		startRunning();
		const stop = vi.fn().mockImplementation(async () => applyStatus({ state: 'idle' }));

		await expect(prepareClose(stop)).resolves.toEqual({ endedSession: true, prompt: false });
		expect(stop).toHaveBeenCalledTimes(1);
		expect(mocks.confirmClose).toHaveBeenCalledTimes(1);
	});

	// The last turn of a session routinely arrives without an explicit turn-complete. It is
	// still the operator's text, and it has to be in the document before the question is asked.
	it('commits the in-flight turn the drain produced and asks about it', async () => {
		startRunning();
		pushCaption(caption(7, 'the closing remarks', false));
		const stop = vi.fn().mockResolvedValue(undefined);

		await expect(prepareClose(stop)).resolves.toEqual({ endedSession: true, prompt: true });
		expect(get(transcript).map((l) => l.text)).toEqual(['the closing remarks']);
		expect(mocks.confirmClose).not.toHaveBeenCalled();
	});

	it('waits for the last words of a session that ended by itself', async () => {
		startRunning();
		applyStatus({ state: 'error', origin: 'microphone', message: { id: 'error.micStream' } });
		const stop = vi.fn(async () => {
			pushCaption(caption(1, 'said just before the microphone went'));
			applyStatus({ state: 'idle' });
		});
		expect(await prepareClose(stop)).toEqual({ endedSession: false, prompt: true });
		expect(stop).toHaveBeenCalledOnce();
	});

	it('asks before quitting on unsaved lines from an already-stopped session', async () => {
		pushCaption(caption(1, 'kept in memory only'));
		const stop = vi.fn().mockResolvedValue(undefined);

		await expect(prepareClose(stop)).resolves.toEqual({ endedSession: false, prompt: true });
		expect(mocks.confirmClose).not.toHaveBeenCalled();
	});

	// A provider that never finishes flushing must not leave the operator with a window that
	// will not close and no explanation.
	it('gives up on a stop that never returns and still asks the question', async () => {
		vi.useFakeTimers();
		try {
			startRunning();
			pushCaption(caption(1, 'unsaved'));
			const stop = vi.fn().mockImplementation(() => new Promise<void>(() => {}));

			const pending = prepareClose(stop, 8000);
			await vi.advanceTimersByTimeAsync(8000);

			await expect(pending).resolves.toEqual({ endedSession: true, prompt: true });
		} finally {
			vi.useRealTimers();
		}
	});

	it('survives a stop that rejects rather than turning it into an unhandled rejection', async () => {
		startRunning();
		const stop = vi.fn().mockRejectedValue(new Error('capture thread panicked'));

		await expect(prepareClose(stop, 50)).resolves.toEqual({ endedSession: true, prompt: false });
		expect(mocks.confirmClose).toHaveBeenCalledTimes(1);
	});
});

// The history keeps what it has written, so closing loses none of it. Only what the core has
// answered for counts: a line still waiting is written first, and a failure is asked about.
describe('with History on', () => {
	const failure = { id: 'error.historyWrite', detail: 'the disk is full' };
	let files: Map<string, string>;
	const stop = async () => applyStatus({ state: 'idle' });
	const onDisk = () => [...files.values()].join('');

	beforeEach(() => {
		files = new Map();
		mocks.writeHistory.mockImplementation(async (id: string, raw: string) => {
			files.set(id, raw);
		});
		mocks.appendHistory.mockImplementation(async (id: string, raw: string) => {
			files.set(id, files.get(id) + raw);
		});
		mocks.deleteHistory.mockImplementation(async (id: string) => {
			files.delete(id);
		});
		historyEnabled.set(true);
		beginSession();
		startRunning();
	});

	afterEach(async () => {
		applyStatus({ state: 'idle' });
		// A write that failed is reported until it is made good.
		mocks.writeHistory.mockResolvedValue(undefined);
		mocks.appendHistory.mockResolvedValue(undefined);
		await sessionHistory.retry();
		historyEnabled.set(false);
	});

	it('writes what is still waiting, then quits without a question', async () => {
		pushCaption(caption(1, 'written at once'));
		addMarker('Second talk', 1500);
		pushCaption(caption(2, 'waiting for the next write'));
		pushCaption(caption(3, 'still being spoken', false));
		expect(get(transcriptAtRisk)).toBe(true);

		await expect(prepareClose(stop)).resolves.toEqual({ endedSession: true, prompt: false });

		expect(onDisk()).toContain('written at once');
		expect(onDisk()).toContain('Second talk');
		expect(onDisk()).toContain('waiting for the next write');
		expect(onDisk()).toContain('still being spoken');
		expect(mocks.confirmClose).toHaveBeenCalledOnce();
		// The copy kept against a crash is deleted, as every clean exit deletes it.
		expect(mocks.clearRecovery).toHaveBeenCalledOnce();
		// Whether the operator has a file of their own is another question.
		expect(get(transcriptDirty)).toBe(true);
	});

	it('asks when a write failed', async () => {
		pushCaption(caption(1, 'written'));
		await sessionHistory.flush();
		mocks.appendHistory.mockRejectedValue(failure);
		mocks.writeHistory.mockRejectedValue(failure);
		pushCaption(caption(2, 'not written'));

		await expect(prepareClose(stop)).resolves.toEqual({ endedSession: true, prompt: true });
		expect(mocks.confirmClose).not.toHaveBeenCalled();
		expect(mocks.clearRecovery).not.toHaveBeenCalled();
	});

	it('asks when only the record of the end failed: the file is then in doubt', async () => {
		pushCaption(caption(1, 'written'));
		await sessionHistory.flush();
		expect(get(transcriptAtRisk)).toBe(false);
		mocks.appendHistory.mockRejectedValue(failure);

		await expect(prepareClose(stop)).resolves.toMatchObject({ prompt: true });
	});

	it('quits without a question once a failed write has been made good', async () => {
		mocks.writeHistory.mockRejectedValueOnce(failure);
		pushCaption(caption(1, 'refused at first'));
		await sessionHistory.flush();
		expect(get(transcriptAtRisk)).toBe(true);

		await expect(prepareClose(stop)).resolves.toMatchObject({ prompt: false });
		expect(onDisk()).toContain('refused at first');
	});

	// The window goes on saying that History could not save, so it does not leave without a word.
	it('asks while the write of an earlier session is still failing', async () => {
		mocks.writeHistory.mockRejectedValueOnce(failure);
		pushCaption(caption(1, 'refused'));
		await sessionHistory.flush();
		clearTranscript();
		mocks.writeHistory.mockRejectedValueOnce(failure);
		beginSession();
		pushCaption(caption(1, 'written'));
		await sessionHistory.flush();
		expect(onDisk()).toContain('written');

		await expect(prepareClose(stop)).resolves.toMatchObject({ prompt: true });
	});

	it('asks about lines from before History was on', async () => {
		historyEnabled.set(false);
		pushCaption(caption(1, 'before'));
		historyEnabled.set(true);
		pushCaption(caption(2, 'after'));

		await expect(prepareClose(stop)).resolves.toMatchObject({ prompt: true });
		// The one after is in the history, so it is not among those that closing would lose.
		expect(get(linesAtRisk)).toBe(1);
	});

	it('asks once History is switched off', async () => {
		pushCaption(caption(1, 'written'));
		await sessionHistory.flush();
		historyEnabled.set(false);

		await expect(prepareClose(stop)).resolves.toMatchObject({ prompt: true });
	});

	it('asks about a session deleted from the history, even while it was being written', async () => {
		let written!: () => void;
		mocks.writeHistory.mockImplementation(() => new Promise<void>((done) => (written = done)));
		pushCaption(caption(1, 'deleted'));
		await vi.waitFor(() => expect(mocks.writeHistory).toHaveBeenCalled());
		const deletion = sessionHistory.delete(mocks.writeHistory.mock.calls[0][0]);
		written();
		await deletion;

		await expect(prepareClose(stop)).resolves.toMatchObject({ prompt: true });
	});

	// A restored document numbers its lines as the run that crashed did, so an id the history
	// knows can be another line's.
	it('asks about a transcript restored from the recovery copy', async () => {
		pushCaption(caption(1, 'written'));
		await sessionHistory.flush();
		const { id } = get(transcript)[0];
		restoreTranscript([{ id, text: 'recovered', sourceText: '', origin: 'microphone' }]);

		await expect(prepareClose(stop)).resolves.toMatchObject({ prompt: true });
	});

	it('has every run of the transcript to vouch for', async () => {
		pushCaption(caption(1, 'first run'));
		applyStatus({ state: 'idle' });
		beginSession();
		startRunning();
		pushCaption(caption(1, 'second run'));

		await expect(prepareClose(stop)).resolves.toMatchObject({ prompt: false });
		expect(files.size).toBe(2);
	});
});

describe('a dictation the quit ends', () => {
	it('is settled after the stop, and calls the quit off when its text was not copied', async () => {
		const order: string[] = [];
		startRunning();
		const stop = async () => {
			order.push('stop');
			applyStatus({ state: 'idle' });
		};
		const settle = (kept: boolean) => async () => {
			order.push('settle');
			return kept;
		};
		expect(await prepareClose(stop, undefined, settle(true))).toEqual({
			endedSession: true,
			prompt: false,
			kept: true
		});
		expect(order).toEqual(['stop', 'settle']);
		expect(mocks.confirmClose).not.toHaveBeenCalled();

		expect(await prepareClose(stop, undefined, settle(false))).toMatchObject({ prompt: false });
		expect(mocks.confirmClose).toHaveBeenCalledOnce();
	});
});

describe('answering the prompt', () => {
	it('writes Markdown, records the save, retires the spool, and quits', async () => {
		pushCaption(caption(1, 'worth keeping'));

		await resolveClose('save', noStop);

		const [content, filename] = mocks.saveTranscript.mock.calls[0];
		expect(content).toContain('worth keeping');
		expect(filename).toMatch(/\.md$/);
		expect(get(transcriptDirty)).toBe(false);
		expect(get(savedPath)).toBe('C:\\Docs\\Live-translation\\transcript.md');
		expect(mocks.clearRecovery).toHaveBeenCalledTimes(1);
		expect(mocks.confirmClose).toHaveBeenCalledTimes(1);
		// The session was over, so there was nothing to stop or drop first.
		expect(noStop).not.toHaveBeenCalled();
		expect(mocks.discardWhisperPending).not.toHaveBeenCalled();
	});

	// D19: the quit prompt's Save always wrote Markdown, whatever the toolbar said.
	it('writes the format chosen in the transcript toolbar', async () => {
		exportFormat.set('vtt');
		pushCaption(caption(1, 'worth keeping'));

		await expect(resolveClose('save', noStop)).resolves.toBe(true);

		const [content, filename] = mocks.saveTranscript.mock.calls[0];
		expect(content).toMatch(/^WEBVTT/);
		expect(filename).toMatch(/\.vtt$/);
		expect(mocks.confirmClose).toHaveBeenCalledTimes(1);
	});

	// The toolbar disables a subtitle save without timing and says why; the prompt cannot, and
	// a save that threw would keep the app open with the text still unsaved.
	it('saves Markdown when the chosen subtitles need timing the transcript lacks', async () => {
		exportFormat.set('srt');
		restoreTranscript([{ id: 1, text: 'recovered', sourceText: '', origin: 'microphone' }]);

		await expect(resolveClose('save', noStop)).resolves.toBe(true);

		const [content, filename] = mocks.saveTranscript.mock.calls[0];
		expect(content).toContain('recovered');
		expect(filename).toMatch(/\.md$/);
		expect(get(exportFormat)).toBe('srt');
	});

	// Quitting on a write that did not land would lose exactly what the operator asked to keep.
	it('does not quit when the write fails', async () => {
		pushCaption(caption(1, 'worth keeping'));
		mocks.saveTranscript.mockRejectedValue(new Error('could not create "D:\\\\Docs"'));

		await expect(resolveClose('save', noStop)).rejects.toThrow('could not create');
		expect(mocks.confirmClose).not.toHaveBeenCalled();
		expect(get(transcriptDirty)).toBe(true);
	});

	it('discards by deleting the spool and quitting without writing a transcript', async () => {
		pushCaption(caption(1, 'not worth keeping'));

		await resolveClose('discard', noStop);

		expect(mocks.saveTranscript).not.toHaveBeenCalled();
		expect(mocks.clearRecovery).toHaveBeenCalledTimes(1);
		expect(mocks.confirmClose).toHaveBeenCalledTimes(1);
	});

	// The spool is a convenience; failing to remove it is not a reason to refuse to quit after
	// the operator has already said they do not want the text.
	it('still quits when the spool cannot be deleted', async () => {
		pushCaption(caption(1, 'not worth keeping'));
		mocks.clearRecovery.mockRejectedValue(new Error('file is locked'));

		await expect(resolveClose('discard', noStop)).resolves.toBe(true);
		expect(mocks.confirmClose).toHaveBeenCalledTimes(1);
	});
});

// Local transcription further behind than the quit waits for goes on while the question is up, and
// a caption it finished with the Save dialog open was in no file. Closing drops what it has left.
describe('saving while local transcription is still at work', () => {
	/** A core that ends its session once the backlog is dropped, `last` words on their way. It
	 *  answers the drop at once, and they come after. */
	function behind(last: Caption) {
		let ended = () => {};
		const over = new Promise<void>((resolve) => (ended = resolve));
		mocks.discardWhisperPending.mockImplementation(async () => {
			setTimeout(() => {
				pushCaption(last);
				applyStatus({ state: 'idle' });
				ended();
			}, 5);
		});
		return vi.fn(() => over);
	}

	it('drops the rest before the dialog opens, and the file has all that was captioned', async () => {
		startRunning();
		pushCaption(caption(1, 'before the stop'));
		const stop = behind(caption(3, 'just finished', false));
		await expect(prepareClose(stop, 0)).resolves.toEqual({ endedSession: true, prompt: true });
		pushCaption(caption(2, 'while the question was up'));

		await expect(resolveClose('save', stop)).resolves.toBe(true);

		expect(mocks.discardWhisperPending).toHaveBeenCalledBefore(mocks.saveTranscript);
		const [content] = mocks.saveTranscript.mock.calls[0];
		for (const text of ['before the stop', 'while the question was up', 'just finished'])
			expect(content).toContain(text);
		expect(mocks.confirmClose).toHaveBeenCalledOnce();
	});

	it('does not quit over a caption that is in no file, and does once it is saved', async () => {
		startRunning();
		pushCaption(caption(1, 'before'));
		// A session that does not end, whatever it is told.
		const stop = vi.fn(() => new Promise<void>(() => {}));
		mocks.saveTranscript.mockImplementationOnce(async () => {
			pushCaption(caption(2, 'while the dialog was open'));
			return 'C:\\Docs\\Live-translation\\transcript.md';
		});

		await expect(resolveClose('save', stop, 0)).resolves.toBe(false);
		expect(mocks.confirmClose).not.toHaveBeenCalled();
		expect(mocks.clearRecovery).not.toHaveBeenCalled();
		expect(get(linesAtRisk)).toBe(1);

		await expect(resolveClose('save', stop, 0)).resolves.toBe(true);
		expect(mocks.saveTranscript.mock.lastCall![0]).toContain('while the dialog was open');
		expect(mocks.confirmClose).toHaveBeenCalledOnce();
	});

	it('goes on with the save when the core cannot drop it', async () => {
		startRunning();
		pushCaption(caption(1, 'worth keeping'));
		mocks.discardWhisperPending.mockRejectedValue(new Error('no core'));
		const stop = vi.fn(async () => applyStatus({ state: 'idle' }));

		await expect(resolveClose('save', stop)).resolves.toBe(true);
		expect(mocks.saveTranscript).toHaveBeenCalledOnce();
	});

	// The core drops it as it quits.
	it('does not wait for it on a discard', async () => {
		startRunning();
		pushCaption(caption(1, 'not worth keeping'));
		const stop = vi.fn(() => new Promise<void>(() => {}));

		await expect(resolveClose('discard', stop)).resolves.toBe(true);
		expect(stop).not.toHaveBeenCalled();
		expect(mocks.confirmClose).toHaveBeenCalledOnce();
	});
});

describe('confirming before a live session ends', () => {
	// Issue #22: an accidental click on the window's X must not be what ends an event's
	// captions, so this is asked before anything is stopped rather than reported after.
	it('is needed while a session is live', () => {
		startRunning();
		expect(endsLiveSession()).toBe(true);
	});

	it('is not needed once the session has stopped', () => {
		startRunning();
		applyStatus({ state: 'idle' });
		expect(endsLiveSession()).toBe(false);
	});

	// Connecting and reconnecting are live too: capture is open and a provider socket is in
	// flight, so leaving costs the same thing it would mid-caption.
	it('is needed while a session is still connecting or reconnecting', () => {
		applyStatus({ state: 'connecting', origin: 'microphone' });
		expect(endsLiveSession()).toBe(true);

		applyStatus({ state: 'reconnecting', origin: 'microphone' });
		expect(endsLiveSession()).toBe(true);
	});

	it('is not needed for an idle app holding an unsaved transcript', () => {
		pushCaption(caption(1, 'from an earlier session'));
		expect(endsLiveSession()).toBe(false);
	});
});
