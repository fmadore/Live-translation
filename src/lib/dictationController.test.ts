import { describe, expect, it, vi } from 'vitest';
import { createDictationController } from './dictationController.svelte';
import type { Caption } from './types';

function caption(turnId: number, text: string, final: boolean): Caption {
	return {
		turnId,
		text,
		sourceText: '',
		final,
		origin: 'microphone',
		lane: 0,
		startMs: turnId * 1000,
		endMs: turnId * 1000 + 500
	};
}

describe('DictationController', () => {
	it('collects interims and finals, commits on turn change, and copies on finish', async () => {
		const writeClipboard = vi.fn().mockResolvedValue(undefined);
		const controller = createDictationController({
			writeClipboard,
			cleanSpeech: () => false,
			fillerWords: () => []
		});

		controller.begin();
		expect(controller.active).toBe(true);

		controller.noteCaption(caption(1, 'First', false));
		expect(controller.liveText).toBe('First');

		// Advancing to turn 2 commits turn 1's interim even without an explicit final.
		controller.noteCaption(caption(2, 'Second sentence.', true));
		expect(controller.segments).toEqual(['First', 'Second sentence.']);

		controller.noteCaption(caption(3, 'Trailing words', false));
		expect(controller.liveText).toBe('First Second sentence. Trailing words');

		const result = await controller.finish(true);
		expect(controller.active).toBe(false);
		expect(writeClipboard).toHaveBeenCalledWith('First Second sentence. Trailing words');
		expect(result).toEqual({
			text: 'First Second sentence. Trailing words',
			copied: true,
			error: null
		});
		expect(controller.lastResult).toEqual(result);
	});

	it('discards without touching the clipboard when cancelled', async () => {
		const writeClipboard = vi.fn().mockResolvedValue(undefined);
		const controller = createDictationController({ writeClipboard });

		controller.begin();
		controller.noteCaption(caption(1, 'Never mind', true));

		const result = await controller.finish(false);
		expect(result).toBeNull();
		expect(controller.active).toBe(false);
		expect(controller.lastResult).toBeNull();
		expect(writeClipboard).not.toHaveBeenCalled();
	});

	it('reports empty result without overwriting the clipboard when nothing was heard', async () => {
		const writeClipboard = vi.fn().mockResolvedValue(undefined);
		const controller = createDictationController({ writeClipboard });

		controller.begin();
		controller.noteCaption(caption(1, '   ', true));

		const result = await controller.finish(true);
		expect(writeClipboard).not.toHaveBeenCalled();
		expect(result).toEqual({ text: '', copied: false, error: null });
	});

	it('keeps dictated text and exposes error if clipboard write fails, and supports copyAgain', async () => {
		const writeClipboard = vi
			.fn()
			.mockRejectedValueOnce({ id: 'error.clipboardWrite', detail: 'busy' })
			.mockResolvedValueOnce(undefined);
		const controller = createDictationController({
			writeClipboard,
			cleanSpeech: () => false,
			fillerWords: () => []
		});

		controller.begin();
		controller.noteCaption(caption(1, 'Important note.', true));

		const failed = await controller.finish(true);
		expect(failed?.copied).toBe(false);
		expect(failed?.text).toBe('Important note.');
		expect(failed?.error).toEqual({ id: 'error.clipboardWrite', detail: 'busy' });

		await controller.copyAgain();
		expect(controller.lastResult).toEqual({
			text: 'Important note.',
			copied: true,
			error: null
		});
		expect(controller.copiedAgain).toBe(true);

		controller.dismiss();
		expect(controller.lastResult).toBeNull();
		controller.dispose();
	});
});

