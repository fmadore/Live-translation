// What a healthy core answers while nothing runs, shared by the two stand-ins for it: the
// Vitest mock (`tauriMock.ts`) and the Playwright one (`e2e/style/fakeCore.ts`).
//
// Dependency-free on purpose: the Playwright suite runs this in Node, outside Vite, so it can
// import nothing at runtime — no Vitest, no Svelte, no `#lib` alias. Type imports are erased.
//
// Test-only. Nothing in the app imports this, so it never reaches the bundle.

import type { BatchDeletion, BatchExport, ExportFile, HistoryListing } from '../history';
import type { Placement } from '../profiles';
import type {
	ApplicationList,
	AudioDevice,
	CurrentRun,
	DeepLVocabulary,
	GlobalShortcutStatus,
	ModelSpeed,
	OnDeviceReadiness,
	Recording,
	StoredRecovery,
	TipCatalog,
	TipPurchaseOutcome,
	UpdateStatus,
	WhisperCpuSupport,
	WhisperModelInfo,
	ZoomStatus
} from '../types';

/** `UpdateStatus::default()`: not a copy installed from GitHub. */
const INELIGIBLE_UPDATES: UpdateStatus = {
	eligible: false,
	checks: 'unanswered',
	ask: false,
	lastCheckedMs: null,
	available: null
};

/** How one command is answered. A thrown error, or a rejected promise, is the command failing. */
export type CommandHandler = (args: Record<string, unknown>) => unknown;

/** The newest run's number. It goes on from one stand-in core to the next: the window's modules
 *  outlive a test, and expect a new run to have a higher number than any before it. */
let run = 0;

/** The runs of a stand-in core, numbered as the core numbers them (`session/run.rs`): each start
 *  takes the next number, and what is emitted from then on belongs to that run. A test that plays
 *  an earlier run's late event gives its number itself. */
export function numberRuns() {
	let startedAt = 0;
	let open = false;
	const orElse = async (answer: unknown, number: number | null) => (await answer) ?? number;
	/** The run a test says goes on as the window loads, unless this core has begun one itself. */
	const goingOn = async (answer: unknown) => {
		const current = (await answer) as Omit<CurrentRun, 'run'> | null | undefined;
		if (!current) return null;
		if (!open) {
			run += 1;
			startedAt = Date.now() - current.elapsedMs;
			open = true;
		}
		return { run, ...current };
	};
	return {
		get newest() {
			return run;
		},
		/** Answer `cmd`: a start, a stop or the run going on with its number, where the test's own
		 *  answer names none. */
		answer(cmd: string, answer: () => unknown): unknown {
			if (cmd === 'start_session') {
				run += 1;
				startedAt = Date.now();
				open = true;
				return orElse(answer(), run);
			}
			if (cmd === 'stop_session') {
				const ended = open ? run : null;
				open = false;
				return orElse(answer(), ended);
			}
			if (cmd === 'current_run') return goingOn(answer());
			return answer();
		},
		/** An event as the core sends it: what comes from a run says which, and a status how long
		 *  the run has lasted. */
		mark(event: string, payload: unknown): unknown {
			if (event !== 'caption' && event !== 'status' && event !== 'usage') return payload;
			const elapsed = event === 'status' ? { elapsedMs: Date.now() - startedAt } : {};
			return { run, ...elapsed, ...(payload as object) };
		}
	};
}

/** The core on a machine with one microphone, one output and one display, no saved key, no
 *  Whisper model and nothing to recover. A command not listed here answers `null`, as the
 *  core's unit-returning ones do; every command that returns a value is listed, as
 *  `idleCore.test.ts` checks against `tauri.ts`. */
