// A dictation from its start to its end: what stops it, what becomes of its words then, and where
// its captions go. The words and their way to the clipboard are the dictation controller's, and the
// capture is the session controller's; this is the order the two act in.

import { untrack } from 'svelte';
import { fromStore, get } from 'svelte/store';
import type { DictationController } from './dictationController.svelte';
import type { LaunchController } from './launchController.svelte';
import type { createSessionController } from './sessionController';
import { isRunning, noteActivity, run, statusMessage } from './stores';
import { api } from './tauri';
import type { Caption } from './types';
import { KEEPING_UP_SECONDS, whisperPendingSeconds } from './whisperProgress';

interface DictationRunParts {
	dictation: DictationController;
	session: Pick<ReturnType<typeof createSessionController>, 'busy' | 'stop' | 'settle'>;
	launch: Pick<LaunchController, 'opening'>;
	/** Whisper runs in this session, so there can be audio it has not transcribed yet. */
	whisperRuns: () => boolean;
}

/** Create it while a component initialises: an effect notices a dictation that ends by itself. */
export function createDictationRun({ dictation, session, launch, whisperRuns }: DictationRunParts) {
	const running = fromStore(isRunning);
	const busy = fromStore(session.busy);
	let ending = $state(false);
	let settling: Promise<void> | null = null;

	/** `ended` when the dictation ended by itself: its microphone or its engine failed. */
	async function end(copy: boolean, ended = false): Promise<void> {
		ending = true;
		try {
			// On Cancel, drop dictation immediately so nothing flashes on the idle stage while
			// capture drains; on Stop & copy, wait for the engine to drain final words first.
			if (!copy) await dictation.finish(false);
			// Nobody will read what Whisper still has to transcribe. Within a window or two the
			// drain is short, and leaves the model loaded for the next dictation.
			const discard = !copy && whisperRuns() && get(whisperPendingSeconds) > KEEPING_UP_SECONDS;
			if (discard) await api.discardWhisperPending().catch(() => {});
			await (ended ? session.settle() : session.stop());
			// The core reports the audio it was told to drop as a failure.
			if (discard) statusMessage.set('');
			// A failure that left no text has said why; "Nothing was heard" would contradict it.
			if (copy) await dictation.finish(!ended || dictation.hasText);
		} finally {
			ending = false;
		}
	}

	// If dictation ends unexpectedly (for instance a disconnected microphone or provider error),
	// keep and copy the speech that had arrived rather than losing it silently, the words the
	// engine still had to send included.
	const settle = () => (settling ??= end(true, true).finally(() => (settling = null)));
	$effect(() => {
		if (dictation.active && !ending && !running.current && !busy.current && !launch.opening)
			void untrack(settle);
	});

	return {
		/** Stop & copy, or the end of one that is ending by itself. */
		stop: () => settling ?? end(true),
		/** Cancel: the words are dropped and the clipboard is left alone. */
		cancel: () => end(false),
		/** End one that ended by itself; its text is copied once this is done. */
		settle,
		/** Take a caption of a dictation, so that it reaches neither the transcript nor the overlay;
		 *  false when it is another run's. One that comes after its dictation has ended is dropped. */
		noteCaption(caption: Caption): boolean {
			if (get(run).kind !== 'dictation') return false;
			if (dictation.active) {
				if (!(caption.final && !caption.text.trim())) noteActivity(caption.origin, 'caption');
				dictation.noteCaption(caption);
			}
			return true;
		}
	};
}
