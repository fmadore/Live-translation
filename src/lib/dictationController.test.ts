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
