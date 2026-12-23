import { get } from 'svelte/store';
import { asStatus, type AppError } from './errors';
import { t } from './i18n';
import { buildRecordingOptions, createEstimate, type RecordingChoice } from './recording';
import { options, pauseRequested, run } from './stores';
import { api } from './tauri';
import type { Recording, StartOptions, WhisperProgress } from './types';

/** Transcribe a recording: choosing the file, what the dialog then asks about it, and how far its
 *  run has come. The core holds the file itself and reads the one chosen last. */
export function createRecordingController(port: {
	/** The launch controller's start for a recording's run. */
	launch: (options: StartOptions) => Promise<void>;
}) {
	let choosing = $state(false);
	let asked = $state.raw<{ recording: Recording } | { problem: string | AppError } | null>(null);
	let current = $state.raw<Recording | null>(null);
	let reachedMs = $state(0);
	let leftMs = $state<number | null>(null);
	let stopped = $state(false);
	let estimate = createEstimate(0);

	/** Ask for a file, then open the dialog about it. Cancelled, everything stays as it was. */
	async function choose(): Promise<void> {
		if (choosing) return;
		choosing = true;
		try {
			const recording = await api.chooseRecording(get(t).recording.files);
			if (recording) asked = { recording };
		} catch (error) {
			asked = { problem: asStatus(error) };
		} finally {
			choosing = false;
		}
	}

	/** Show how far `recording` has come, as its run begins or, after this window was reloaded, goes
	 *  on. */
	function follow(recording: Recording) {
		current = recording;
		reachedMs = 0;
		leftMs = null;
		stopped = false;
		estimate = createEstimate(recording.durationMs ?? 0);
	}

	/** Transcribe the file the dialog is about, in place of the transcript on screen. */
	async function start(choice: RecordingChoice): Promise<void> {
		if (!asked || !('recording' in asked)) return;
		const { recording } = asked;
		asked = null;
		follow(recording);
		await port.launch(buildRecordingOptions(get(options), recording, choice));
	}

	return {
		choose,
		start,
		follow,
		/** The system's Open dialog is up, or the core is looking into the file. */
		get choosing() {
			return choosing;
		},
		/** The file the dialog asks about, or why the one chosen cannot be read. */
		get asked() {
			return asked;
		},
		/** Leave the dialog. */
		cancel() {
			asked = null;
		},
		/** The recording being transcribed, or the last one, until its result is dismissed. */
		get current() {
			return current;
		},
		dismiss() {
			current = null;
		},
		/** How far into the recording the transcript has got. */
		get reachedMs() {
			return reachedMs;
		},
		/** How long the rest will take, or null while that is not known. */
		get leftMs() {
			return leftMs;
		},
		/** The operator ended it before its end. */
		get stopped() {
			return stopped;
		},
		/** Stop was pressed. */
		noteStop() {
			if (get(run).kind === 'recording') stopped = true;
		},
		noteProgress(progress: WhisperProgress) {
			if (!current || get(run).kind !== 'recording') return;
			reachedMs = Math.max(reachedMs, progress.reachedMs);
			if (get(pauseRequested)) estimate.interrupt();
			else estimate.note(reachedMs, Date.now());
			leftMs = current.durationMs ? estimate.leftMs : null;
		}
	};
}

export type RecordingController = ReturnType<typeof createRecordingController>;
