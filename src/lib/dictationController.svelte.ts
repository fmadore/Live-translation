import { get } from 'svelte/store';
import { formatDictationText, joinDictationSegments } from './dictation';
import { asStatus, type AppError } from './errors';
import { overlayCleanSpeech, overlayFillerWords } from './stores';
import { api, isTauri } from './tauri';
import type { Caption } from './types';

/** Outcome of the last completed dictation run, shown in the idle stage until dismissed or
 *  replaced by a new dictation. */
export interface DictationResult {
	/** The plain text produced by the run (empty when nothing was heard). */
	text: string;
	/** True once the text has been written to the clipboard. */
	copied: boolean;
	/** Clipboard write failure, if copying did not succeed. The text stays on screen so the
	 *  operator can still select or retry copying it. */
	error: string | AppError | null;
}

export interface DictationPort {
	/** Write plain text to the system clipboard. Uses the Rust core on desktop (so copying
	 *  still succeeds if the window loses focus while the engine drains) and falls back to
	 *  `navigator.clipboard` in browser preview. */
	writeClipboard: (text: string) => Promise<void>;
	/** Whether to apply the operator's filler-word filter when formatting dictation output. */
	cleanSpeech?: () => boolean;
	fillerWords?: () => readonly string[];
}

function defaultWriteClipboard(text: string): Promise<void> {
	if (isTauri()) return api.writeClipboard(text);
	return navigator.clipboard.writeText(text);
}

/** How long a quit waits for the clipboard, which another program can hold. */
const CLIPBOARD_TIMEOUT_MS = 2000;

/** State and clipboard workflow for quick voice dictation.
 *
 *  Dictated turns stay completely separate from the meeting transcript, crash recovery spool,
 *  and saved history, so dictating a quick note never alters an open transcript or triggers
 *  the unsaved-changes quit prompt. */
export class DictationController {
	readonly #port: DictationPort;
	#pendingTurnId: number | null = null;
	#copiedTimer: ReturnType<typeof setTimeout> | undefined;
	/** The finished run's text on its way to the clipboard. */
	#finishing: Promise<DictationResult> | null = null;

	constructor(port: Partial<DictationPort> = {}) {
		this.#port = {
			writeClipboard: port.writeClipboard ?? defaultWriteClipboard,
			cleanSpeech: port.cleanSpeech ?? (() => get(overlayCleanSpeech)),
			fillerWords: port.fillerWords ?? (() => get(overlayFillerWords))
		};
	}

	/** Whether a dictation run is currently collecting turns. */
	active = $state(false);
	/** Finalised turns accumulated during the active dictation run. */
	segments = $state<string[]>([]);
	/** Current in-flight (non-final) turn text, if any. */
	interim = $state('');
	/** The last finished dictation result, kept visible for confirmation and re-copying. */
	lastResult = $state<DictationResult | null>(null);
	/** A clipboard write is in flight. */
	copying = $state(false);
	/** Brief confirmation after pressing Copy again. */
	copiedAgain = $state(false);

	/** Combined live preview while dictating: finalised turns plus the current interim. */
	get liveText(): string {
		return joinDictationSegments(this.interim ? [...this.segments, this.interim] : this.segments);
	}

	/** Whether any text has arrived so far during the current dictation. */
	get hasText(): boolean {
		return this.liveText.length > 0;
	}

	/** Start collecting a dictation run, clearing any previous result banner. `continued` keeps
	 *  the text of the run whose microphone was lost, so the clipboard ends up with all of it. */
	begin = (continued = false): void => {
		clearTimeout(this.#copiedTimer);
		this.#pendingTurnId = null;
		const before = continued ? this.lastResult?.text : '';
		this.segments = before ? [before] : [];
		this.interim = '';
		this.lastResult = null;
		this.copiedAgain = false;
		this.active = true;
	};

	/** Record one caption event from the active dictation run. */
	noteCaption = (caption: Caption): void => {
		if (!this.active) return;
		const text = caption.text.trim();
		const withdrawn = caption.final && !text;

		// A new turn id commits any previous in-flight turn so nothing is dropped when a
		// streaming engine advances without sending an explicit final.
		if (this.#pendingTurnId !== null && this.#pendingTurnId !== caption.turnId) {
			if (this.interim.trim()) this.segments = [...this.segments, this.interim.trim()];
			this.interim = '';
			this.#pendingTurnId = null;
		}

		if (withdrawn) {
			this.interim = '';
			this.#pendingTurnId = null;
			return;
		}

		if (caption.final) {
			if (text) this.segments = [...this.segments, text];
			this.interim = '';
			this.#pendingTurnId = null;
		} else {
			this.interim = text;
			this.#pendingTurnId = caption.turnId;
		}
	};

	/** End the current dictation run. When `copy` is true, formats the collected turns and
	 *  writes them to the clipboard (unless nothing was heard); when false (Cancel), discards
	 *  the run without touching the clipboard. A run already finished answers with its result,
	 *  once its text has reached the clipboard or failed to. */
	finish = async (copy: boolean): Promise<DictationResult | null> => {
		if (!this.active) return this.#finishing ?? this.lastResult;
		if (this.interim.trim()) {
			this.segments = [...this.segments, this.interim.trim()];
		}
		this.interim = '';
		this.#pendingTurnId = null;
		this.active = false;

		if (!copy) {
			this.segments = [];
			this.lastResult = null;
			return null;
		}

		const text = formatDictationText(this.segments, {
			cleanSpeech: this.#port.cleanSpeech?.(),
			fillerWords: this.#port.fillerWords?.()
		});
		this.segments = [];

		if (!text) {
			const empty: DictationResult = { text: '', copied: false, error: null };
			this.lastResult = empty;
			return empty;
		}

		this.#finishing = this.#writeToClipboard(text).finally(() => (this.#finishing = null));
		return this.#finishing;
	};

	/** Before a quit: what has to be waited for so that dictated words are not lost with the
	 *  window, or null when there is nothing. It answers whether they still are only in this
	 *  window — the clipboard refused them, or took too long. */
	settleForQuit = (): (() => Promise<boolean>) | null => {
		if (!this.active && !this.#finishing) return null;
		return async () => {
			const result = await Promise.race([
				this.finish(true),
				new Promise<undefined>((resolve) => setTimeout(resolve, CLIPBOARD_TIMEOUT_MS))
			]);
			return result === undefined || (!!result?.text && !result.copied);
		};
	};

	/** Copy the last dictated text to the clipboard again. */
	copyAgain = async (): Promise<void> => {
		const text = this.lastResult?.text;
		if (!text || this.copying) return;
		const result = await this.#writeToClipboard(text);
		if (result.copied) {
			clearTimeout(this.#copiedTimer);
			this.copiedAgain = true;
			this.#copiedTimer = setTimeout(() => {
				this.copiedAgain = false;
			}, 3000);
		}
	};

	/** Hide the last dictation result banner. */
	dismiss = (): void => {
		clearTimeout(this.#copiedTimer);
		this.copiedAgain = false;
		this.lastResult = null;
	};

	dispose = (): void => {
		clearTimeout(this.#copiedTimer);
	};

	async #writeToClipboard(text: string): Promise<DictationResult> {
		this.copying = true;
		try {
			await this.#port.writeClipboard(text);
			const result: DictationResult = { text, copied: true, error: null };
			this.lastResult = result;
			return result;
		} catch (error) {
			const result: DictationResult = { text, copied: false, error: asStatus(error) };
			this.lastResult = result;
			return result;
		} finally {
			this.copying = false;
		}
	}
}

export function createDictationController(port?: Partial<DictationPort>): DictationController {
	return new DictationController(port);
}
