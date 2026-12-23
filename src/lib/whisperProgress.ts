// Local Whisper's backlog, per source, as the core reports it on `whisper-progress`. Shared
// rather than kept in the activity strip, because the quit prompt has to say how much audio
// leaving now would discard.

import { derived, writable } from 'svelte/store';
import { originStates } from './stores';
import { trackOrigin } from './types';
import type { Origin, Track, WhisperEngine, WhisperProgress } from './types';

/** Whisper transcribes 10-second windows: `WINDOW` in `src-tauri/src/whisper/segment.rs`. */
export const WINDOW_SECONDS = 10;
/** The most audio a session that keeps up still holds, in the whole seconds the strip
 *  shows. A window counts as pending from its first sample until its transcription
 *  completes (`Spool::complete` in `whisper/mod.rs`), and a cut can overshoot by one capture
 *  chunk of up to a second: 11 s. While it is transcribed, the next window fills, and the
 *  transcription has to finish within the 9 s of new audio that brings (a window keeps a
 *  second of overlap) or the backlog grows. So up to 20 s, 21 once rounded up, is a session
 *  keeping up; only beyond it is Whisper falling behind. */
export const KEEPING_UP_SECONDS = 2 * WINDOW_SECONDS + 1;

export const whisperProgress = writable<Partial<Record<Origin, WhisperProgress>>>({});

/** The larger backlog of `sources`, in whole seconds rounded up: they run side by side, so the
 *  longer one is how long finishing takes. */
function longest(sources: WhisperProgress[]): number {
	return Math.ceil(Math.max(0, ...sources.map((p) => p.pendingMs)) / 1000);
}

/** What the whole run has left to transcribe, in seconds. */
export const whisperPendingSeconds = derived(whisperProgress, (progress) =>
	longest(Object.values(progress))
);

/** What the sources that take no more audio have left to transcribe, in seconds; null while none
 *  is finishing. A source that has finished says so in its last report. */
export const whisperFinishingSeconds = derived(whisperProgress, (progress) => {
	const finishing = Object.values(progress).filter((p) => p.finalizing);
	return finishing.length > 0 ? longest(finishing) : null;
});

/** Whether every source still at work, a cloud one included, is finishing: after Stop, or when
 *  the others have ended. */
export const whisperOnlyFinishing = derived([originStates, whisperProgress], ([states, progress]) =>
	(Object.keys(states) as Track[]).every(
		(track) =>
			states[track] === 'idle' ||
			states[track] === 'error' ||
			progress[trackOrigin(track)]?.finalizing
	)
);

export function noteWhisperProgress(update: WhisperProgress) {
	whisperProgress.update((progress) => ({ ...progress, [update.origin]: update }));
}

/** Where the latest local session decodes, and why not on the graphics processor if that
 *  failed. Kept after the session, so the setup can say where the last one ran. */
export const whisperEngine = writable<WhisperEngine | undefined>(undefined);