describe('text that has not reached the clipboard', () => {
	it('is kept by a dictation that continues after its microphone was lost', async () => {
		const writeClipboard = vi.fn().mockResolvedValue(undefined);
		const controller = createDictationController({ writeClipboard });
		controller.begin();
		controller.noteCaption(caption(1, 'Before the cable came out.', true));
		await controller.finish(true);

		controller.begin(true);
		controller.noteCaption(caption(1, 'And after.', true));
		await controller.finish(true);
		expect(writeClipboard).toHaveBeenLastCalledWith('Before the cable came out. And after.');

		controller.begin();
		expect(controller.liveText).toBe('');
	});

	it('holds a quit only while a dictation runs or is being copied', async () => {
		let answer!: (error?: Error) => void;
		const controller = createDictationController({
			writeClipboard: () =>
				new Promise((resolve, reject) => {
					answer = (error) => (error ? reject(error) : resolve());
				})
		});
		expect(controller.settleForQuit()).toBeNull();

		controller.begin();
		controller.noteCaption(caption(1, 'Copied.', true));
		void controller.finish(true);
		const copied = controller.settleForQuit()?.();
		answer();
		expect(await copied).toBe(false);

		controller.begin();
		controller.noteCaption(caption(1, 'Refused.', true));
		const refused = controller.settleForQuit()?.();
		answer(new Error('clipboard busy'));
		expect(await refused).toBe(true);
		expect(controller.lastResult?.text).toBe('Refused.');
		// Shown once: the operator can leave without copying it.
		expect(controller.settleForQuit()).toBeNull();
		expect(controller.holdsText).toBe(false);
	});

	it('holds one quit for text an earlier copy was refused, and tries the copy again', async () => {
		const writeClipboard = vi.fn().mockRejectedValue(new Error('clipboard busy'));
		const controller = createDictationController({ writeClipboard });
		const refuse = async () => {
			controller.begin();
			expect(controller.holdsText).toBe(true);
			controller.noteCaption(caption(1, 'Only here.', true));
			await controller.finish(true);
			expect(controller.holdsText).toBe(true);
		};
		await refuse();
		expect(await controller.settleForQuit()?.()).toBe(true);
		expect(controller.holdsText).toBe(false);
		expect(controller.settleForQuit()).toBeNull();

		await refuse();
		writeClipboard.mockResolvedValue(undefined);
		expect(await controller.settleForQuit()?.()).toBe(false);
		expect(writeClipboard).toHaveBeenLastCalledWith('Only here.');
		expect(controller.holdsText).toBe(false);
	});

	// A quit stops the session first, and the stop finishes the run: what is left to settle is
	// then a finished run with nothing to copy, or one whose text is on the clipboard already.
	it('writes nothing over the clipboard when a quit ends a silent dictation, and words once', async () => {
		const writeClipboard = vi.fn().mockResolvedValue(undefined);
		const controller = createDictationController({ writeClipboard });
		controller.begin();
		const silent = controller.settleForQuit();
		await controller.finish(true);
		expect(await silent?.()).toBe(false);
		expect(writeClipboard).not.toHaveBeenCalled();

		controller.begin();
		controller.noteCaption(caption(1, 'Said before leaving.', true));
		const spoken = controller.settleForQuit();
		await controller.finish(true);
		expect(await spoken?.()).toBe(false);
		expect(writeClipboard.mock.calls).toEqual([['Said before leaving.']]);
	});

	it('puts back the text of the run it was to continue when the new one does not start', async () => {
		const controller = createDictationController({
			writeClipboard: vi.fn().mockRejectedValue(new Error('clipboard busy'))
		});
		controller.begin();
		controller.noteCaption(caption(1, 'Before.', true));
		const before = await controller.finish(true);
		controller.begin(true);
		controller.abort();
		expect(controller.active).toBe(false);
		expect(controller.lastResult).toEqual(before);

		// A dictation of its own did not start either: the refused text is still nowhere else.
		controller.begin();
		controller.abort();
		expect(controller.lastResult).toEqual(before);
	});

	it('keeps what the clipboard refused behind later dictations until copied or dismissed', async () => {
		const writeClipboard = vi.fn().mockRejectedValueOnce(new Error('clipboard busy'));
		const controller = createDictationController({ writeClipboard });
		const dictate = async (text: string, copy = true) => {
			controller.begin();
			controller.noteCaption(caption(1, text, true));
			await controller.finish(copy);
		};
		await dictate('Refused.');
		await dictate('Cancelled.', false);
		expect(controller.lastResult?.text).toBe('Refused.');

		writeClipboard.mockResolvedValue(undefined);
		await dictate('Copied.');
		expect(controller.lastResult?.text).toBe('Copied.');
		expect(controller.holdsText).toBe(true);
		controller.dismiss();
		expect(controller.lastResult).toMatchObject({ text: 'Refused.', copied: false });

		await controller.copyAgain();
		expect(controller.holdsText).toBe(false);
		controller.dismiss();
		expect(controller.lastResult).toBeNull();

		// Dismissed instead of copied: the operator has let it go.
		writeClipboard.mockRejectedValueOnce(new Error('clipboard busy'));
		await dictate('Refused too.');
		controller.dismiss();
		await dictate('Cancelled.', false);
		expect(controller.lastResult).toBeNull();
		expect(controller.holdsText).toBe(false);
	});

	it('leaves a newer copy on the clipboard when a quit finds an older text refused', async () => {
		const writeClipboard = vi.fn().mockRejectedValueOnce(new Error('clipboard busy'));
		const controller = createDictationController({ writeClipboard });
		for (const text of ['Older.', 'Newer.']) {
			controller.begin();
			controller.noteCaption(caption(1, text, true));
			await controller.finish(true);
		}
		expect(await controller.settleForQuit()?.()).toBe(true);
		expect(writeClipboard).toHaveBeenLastCalledWith('Newer.');
		expect(controller.lastResult?.text).toBe('Older.');
		// Shown once, as any refused text is.
		expect(controller.settleForQuit()).toBeNull();
	});

	it('gives a refused text back when the dictation that went on from it is cancelled', async () => {
		const writeClipboard = vi.fn().mockRejectedValueOnce(new Error('clipboard busy'));
		const controller = createDictationController({ writeClipboard });
		controller.begin();
		controller.noteCaption(caption(1, 'Before.', true));
		await controller.finish(true);
		controller.begin(true);
		await controller.finish(false);
		expect(controller.lastResult?.text).toBe('Before.');

		// Copied with the rest, it is no longer kept apart.
		controller.begin(true);
		controller.noteCaption(caption(1, 'And after.', true));
		await controller.finish(true);
		expect(writeClipboard).toHaveBeenLastCalledWith('Before. And after.');
		expect(controller.holdsText).toBe(false);
		controller.dismiss();
		expect(controller.lastResult).toBeNull();
	});

	it('keeps a text the clipboard refuses once the next dictation has begun', async () => {
		let refuse!: (error: Error) => void;
		const controller = createDictationController({
			writeClipboard: () => new Promise((_, reject) => (refuse = reject))
		});
		controller.begin();
		controller.noteCaption(caption(1, 'Slow to refuse.', true));
		const copy = controller.finish(true);
		controller.begin();
		refuse(new Error('clipboard busy'));
		await copy;
		await controller.finish(false);
		expect(controller.lastResult?.text).toBe('Slow to refuse.');
	});

	it('does not let a clipboard that never answers hold a quit', async () => {
		vi.useFakeTimers();
		try {
			const controller = createDictationController({ writeClipboard: () => new Promise(() => {}) });
			controller.begin();
			controller.noteCaption(caption(1, 'Stuck.', true));
			const settled = controller.settleForQuit()?.();
			await vi.advanceTimersByTimeAsync(2000);
			expect(await settled).toBe(true);
		} finally {
			vi.useRealTimers();
		}
	});
});