export const IDLE_CORE: Readonly<Record<string, CommandHandler>> = {
	whisper_cpu_support: (): WhisperCpuSupport => ({ supported: true, missing: [] }),
	whisper_models: (): WhisperModelInfo[] => [],
	// Ended before it was done, as by a session that starts.
	test_whisper_model: (): ModelSpeed | null => null,
	list_microphones: (): AudioDevice[] => [
		{ id: 'mic-1', name: 'Lectern microphone', isDefault: true }
	],
	list_outputs: (): AudioDevice[] => [{ id: 'render-1', name: 'Room speakers', isDefault: true }],
	list_applications: (): ApplicationList => ({ supported: true, applications: [] }),
	has_api_key: () => false,
	deepl_vocabulary: (): DeepLVocabulary => ({ glossaries: [], spokenTerms: [] }),
	ondevice_readiness: (): OnDeviceReadiness => ({
		ready: true,
		engine: 'built-in-demo',
		state: 'ready',
		canPrepare: false
	}),
	// The dialog cancelled.
	choose_recording: (): Recording | null => null,
	// The number of the run each began or ended: see `numberRuns`.
	start_session: () => null,
	stop_session: () => null,
	current_run: (): CurrentRun | null => null,
	text_scale_factor: () => 1,
	support_link_allowed: () => true,
	list_tips: (): TipCatalog => ({ available: false, products: [] }),
	purchase_tip: (): TipPurchaseOutcome => 'cancelled',
	// A copy that does not check for new versions, as every store build and this test machine
	// are: the start screen and Settings show nothing of it (issue #217).
	update_status: (): UpdateStatus => INELIGIBLE_UPDATES,
	check_for_update: (): UpdateStatus => INELIGIBLE_UPDATES,
	set_update_checks: (): UpdateStatus => INELIGIBLE_UPDATES,
	skip_update_version: (): UpdateStatus => INELIGIBLE_UPDATES,
	// One 1920×1080 display at 100%, with the overlay where `tauri.conf.json` creates it.
	display_layout: () => '0,0 1920x1080 100%',
	get_overlay_placement: (): Placement => ({ x: 320, y: 460, width: 1280, height: 160 }),
	// …which is on that display, so there is nothing to recover.
	recover_overlay_placement: () => false,
	// No other display for a second overlay.
	set_second_overlay: (): Placement | null => null,
	read_recovery: (): StoredRecovery | null => null,
	list_history: (): HistoryListing => ({ sessions: [], removed: [] }),
	// Nothing is shared with Zoom until the operator starts it, as `ZoomStatus::off` says.
	zoom_captions_status: (): ZoomStatus => ({
		state: 'off',
		lane: 0,
		origins: [],
		sent: 0,
		dropped: 0
	}),
	save_transcript: ({ filename }) => `C:\\Users\\Operator\\Documents\\${String(filename)}`,
	// Every file of a batch is written and every session deleted, as on a healthy disk; the
	// export's folder is the one the save dialog would offer.
	export_transcripts: ({ files }): BatchExport => ({
		directory: 'C:\\Users\\Operator\\Documents',
		written: (files as ExportFile[]).map((file) => file.filename),
		failed: []
	}),
	delete_histories: ({ ids }): BatchDeletion => ({ deleted: ids as string[], failed: [] }),
	write_recovery: () => 'C:\\Users\\Operator\\AppData\\Local\\Live Translation\\recovery.json',
	// The display the overlay came from is still there.
	undo_overlay_move: () => true,
	// Zoom takes the link: sharing starts with nothing sent yet.
	start_zoom_captions: ({ lane, origins }): ZoomStatus => ({
		state: 'sharing',
		lane: lane as ZoomStatus['lane'],
		origins: origins as ZoomStatus['origins'],
		sent: 0,
		dropped: 0
	}),
	// The system-wide keys: held while wanted, as on a machine where no other app has them.
	set_global_shortcuts: ({ enabled, sessionActive }): GlobalShortcutStatus => ({
		registered: enabled && sessionActive ? ['toggle-pause', 'toggle-overlay'] : [],
		failed: []
	})
};
