// The operator page against a scripted core. Tauri's own IPC mocks stand in for `src-tauri`
// (`#lib/testing/tauriMock`), so the real `tauri.ts`, the page's controllers and its child
// components all run as they do in the app, and the test plays the core: it answers commands
// and emits `status` and `caption` events the way the built-in demo does. Everything is found
// by role and accessible name, so rearranging the page does not break these tests; changing
// what the operator can see and do does.

import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { get } from 'svelte/store';
import { mockTauri, type TauriMock } from '#lib/testing/tauriMock.js';
import { IDLE_CORE } from '#lib/testing/idleCore.js';
import { OVERLAY_GEOMETRY_KEY } from '#lib/overlayGeometry.js';
import { describeError, type AppError } from '#lib/errors.js';
import { encodeRecovery } from '#lib/document.js';
import type {
	Caption,
	CurrentRun,
	StartOptions,
	StatusUpdate,
	WhisperModelInfo,
	WhisperProgress
} from '#lib/types.js';

// The stores read their preferences as they load, and in this pool storage outlives a test
// file, so the page is imported only once nothing is stored.
localStorage.clear();
const { default: Page } = await import('./+page.svelte');
const { applyStatus, clearTranscript, markers, options, stageView, transcript, whisperModels } =
	await import('#lib/stores.js');
const { decodeSession, historyEnabled } = await import('#lib/history.js');
const { idlePauseMinutes } = await import('#lib/spendingGuard.js');
const { aiConsent } = await import('#lib/aiConsent.js');
const { DEFAULT_START_OPTIONS } = await import('#lib/startOptions.js');
const { exportFormat } = await import('#lib/exportFormat.js');
const { formatTranscript } = await import('#lib/transcript.js');
const { en, locale } = await import('#lib/i18n/index.js');

let core: TauriMock;

beforeEach(() => {
	locale.set('en');
	clearTranscript();
	applyStatus({ state: 'idle' });
	options.set({ ...DEFAULT_START_OPTIONS });
	exportFormat.set('markdown');
	stageView.set('live');
	// What a window that has just opened knows: no list of the installed models yet.
	whisperModels.set([]);
	// jsdom has no canvas. The caption-face probe already treats a missing context as nothing
	// to measure with; this only keeps jsdom from complaining about it.
	vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
	core = mockTauri();
	// As `SessionManager::stop` does: the whole-session idle status goes out before the
	// command returns.
	core.handle('stop_session', async () => {
		await core.emit('status', { state: 'idle' } satisfies StatusUpdate);
	});
});

afterEach(async () => {
	// Unmounted before the mock goes: the page unsubscribes from its events through it.
	cleanup();
	await core.dispose();
	vi.restoreAllMocks();
});

const DEMO_LINES = [
	[
		'This is a built-in demonstration',
		'This is a built-in demonstration of the live caption display.'
	],
	[
		'Captions appear in the operator window',
		'Captions appear in the operator window and in the presentation overlay.'
	]
] as const;

/** Choose the keyless demo, the engine every machine can run. */
async function chooseDemo() {
	await fireEvent.click(await screen.findByRole('button', { name: /^Built-in demo/ }));
	await screen.findByRole('button', { name: 'Start demo subtitles' });
}

/** Press Start and play the core's side of `ondevice::run_session`: Connecting, Running,
 *  then each line as a partial and a final on its own turn, timed on the session clock. */
async function runDemo() {
	const started = core.callsTo('start_session').length;
	const start = screen.getByRole('button', { name: 'Start demo subtitles' });
	await waitFor(() => expect(start).toBeEnabled());
	await fireEvent.click(start);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(started + 1));
	await core.emit('status', { state: 'connecting', origin: 'microphone' } satisfies StatusUpdate);
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	for (const [i, [partial, text]] of DEMO_LINES.entries()) {
		const startMs = i * 3000;
		const turn = { turnId: i + 1, sourceText: '', origin: 'microphone', lane: 0, startMs } as const;
		const interim: Caption = { ...turn, text: partial, final: false, endMs: startMs + 900 };
		const complete: Caption = { ...turn, text, final: true, endMs: startMs + 2400 };
		await core.emit('caption', interim);
		await core.emit('caption', complete);
	}
	await screen.findByRole('button', { name: 'Stop captions' });
}

async function stop() {
	await fireEvent.click(screen.getByRole('button', { name: 'Stop captions' }));
	await screen.findByRole('button', { name: 'Start demo subtitles' });
}

it('runs the built-in demo from Start to Stop and keeps its transcript', async () => {
	render(Page);
	await chooseDemo();
	await runDemo();

	expect(core.callsTo('start_session')[0].options).toMatchObject({
		provider: 'ondevice',
		mode: 'transcribe',
		source: 'microphone'
	});
	const live = screen.getByRole('region', { name: 'Transcript' });
	await waitFor(() => expect(live).toHaveTextContent(DEMO_LINES[0][1]));
	expect(live).toHaveTextContent(DEMO_LINES[1][1]);

	await stop();
	expect(core.callsTo('stop_session')).toHaveLength(1);
	// Idle, the page still shows the transcript, from the same monitor.
	const kept = screen.getByRole('region', { name: 'Transcript' });
	expect(kept).toHaveTextContent(DEMO_LINES[0][1]);
	expect(kept).toHaveTextContent(DEMO_LINES[1][1]);
	expect(within(screen.getByRole('main')).getByText('Unsaved')).toBeInTheDocument();
});

/** Choose a recording and start it, with the core's side played up to its first words. */
async function transcribeRecording() {
	core.handle('whisper_models', (): WhisperModelInfo[] => [
		{
			id: 'base',
			bytes: 57_000_000,
			downloadedBytes: 0,
			installed: true,
			downloading: false,
			inUse: false
		}
	]);
	core.handle('choose_recording', () => ({ name: 'interview.mp3', durationMs: 2_710_000 }));
	// Whatever engine the setup is on, and nothing is asked about sending audio to it.
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'gemini', mode: 'translate', source: 'both' });
	render(Page);
	await fireEvent.click(await screen.findByRole('button', { name: 'Transcribe a recording…' }));
	const dialog = await screen.findByRole('dialog', { name: 'Transcribe a recording' });
	await fireEvent.click(within(dialog).getByRole('button', { name: 'Transcribe' }));
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'connecting', origin: 'system' } satisfies StatusUpdate);
	await core.emit('status', { state: 'running', origin: 'system' } satisfies StatusUpdate);
	const line = { sourceText: '', origin: 'system', lane: 0, final: true } as const;
	await core.emit('caption', {
		...line,
		turnId: 1,
		text: 'Thank you for having me.',
		startMs: 62_000,
		endMs: 64_000
	} satisfies Caption);
	await core.emit('whisper-progress', {
		origin: 'system',
		pendingMs: 28_000,
		finalizing: false,
		reachedMs: 760_000
	});
}

it('transcribes a recording to its end, and leaves its transcript to be saved', async () => {
	await transcribeRecording();
	expect(core.callsTo('start_session')[0].options).toMatchObject({
		provider: 'whisper',
		mode: 'transcribe',
		recording: { name: 'interview.mp3', durationMs: 2_710_000 }
	});
	// The transcript it replaces is gone, and so is the copy kept of it against a crash.
	expect(core.callsTo('clear_recovery')).toHaveLength(1);
	const stage = within(screen.getByRole('main'));
	const progress = await stage.findByRole('progressbar', { name: 'Transcribing' });
	await waitFor(() => expect(progress).toHaveAttribute('aria-valuetext', '12:40 of 45:10'));
	expect(stage.getByText('interview.mp3')).toBeInTheDocument();
	expect(stage.getByText('Thank you for having me.')).toBeInTheDocument();
	// It is not live: nobody reads it on the overlay, and nothing of it is heard or sent.
	expect(stage.queryByRole('tab')).toBeNull();
	expect(stage.queryByText(/Audio waiting to be processed/)).toBeNull();
	expect(screen.queryByRole('button', { name: 'Hide overlay' })).toBeNull();
	expect(screen.queryByRole('button', { name: /marker/i })).toBeNull();
	expect(screen.getByRole('button', { name: 'Stop transcribing' })).toBeInTheDocument();

	// Read to its end, the source ends by itself and the window closes the run.
	await core.emit('whisper-progress', {
		origin: 'system',
		pendingMs: 0,
		finalizing: true,
		reachedMs: 2_710_000
	});
	await core.emit('status', { state: 'idle', origin: 'system' } satisfies StatusUpdate);
	await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
	expect(await stage.findAllByText('Transcribed to the end.')).not.toHaveLength(0);
	expect(stage.queryByRole('progressbar', { name: 'Transcribing' })).toBeNull();
	expect(stage.getByText('Unsaved')).toBeInTheDocument();
	// Its result stands where the setup check does, until it is dismissed.
	expect(stage.queryByText('Before you start')).toBeNull();
	await fireEvent.click(stage.getByRole('button', { name: 'Dismiss' }));
	expect(stage.queryByText('interview.mp3')).toBeNull();
	expect(stage.getByText('Before you start')).toBeInTheDocument();
	expect(stage.getByText('Thank you for having me.')).toBeInTheDocument();
});

it('says where a recording was stopped', async () => {
	await transcribeRecording();
	const stage = within(screen.getByRole('main'));
	await stage.findByText(/12:40 of 45:10/);
	await fireEvent.click(screen.getByRole('button', { name: 'Stop transcribing' }));
	expect(await stage.findAllByText('Stopped at 12:40.')).not.toHaveLength(0);
	expect(get(transcript)[0]).toMatchObject({ startMs: 62_000, endMs: 64_000 });
});

// U4: Start makes way for Stop as the run begins, and Stop for Start as it ends. The button
// pressed goes with that swap, so the keyboard is handed to the one that replaced it rather
// than dropped on the page — and the pressed button stays focusable while it is busy, or the
// keyboard would be gone before the swap.
it('hands the keyboard from Start to Stop as the session starts, and back as it stops', async () => {
	render(Page);
	await chooseDemo();
	let answer!: () => void;
	core.handle('start_session', () => new Promise<void>((resolve) => (answer = resolve)));
	const start = screen.getByRole('button', { name: 'Start demo subtitles' });
	await waitFor(() => expect(start).toBeEnabled());
	start.focus();
	await fireEvent.click(start);

	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	expect(start).toHaveAccessibleName('Starting…');
	expect(start).toHaveAttribute('aria-disabled', 'true');
	expect(start).toHaveAttribute('aria-busy', 'true');
	expect(start).toHaveFocus();
	// Unavailable all the same: a second press does not start a second session.
	await fireEvent.click(start);
	expect(core.callsTo('start_session')).toHaveLength(1);

	await core.emit('status', { state: 'connecting', origin: 'microphone' } satisfies StatusUpdate);
	answer();
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	const stopButton = await screen.findByRole('button', { name: 'Stop captions' });
	await waitFor(() => expect(stopButton).toHaveFocus());

	await fireEvent.click(stopButton);
	const startAgain = await screen.findByRole('button', { name: 'Start demo subtitles' });
	await waitFor(() => expect(startAgain).toHaveFocus());
});

// U7: `start_session` can answer before any source has reported. Start stays busy until the
// run's first status, so a second press does not restart the run just begun, and the keyboard
// still goes to Stop when it appears.
it('holds Start between the start being answered and the run’s first status', async () => {
	render(Page);
	await chooseDemo();
	const start = screen.getByRole('button', { name: 'Start demo subtitles' });
	await waitFor(() => expect(start).toBeEnabled());
	start.focus();
	await fireEvent.click(start);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));

	// Answered, and nothing reported yet.
	await waitFor(() => expect(start).toHaveAccessibleName('Starting…'));
	expect(start).toHaveAttribute('aria-disabled', 'true');
	expect(start).toHaveFocus();
	await fireEvent.click(start);
	await fireEvent.keyDown(window, { key: ' ', code: 'Space', ctrlKey: true, shiftKey: true });
	expect(core.callsTo('start_session')).toHaveLength(1);

	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	const stopButton = await screen.findByRole('button', { name: 'Stop captions' });
	await waitFor(() => expect(stopButton).toHaveFocus());
});

// Issue #124: the whole transcript in the stage while the meeting goes on, with the turn still
// being spoken at its foot, and the choice kept for the next session.
it('reads the transcript in the stage instead of the live turns, and remembers the choice', async () => {
	render(Page);
	await chooseDemo();
	await runDemo();
	expect(screen.getByRole('heading', { name: 'On screen now' })).toBeInTheDocument();

	await fireEvent.click(screen.getByRole('tab', { name: 'Transcript' }));
	expect(get(stageView)).toBe('transcript');
	expect(screen.getByRole('tabpanel', { name: 'Transcript' })).toBeInTheDocument();
	expect(screen.queryByRole('heading', { name: 'On screen now' })).toBeNull();
	await core.emit('caption', {
		turnId: 3,
		text: 'A third line still being spoken',
		sourceText: '',
		final: false,
		origin: 'microphone',
		lane: 0,
		startMs: 6000,
		endMs: 6500
	} satisfies Caption);
	const log = screen.getByRole('region', { name: 'Transcript' });
	await waitFor(() => expect(log).toHaveTextContent('A third line still being spoken'));
	expect(log).toHaveTextContent(DEMO_LINES[0][1]);

	await stop();
	await runDemo();
	expect(screen.getByRole('tab', { name: 'Transcript' })).toHaveAttribute('aria-selected', 'true');
});

/** Whisper's base model, downloaded, so the default engine can start. */
const BASE_INSTALLED: WhisperModelInfo = {
	id: 'base',
	bytes: 59_707_625,
	installed: true,
	downloading: false,
	downloadedBytes: 0,
	inUse: false
};

// Whisper's translate task: English captions with no original speech under them. The caption
// language follows the rule every engine does, and a second language saved for a cloud engine
// stays in the setup but is never sent.
it('translates into English with local Whisper, with no original line and no second language', async () => {
	options.set({ ...DEFAULT_START_OPTIONS, targetLanguage: 'fr', secondTargetLanguage: 'de' });
	core.handle('whisper_models', () => [BASE_INSTALLED]);
	render(Page);
	await fireEvent.click(await screen.findByRole('button', { name: /^Live translation/ }));
	await fireEvent.click(screen.getByRole('button', { name: /^On this computer/ }));
	const start = screen.getByRole('button', { name: 'Start translating' });
	expect(
		(await screen.findAllByText('Whisper does not support French — choose another language.'))
			.length
	).toBeGreaterThanOrEqual(2);
	expect(start).toBeDisabled();

	options.update((setup) => ({ ...setup, targetLanguage: 'en' }));
	await waitFor(() => expect(start).toBeEnabled());
	await fireEvent.click(start);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	expect(core.callsTo('start_session')[0].options).toMatchObject({
		provider: 'whisper-translate',
		mode: 'translate',
		targetLanguage: 'en',
		secondTargetLanguage: null
	});
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await core.emit('caption', {
		turnId: 1,
		text: 'We begin with the colonial archive.',
		sourceText: '',
		final: true,
		origin: 'microphone',
		lane: 0,
		startMs: 0,
		endMs: 2400
	} satisfies Caption);
	const live = screen.getByRole('region', { name: 'Transcript' });
	await waitFor(() => expect(live).toHaveTextContent('We begin with the colonial archive.'));
	// The stage shows the caption alone: no empty line where the original speech would go.
	expect(document.querySelector('.turn-source')).toBeNull();
	expect(document.querySelector('.turn-caption')).toHaveTextContent(
		'We begin with the colonial archive.'
	);
	await fireEvent.click(screen.getByRole('button', { name: 'Stop captions' }));
	await screen.findByRole('button', { name: 'Start translating' });
	// The saved setup still has the second language for the next cloud engine.
	expect(get(options).secondTargetLanguage).toBe('de');
});

// The list of installed models used to be read only by the panels shown for a local engine. A
// window that opened on a cloud engine had none, so a source that failed was never offered
// offline Whisper, and the run ended instead of waiting for an answer.
it('offers offline Whisper when a cloud engine fails in a window that opened on it', async () => {
	aiConsent.set(['Mistral']);
	core.handle('has_api_key', () => true);
	core.handle('whisper_models', () => [BASE_INSTALLED]);
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'mistral' });
	render(Page);
	const start = await screen.findByRole('button', { name: 'Start subtitles' });
	await waitFor(() => expect(start).toBeEnabled());
	await fireEvent.click(start);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await screen.findByRole('button', { name: 'Stop captions' });
	await core.emit('status', {
		state: 'error',
		origin: 'microphone',
		message: { id: 'error.providerStopped', detail: 'Mistral — quota' }
	} satisfies StatusUpdate);

	expect(await screen.findByRole('region', { name: en.fallback.region })).toBeInTheDocument();
	expect(screen.getByRole('button', { name: 'Stop captions' })).toBeInTheDocument();
	// Read once: with nothing being downloaded there is nothing to follow.
	expect(core.callsTo('whisper_models')).toHaveLength(1);
});

// U1: every source of a run fails, and the core keeps what is left of that session until it is
// stopped, with an Idle that carries the failure again. When the rehearsal was what stopped it,
// that Idle took the rehearsal's rail with it (the saved source, its meter and its cost) and put
// the old failure back on the status line.
it('rehearses on the sample after a run that ended by itself, without its old failure', async () => {
	const failure: AppError = { id: 'error.whisperSession', detail: 'decoder stalled' };
	core.handle('whisper_models', () => [BASE_INSTALLED]);
	core.handle('stop_session', () => core.emit('status', { state: 'idle', message: failure }));
	render(Page);
	const start = await screen.findByRole('button', { name: 'Start subtitles' });
	await waitFor(() => expect(start).toBeEnabled());
	await fireEvent.click(start);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await screen.findByRole('button', { name: 'Stop captions' });
	await core.emit('status', {
		state: 'error',
		origin: 'microphone',
		message: failure
	} satisfies StatusUpdate);
	const rehearse = await screen.findByRole('button', { name: 'Rehearse' });
	expect(screen.getAllByText(/decoder stalled/).length).toBeGreaterThan(0);

	await waitFor(() => expect(rehearse).toBeEnabled());
	await fireEvent.click(rehearse);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(2));
	expect(core.callsTo('start_session')[1].options).toMatchObject({ rehearsal: 'en' });
	await core.emit('status', { state: 'connecting', origin: 'system' } satisfies StatusUpdate);
	await core.emit('status', { state: 'running', origin: 'system' } satisfies StatusUpdate);
	await screen.findByRole('button', { name: 'Stop captions' });

	expect(
		screen.getByText('A sample recording is playing — nothing in the room is being captured.')
	).toBeInTheDocument();
	expect(screen.getByText('Sample')).toBeInTheDocument();
	expect(screen.getByRole('meter', { name: 'Remote' })).toBeInTheDocument();
	expect(screen.queryByRole('meter', { name: 'Room' })).toBeNull();
	expect(screen.queryAllByText(/decoder stalled/)).toHaveLength(0);
});

// U11: a message the window makes itself is worded where it is shown, as the core's are, so a
// change of interface language re-words the one already on screen.
it('re-words a blocked start on the status line when the interface language changes', async () => {
	options.set({ ...DEFAULT_START_OPTIONS, targetLanguage: 'fr' });
	core.handle('whisper_models', () => [BASE_INSTALLED]);
	render(Page);
	await fireEvent.click(await screen.findByRole('button', { name: /^Live translation/ }));
	await fireEvent.click(screen.getByRole('button', { name: /^On this computer/ }));
	const english = 'Whisper does not support French — choose another language.';
	// The setup sheet and pre-flight checklist say it already; the shortcut, which Start's
	// disabled state cannot stop, says it again on the status line (sr-only + visible) once
	// the model list has made the engine ready.
	await waitFor(async () => {
		await fireEvent.keyDown(window, { code: 'Space', ctrlKey: true, shiftKey: true });
		expect(screen.getAllByText(english)).toHaveLength(4);
	});
	expect(core.callsTo('start_session')).toHaveLength(0);

	locale.set('fr');
	await waitFor(() => expect(screen.queryAllByText(english)).toHaveLength(0));
	expect(screen.getAllByText(/^Whisper ne prend pas en charge la langue français/)).toHaveLength(4);
});

it('re-words a failed save in the quit prompt when the interface language changes', async () => {
	render(Page);
	await chooseDemo();
	await runDemo();
	await stop();
	core.handle('save_transcript', () => {
		throw { id: 'error.transcriptWrite', detail: 'disk full' } satisfies AppError;
	});

	await core.emit('close-requested');
	await fireEvent.click(await screen.findByRole('button', { name: 'Save and close' }));
	expect(await screen.findByRole('alert')).toHaveTextContent(
		'Could not save: The transcript could not be written (disk full)'
	);
	expect(core.callsTo('confirm_close')).toHaveLength(0);

	locale.set('fr');
	await waitFor(() =>
		expect(screen.getByRole('alert')).toHaveTextContent(
			'Enregistrement impossible : La transcription n’a pas pu être écrite (disk full)'
		)
	);
});

// F2: the overlay reopens where it was last placed on these displays, as the page mounts and
// through the command that clamps it to a display that is there.
it('reopens the overlay where it was last placed on this display layout', async () => {
	const placement = { x: 48, y: 880, width: 1824, height: 160 };
	const layout = String(IDLE_CORE.display_layout({}));
	localStorage.setItem(OVERLAY_GEOMETRY_KEY, JSON.stringify([{ layout, placement }]));
	try {
		render(Page);
		await waitFor(() => expect(core.callsTo('set_overlay_placement')).toEqual([{ placement }]));
	} finally {
		localStorage.removeItem(OVERLAY_GEOMETRY_KEY);
	}
});

// S5: the monitor used to be mounted once while a session ran and again after it, so each
// Start and Stop put the copy window back to its default, scrolled a log the operator had
// scrolled up back to the bottom, and forgot a save under way. It is mounted once now.
it('keeps the copy window, the scroll position and a save under way through Start and Stop', async () => {
	render(Page);
	await chooseDemo();
	await runDemo();
	await fireEvent.change(screen.getByRole('combobox', { name: 'What to copy' }), {
		target: { value: '30' }
	});
	// Scrolled up, away from the newest line, so the log offers the way back.
	const log = screen.getByRole('region', { name: 'Transcript' });
	Object.defineProperties(log, {
		scrollHeight: { configurable: true, value: 600 },
		clientHeight: { configurable: true, value: 180 }
	});
	log.scrollTop = 0;
	await fireEvent.scroll(log);
	expect(await screen.findByRole('button', { name: 'Jump to latest' })).toBeInTheDocument();

	let written!: (path: string) => void;
	core.handle('save_transcript', () => new Promise<string>((resolve) => (written = resolve)));
	await fireEvent.click(screen.getByRole('button', { name: 'Export' }));
	await fireEvent.click(screen.getByRole('button', { name: 'Save as…' }));
	await waitFor(() => expect(core.callsTo('save_transcript')).toHaveLength(1));

	await stop();
	expect(screen.getByRole('region', { name: 'Transcript' })).toBe(log);
	expect(screen.getByRole('combobox', { name: 'What to copy' })).toHaveValue('30');
	expect(screen.getByRole('button', { name: 'Jump to latest' })).toBeInTheDocument();
	expect(screen.getByRole('button', { name: 'Save as…' })).toHaveAttribute('aria-busy', 'true');

	written('C:\\Users\\Operator\\Documents\\transcript.md');
	await waitFor(() =>
		expect(screen.getByRole('button', { name: 'Save as…' })).toHaveAttribute('aria-busy', 'false')
	);
	expect(within(screen.getByRole('main')).getByText('Saved')).toBeInTheDocument();
});

// U14: the crash-recovery opt-in lived only under the transcript, which an idle window shows
// once a session has left one, so it could not be chosen before the first session.
it('offers the recovery copy in Settings before any session has run', async () => {
	render(Page);
	expect(screen.queryByRole('checkbox', { name: /recovery copy/ })).toBeNull();
	await fireEvent.click(screen.getByRole('button', { name: 'Open settings' }));
	await fireEvent.click(await screen.findByRole('tab', { name: 'Transcript history' }));
	const recovery = screen.getByRole('checkbox', { name: /recovery copy/ });
	expect(recovery).not.toBeChecked();
	await fireEvent.click(recovery);
	expect(localStorage.getItem('recovery.enabled')).toBe('true');
	await fireEvent.click(recovery);
	await waitFor(() => expect(core.callsTo('clear_recovery').length).toBeGreaterThan(0));
});

// D19: each mount of the monitor used to start from Markdown, and the quit prompt's Save wrote
// Markdown whatever was chosen.
it('keeps the chosen export format through Start and Stop, and saves it on quit', async () => {
	render(Page);
	await chooseDemo();
	await runDemo();
	await fireEvent.click(screen.getByRole('button', { name: 'Export' }));
	await fireEvent.change(screen.getByRole('combobox', { name: 'Export format' }), {
		target: { value: 'srt' }
	});

	await stop();
	expect(screen.getByRole('combobox', { name: 'Export format' })).toHaveValue('srt');

	await runDemo();
	// Folded again for the new session.
	expect(screen.queryByRole('combobox', { name: 'Export format' })).toBeNull();
	await fireEvent.click(screen.getByRole('button', { name: 'Export' }));
	expect(screen.getByRole('combobox', { name: 'Export format' })).toHaveValue('srt');
	await stop();

	await core.emit('close-requested');
	await fireEvent.click(await screen.findByRole('button', { name: 'Save and close' }));
	await waitFor(() => expect(core.callsTo('confirm_close')).toHaveLength(1));
	const [saved] = core.callsTo('save_transcript');
	expect(saved.filename).toMatch(/\.srt$/);
	expect(saved.content).toMatch(/^1\n00:00:00,000 --> 00:00:02,400\n/);
	expect(saved.content).toContain(DEMO_LINES[1][1]);
});

// Closing waits eight seconds for local transcription, which can be minutes behind and goes on while
// the questions are up. What it had finished by the time the Save dialog opened was in the file, and
// what it finished while that was open was in none.
it('saves on quit all that local transcription finished, and drops the rest before it asks where', async () => {
	core.handle('whisper_models', () => [BASE_INSTALLED]);
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', whisperModel: 'base' });
	const behind = (pendingMs: number) =>
		core.emit('whisper-progress', {
			origin: 'microphone',
			pendingMs,
			finalizing: true,
			reachedMs: 9000
		} satisfies WhisperProgress);
	// It stops once the backlog is done, or dropped. The drop is answered at once; a last line and
	// the Idle come after.
	let drained = () => {};
	const over = new Promise<void>((resolve) => (drained = resolve));
	core.handle('stop_session', () => over);
	core.handle('discard_whisper_pending', () => {
		setTimeout(() => {
			void core
				.emit('caption', said(3, 'Finished as it was dropped.'))
				.then(() => core.emit('status', { state: 'idle' } satisfies StatusUpdate))
				.then(drained);
		}, 50);
		return null;
	});
	vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'], shouldAdvanceTime: true });
	try {
		render(Page);
		await pressButton('Start subtitles');
		await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
		await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
		await core.emit('caption', said(1, 'Before the stop.'));
		await core.emit('close-requested');
		await pressButton('Stop and close');
		await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
		await vi.advanceTimersByTimeAsync(8000);

		const question = await screen.findByRole('dialog', {
			name: 'Save this transcript before closing?'
		});
		expect(question).toHaveTextContent('1 line has not been saved');
		await behind(52_000);
		await waitFor(() => expect(question).toHaveTextContent('still has 52 s of audio to process'));
		expect(question).not.toHaveTextContent('the last captions collected');
		await core.emit('caption', said(2, 'While the question was up.'));
		await waitFor(() => expect(question).toHaveTextContent('2 lines have not been saved'));

		await pressButton('Save and close');
		await waitFor(() => expect(core.callsTo('confirm_close')).toHaveLength(1));
		const [saved] = core.callsTo('save_transcript');
		for (const text of ['Before the stop.', 'While the question was up.', 'as it was dropped.'])
			expect(saved.content).toContain(text);
		expect(core.callsTo('discard_whisper_pending')).toHaveLength(1);
	} finally {
		vi.useRealTimers();
	}
});

// The theme is the operator's window only: picking one repaints the page, tells the native
// title bar, and is kept for the next launch, where `app.html` reads it before the first frame.
it('applies a chosen theme to the page and its title bar, and keeps it', async () => {
	const { theme } = await import('#lib/theme.js');
	try {
		render(Page);
		await fireEvent.click(screen.getByRole('button', { name: 'Open settings' }));
		await fireEvent.click(await screen.findByRole('tab', { name: 'App' }));
		const choices = within(screen.getByRole('group', { name: 'Theme' }));
		expect(choices.getByRole('button', { name: 'System' })).toHaveAttribute('aria-pressed', 'true');

		await fireEvent.click(choices.getByRole('button', { name: 'Light' }));
		expect(choices.getByRole('button', { name: 'Light' })).toHaveAttribute('aria-pressed', 'true');
		expect(choices.getByRole('button', { name: 'System' })).toHaveAttribute(
			'aria-pressed',
			'false'
		);
		expect(document.documentElement).toHaveAttribute('data-theme', 'light');
		expect(localStorage.getItem('appearance.theme')).toBe('light');
		await waitFor(() =>
			expect(core.callsTo('plugin:window|set_theme').at(-1)).toEqual({
				label: 'operator',
				value: 'light'
			})
		);

		// "System" hands the title bar back to Windows rather than naming a mode.
		await fireEvent.click(choices.getByRole('button', { name: 'System' }));
		await waitFor(() =>
			expect(core.callsTo('plugin:window|set_theme').at(-1)).toEqual({
				label: 'operator',
				value: null
			})
		);
	} finally {
		theme.set('system');
	}
});

// Sharing with Zoom outlives Stop and Start, and the window that reloads mid-meeting: it asks
// the core where sharing stands as it loads, and follows its events from then on.
it('picks up a Zoom share already running, and follows what the core reports', async () => {
	core.handle('zoom_captions_status', () => ({
		state: 'sharing',
		lane: 0,
		origins: ['microphone'],
		sent: 7,
		dropped: 0
	}));
	render(Page);
	const button = await screen.findByRole('button', { name: 'Zoom captions: sharing' });

	await core.emit('zoom-captions', {
		state: 'refused',
		lane: 0,
		origins: ['microphone'],
		sent: 7,
		dropped: 1,
		httpStatus: 403
	});
	await waitFor(() => expect(button).toHaveAccessibleName('Zoom captions: refused'));

	await fireEvent.click(button);
	const dialog = await screen.findByRole('dialog', { name: 'Captions in Zoom' });
	expect(button).toHaveAttribute('aria-expanded', 'true');
	expect(within(dialog).getByRole('status')).toHaveTextContent(
		'Zoom refused this link. It may have expired: copy a new API token.'
	);
	// Closing it leaves sharing as it was: the dialog is a view of the share, not its owner.
	await fireEvent.keyDown(window, { key: 'Escape' });
	await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
	expect(button).toHaveAttribute('aria-expanded', 'false');
	expect(button).toHaveAccessibleName('Zoom captions: refused');
	expect(core.callsTo('stop_zoom_captions')).toHaveLength(0);
});

// F4 and F5 from the keyboard: Ctrl+Shift+M asks for a marker while captioning, Ctrl+F opens
// find over the transcript reader and nowhere else, and neither opens the browser's own.
it('adds a marker and finds in the transcript from the keyboard', async () => {
	vi.stubGlobal('CSS', { highlights: new Map() });
	vi.stubGlobal('Highlight', class {});
	Range.prototype.getBoundingClientRect = () => new DOMRect();
	render(Page);
	await chooseDemo();
	await runDemo();

	const find = new KeyboardEvent('keydown', { code: 'KeyF', ctrlKey: true, cancelable: true });
	window.dispatchEvent(find);
	expect(find.defaultPrevented).toBe(true);
	// On the live view there is nothing to find in.
	expect(screen.queryByRole('search')).toBeNull();

	await fireEvent.keyDown(window, { code: 'KeyM', ctrlKey: true, shiftKey: true });
	const label = await screen.findByRole('textbox', { name: 'Marker text (optional)' });
	await fireEvent.input(label, { target: { value: 'Questions' } });
	await fireEvent.keyDown(label, { key: 'Enter' });
	await fireEvent.submit(label.closest('form')!);
	expect(await screen.findByRole('heading', { name: 'Questions' })).toBeInTheDocument();

	await fireEvent.click(screen.getByRole('tab', { name: 'Transcript' }));
	await fireEvent.keyDown(window, { code: 'KeyF', ctrlKey: true });
	const field = await screen.findByRole('searchbox', { name: 'Find in the transcript' });
	await fireEvent.input(field, { target: { value: 'questions' } });
	await waitFor(() =>
		expect(within(screen.getByRole('search')).getByRole('status')).toHaveTextContent('1 of 1')
	);
	await fireEvent.keyDown(field, { key: 'Escape' });
	expect(screen.queryByRole('search')).toBeNull();
	await stop();
	vi.unstubAllGlobals();
});

it('dictates from the microphone and copies to the clipboard without altering the transcript', async () => {
	const installed: WhisperModelInfo[] = [
		{
			id: 'base',
			bytes: 57_000_000,
			installed: true,
			downloading: false,
			downloadedBytes: 0,
			inUse: false
		}
	];
	core.handle('whisper_models', () => installed);
	core.handle('whisper_cpu_support', () => ({ supported: true, missing: [] }));
	core.handle('write_clipboard', () => null);
	// Even when the meeting setup captures system audio, Dictate uses the microphone directly.
	options.set({
		...DEFAULT_START_OPTIONS,
		provider: 'whisper',
		mode: 'transcribe',
		source: 'system'
	});

	render(Page);
	const dictate = await screen.findByRole('button', { name: 'Dictate' });
	await waitFor(() => expect(dictate).toBeEnabled());
	await fireEvent.click(dictate);

	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	expect(core.callsTo('start_session')[0].options).toMatchObject({
		provider: 'whisper',
		mode: 'transcribe',
		source: 'microphone',
		secondTargetLanguage: null,
		dropMicEcho: false,
		dictate: true
	});

	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	const stopAndCopy = await screen.findByRole('button', { name: 'Stop & copy' });
	await core.emit('caption', {
		turnId: 1,
		text: 'Quick voice note.',
		sourceText: '',
		final: true,
		origin: 'microphone',
		lane: 0,
		startMs: 0,
		endMs: 900
	} satisfies Caption);

	const region = screen.getByRole('region', { name: 'Dictation' });
	expect(region).toHaveTextContent('Quick voice note.');
	// Dictation never adds lines to the meeting transcript.
	expect(screen.queryByRole('region', { name: 'Transcript' })).toBeNull();

	await fireEvent.click(stopAndCopy);
	await waitFor(() => expect(core.callsTo('write_clipboard')).toHaveLength(1));
	expect(core.callsTo('write_clipboard')[0]).toEqual({ text: 'Quick voice note.' });
	const result = await screen.findByRole('region', { name: 'Dictation' });
	expect(within(result).getByText('Copied to clipboard — paste with Ctrl+V')).toBeInTheDocument();
	expect(screen.queryByRole('region', { name: 'Transcript' })).toBeNull();

	await fireEvent.click(screen.getByRole('button', { name: 'Copy again' }));
	await waitFor(() => expect(core.callsTo('write_clipboard')).toHaveLength(2));

	await fireEvent.click(screen.getByRole('button', { name: 'Dismiss' }));
	expect(screen.queryByRole('region', { name: 'Dictation' })).toBeNull();
});

it('cancels dictation without writing to the clipboard and disables Dictate for the built-in demo', async () => {
	const installed: WhisperModelInfo[] = [
		{
			id: 'base',
			bytes: 57_000_000,
			installed: true,
			downloading: false,
			downloadedBytes: 0,
			inUse: false
		}
	];
	core.handle('whisper_models', () => installed);
	core.handle('whisper_cpu_support', () => ({ supported: true, missing: [] }));
	core.handle('write_clipboard', () => null);
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', mode: 'transcribe' });

	render(Page);
	const dictate = await screen.findByRole('button', { name: 'Dictate' });
	await waitFor(() => expect(dictate).toBeEnabled());
	await fireEvent.click(dictate);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await core.emit('caption', {
		turnId: 1,
		text: 'Discard me.',
		sourceText: '',
		final: true,
		origin: 'microphone',
		lane: 0,
		startMs: 0,
		endMs: 500
	} satisfies Caption);

	await fireEvent.click(await screen.findByRole('button', { name: 'Cancel' }));
	const dictateAgain = await screen.findByRole('button', { name: 'Dictate' });
	await waitFor(() => expect(dictateAgain).not.toHaveAttribute('aria-disabled', 'true'));
	expect(core.callsTo('write_clipboard')).toHaveLength(0);
	expect(screen.queryByRole('region', { name: 'Dictation' })).toBeNull();

	await chooseDemo();
	expect(screen.getByRole('button', { name: 'Dictate' })).toBeDisabled();
});

// How a dictation ends, with every order the core's answers can come in, is tested without the
// window (`dictationRun.svelte.test.ts`). Here is what the window adds: its buttons, the retry of
// a lost microphone and the quit.

/** Start a dictation on an installed Whisper model, and play the core's first status. */
async function dictate() {
	core.handle('whisper_models', () => [
		{
			id: 'base',
			bytes: 57_000_000,
			installed: true,
			downloading: false,
			downloadedBytes: 0,
			inUse: false
		} satisfies WhisperModelInfo
	]);
	core.handle('whisper_cpu_support', () => ({ supported: true, missing: [] }));
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', mode: 'transcribe' });
	render(Page);
	const button = await screen.findByRole('button', { name: 'Dictate' });
	await waitFor(() => expect(button).toBeEnabled());
	await fireEvent.click(button);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await screen.findByRole('button', { name: 'Stop & copy' });
}

const said = (turnId: number, text: string): Caption => ({
	turnId,
	text,
	sourceText: '',
	final: true,
	origin: 'microphone',
	lane: 0,
	startMs: turnId * 1000,
	endMs: turnId * 1000 + 900
});

it('continues as a dictation when its microphone is retried', async () => {
	core.handle('write_clipboard', () => null);
	await dictate();
	await core.emit('caption', said(1, 'Before.'));
	await core.emit('status', {
		state: 'error',
		origin: 'microphone',
		message: { id: 'error.micStream' }
	} satisfies StatusUpdate);
	await waitFor(() => expect(core.callsTo('write_clipboard')).toHaveLength(1));

	await fireEvent.click(await screen.findByRole('button', { name: en.devices.alone.retry }));
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(2));
	expect(core.callsTo('start_session')[1].options).toMatchObject({ dictate: true });
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await core.emit('caption', said(1, 'After.'));
	await fireEvent.click(await screen.findByRole('button', { name: 'Stop & copy' }));
	await waitFor(() => expect(core.callsTo('write_clipboard')).toHaveLength(2));
	expect(core.callsTo('write_clipboard')[1]).toEqual({ text: 'Before. After.' });
	expect(screen.queryByRole('region', { name: 'Transcript' })).toBeNull();
});

// What a run streams depends on its kind, and is worked out once for all that shows it
// (`runStreams`). The setup's own count is the pre-flight row's.
it('counts a dictation as the one stream it is, whatever the setup captures', async () => {
	aiConsent.set(['Gemini']);
	core.handle('has_api_key', () => true);
	options.set({
		...DEFAULT_START_OPTIONS,
		mode: 'translate',
		provider: 'gemini',
		targetLanguage: 'fr',
		secondTargetLanguage: 'de',
		source: 'both'
	});
	render(Page);
	const button = await screen.findByRole('button', { name: 'Dictate' });
	await waitFor(() => expect(button).toBeEnabled());
	expect(screen.getByText('×2 sources')).toBeInTheDocument();
	expect(screen.getByText('×2 languages')).toBeInTheDocument();
	await fireEvent.click(button);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	expect(await screen.findByText(en.cost.estimate)).toBeInTheDocument();
	expect(screen.queryByText(/^×2/)).toBeNull();
	await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
	await screen.findByRole('button', { name: 'Dictate' });
});

// The guard's own notice has a Resume, but it can be dismissed.
it('resumes a dictation the spending guard paused, by its button or by the Pause key', async () => {
	aiConsent.set(['Mistral']);
	core.handle('has_api_key', () => true);
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'mistral', mode: 'transcribe' });
	idlePauseMinutes.set(5);
	// Only the date is moved by hand; the session clock goes on ticking.
	vi.useFakeTimers({ toFake: ['Date'] });
	try {
		render(Page);
		const button = await screen.findByRole('button', { name: 'Dictate' });
		await waitFor(() => expect(button).toBeEnabled());
		await fireEvent.click(button);
		await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
		await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
		vi.setSystemTime(Date.now() + 6 * 60_000);
		await waitFor(() => expect(core.callsTo('pause_session')).toHaveLength(1), { timeout: 3000 });
		await core.emit('status', { state: 'paused', origin: 'microphone' } satisfies StatusUpdate);

		await fireEvent.click(await screen.findByRole('button', { name: en.guard.dismiss }));
		expect(screen.queryByRole('button', { name: /on the overlay/ })).toBeNull();
		const panel = screen.getByRole('region', { name: 'Dictation' });
		expect(panel).toHaveTextContent(en.dictation.paused);
		await fireEvent.click(screen.getByRole('button', { name: 'Resume' }));
		await waitFor(() => expect(core.callsTo('pause_session')).toHaveLength(2));
		await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
		await waitFor(() => expect(panel).toHaveTextContent(en.dictation.listening));
		expect(screen.queryByRole('button', { name: 'Resume' })).toBeNull();

		await fireEvent.keyDown(window, { code: 'KeyP', key: 'P', ctrlKey: true, shiftKey: true });
		await waitFor(() => expect(core.callsTo('pause_session')).toHaveLength(3));
		await core.emit('tray-command', 'toggle-pause');
		await waitFor(() => expect(core.callsTo('pause_session')).toHaveLength(4));
		expect(core.callsTo('pause_session').map(({ paused }) => paused)).toEqual([
			true,
			false,
			true,
			false
		]);
		await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
		await screen.findByRole('button', { name: 'Dictate' });
	} finally {
		vi.useRealTimers();
		idlePauseMinutes.set(0);
	}
});

it('does not quit on a dictation the clipboard refused, and quits the next time', async () => {
	core.handle('write_clipboard', () => Promise.reject({ id: 'error.clipboardWrite' }));
	await dictate();
	await core.emit('caption', said(1, 'Keep this.'));
	await core.emit('close-requested');
	await fireEvent.click(await screen.findByRole('button', { name: en.prompt.activeSession.stop }));
	const panel = await screen.findByRole('region', { name: 'Dictation' });
	await waitFor(() => expect(panel).toHaveTextContent('Keep this.'));
	await waitFor(() => expect(core.callsTo('show_operator')).not.toHaveLength(0));
	expect(core.callsTo('confirm_close')).toHaveLength(0);

	await waitFor(async () => {
		await core.emit('close-requested');
		expect(core.callsTo('confirm_close')).not.toHaveLength(0);
	});
});

it('holds the window for dictated text the clipboard refused', async () => {
	core.handle('write_clipboard', () => Promise.reject({ id: 'error.clipboardWrite' }));
	await dictate();
	await core.emit('caption', said(1, 'Keep this.'));
	await fireEvent.click(screen.getByRole('button', { name: 'Stop & copy' }));
	await screen.findByText(en.dictation.copyFailed, { selector: ':not(.sr-only)' });
	await waitFor(() =>
		expect(core.callsTo('set_close_guard').at(-1)).toEqual({
			guard: true,
			reason: en.prompt.signOut
		})
	);
	await core.emit('close-requested');
	await waitFor(() => expect(core.callsTo('write_clipboard')).toHaveLength(2));
	await waitFor(() =>
		expect(core.callsTo('set_close_guard').at(-1)).toMatchObject({ guard: false })
	);
	expect(core.callsTo('confirm_close')).toHaveLength(0);
	await core.emit('close-requested');
	await waitFor(() => expect(core.callsTo('confirm_close')).toHaveLength(1));
});

// ---- A run that ends by itself ------------------------------------------------------------
// The core reports the failure at once and goes on holding the session: a cloud engine can send
// the end of the sentence seconds later, and the core lets go only when it is asked to stop.

const micLost = {
	state: 'error',
	origin: 'microphone',
	message: { id: 'error.micStream' }
} satisfies StatusUpdate;

/** What the page's status regions say to a screen reader. */
const spoken = () => screen.getAllByRole('status').map((region) => region.textContent);

async function pressButton(name: string) {
	const button = await screen.findByRole('button', { name });
	await waitFor(() => expect(button).toBeEnabled());
	await fireEvent.click(button);
}

/** A meeting on a cloud engine, its sources running. */
async function meet(setup: Partial<StartOptions> = {}) {
	aiConsent.set(['Mistral']);
	core.handle('has_api_key', () => true);
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'mistral', mode: 'transcribe', ...setup });
	render(Page);
	await pressButton('Start subtitles');
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await screen.findByRole('button', { name: 'Stop captions' });
}

/** What the engine still has to send when its run is stopped, sent once the test lets it: the
 *  words, then the run's Idle, then the answer, as `SessionManager::stop_active` does. */
function drains(...words: Caption[]) {
	let release = () => {};
	const drained = new Promise<void>((resolve) => (release = resolve));
	core.handle('stop_session', async () => {
		await drained;
		for (const caption of words.splice(0)) await core.emit('caption', caption);
		await core.emit('status', { state: 'idle' } satisfies StatusUpdate);
	});
	return () => release();
}

const logged = () => get(transcript).map((line) => line.text);

it('stops a run whose microphone was lost, and logs its last words once', async () => {
	const release = drains(said(2, 'We turn to the budget for next year.'));
	await meet();
	await core.emit('caption', said(1, 'Good morning.'));
	await core.emit('caption', { ...said(2, 'We turn to'), final: false } satisfies Caption);
	await core.emit('status', micLost);
	await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
	// Nobody pressed Stop, so nothing says that something is under way.
	expect(screen.getByRole('button', { name: 'Start subtitles' })).toBeEnabled();
	release();
	await waitFor(() =>
		expect(logged()).toEqual(['We turn to the budget for next year.', 'Good morning.'])
	);
	// Why it ended is still said, by the banner and to a screen reader.
	expect(screen.getByRole('region', { name: en.devices.lost })).toBeInTheDocument();
	expect(spoken()).toContain(describeError(micLost.message, en));
	expect(core.callsTo('stop_session')).toHaveLength(1);
});

it('finishes one run before the next, each with its own words', async () => {
	const files = new Map<string, string>();
	core.handle('write_history', ({ id, contents }) => files.set(String(id), String(contents)));
	core.handle('append_history', ({ id, contents }) =>
		files.set(String(id), files.get(String(id)) + String(contents))
	);
	historyEnabled.set(true);
	try {
		const release = drains(said(2, 'The end of the first.'));
		await meet();
		await core.emit('caption', said(1, 'The first.'));
		await core.emit('status', micLost);
		await pressButton('Start subtitles');
		await screen.findByRole('button', { name: 'Starting…' });
		expect(core.callsTo('start_session')).toHaveLength(1);

		const first = core.run;
		release();
		await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(2));
		await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
		await core.emit('caption', { ...said(3, 'Late, from the first.'), run: first });
		await core.emit('caption', said(1, 'The second.'));
		await fireEvent.click(await screen.findByRole('button', { name: 'Stop captions' }));
		await screen.findByRole('button', { name: 'Start subtitles' });
		expect(logged()).toEqual(['The second.', 'The end of the first.', 'The first.']);
		await waitFor(() => {
			const records = [...files].map(([id, contents]) => decodeSession(contents, id));
			expect(records.map((record) => record?.lines.map((line) => line.text))).toEqual([
				['The end of the first.', 'The first.'],
				['The second.']
			]);
		});
	} finally {
		historyEnabled.set(false);
	}
});

it('does not dictate the last words of a meeting that ended by itself', async () => {
	core.handle('write_clipboard', () => null);
	const release = drains(said(2, 'The end of the meeting.'));
	await meet();
	await core.emit('status', micLost);
	await pressButton('Dictate');
	release();
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(2));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await core.emit('caption', said(1, 'My own note.'));
	await fireEvent.click(await screen.findByRole('button', { name: 'Stop & copy' }));
	await waitFor(() => expect(core.callsTo('write_clipboard')).toEqual([{ text: 'My own note.' }]));
	expect(logged()).toEqual(['The end of the meeting.']);
});

it('copies a dictation that ended by itself before the next one begins', async () => {
	let copied = () => {};
	core.handle('write_clipboard', () => new Promise<void>((resolve) => (copied = resolve)));
	const release = drains(said(2, 'And its end.'));
	await dictate();
	await core.emit('caption', said(1, 'The first note.'));
	await core.emit('status', micLost);
	await pressButton('Dictate');
	expect(core.callsTo('write_clipboard')).toEqual([]);
	release();
	await waitFor(() =>
		expect(core.callsTo('write_clipboard')).toEqual([{ text: 'The first note. And its end.' }])
	);
	expect(core.callsTo('start_session')).toHaveLength(1);
	copied();
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(2));
	core.handle('write_clipboard', () => null);
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await core.emit('caption', said(1, 'The second note.'));
	await fireEvent.click(await screen.findByRole('button', { name: 'Stop & copy' }));
	await waitFor(() =>
		expect(core.callsTo('write_clipboard').at(-1)).toEqual({ text: 'The second note.' })
	);
});

// The microphone can fail to open before the other source has said anything.
it('goes on with the source that opened when the other did not', async () => {
	aiConsent.set(['Mistral']);
	core.handle('has_api_key', () => true);
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'mistral', source: 'both' });
	render(Page);
	await pressButton('Start subtitles');
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { ...micLost, message: { id: 'error.micCapture' } });
	await screen.findByRole('region', { name: en.devices.lost });
	await core.emit('status', { state: 'connecting', origin: 'system' } satisfies StatusUpdate);
	await core.emit('status', { state: 'running', origin: 'system' } satisfies StatusUpdate);
	await screen.findByRole('button', { name: 'Stop captions' });
	expect(core.callsTo('stop_session')).toHaveLength(0);
});

// A sample, or a recording, has an end of its own.
it('leaves the window idle, with its lines, when the only source comes to its end', async () => {
	core.handle('whisper_models', () => [BASE_INSTALLED]);
	render(Page);
	await pressButton('Rehearse');
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'running', origin: 'system' } satisfies StatusUpdate);
	await core.emit('caption', {
		...said(1, 'The whole sample.'),
		origin: 'system'
	} satisfies Caption);
	await core.emit('status', { state: 'idle', origin: 'system' } satisfies StatusUpdate);
	await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
	await waitFor(() =>
		expect(screen.getByRole('button', { name: 'Start subtitles' })).toBeEnabled()
	);
	expect(screen.getByText(en.state.idle)).toBeInTheDocument();
	expect(logged()).toEqual(['The whole sample.']);
});

// ---- One clock ----------------------------------------------------------------------------

// The core loads a local model before it starts the clock its captions are timed by. A marker
// was timed from the press on Start, and stood after the sentences that followed it.
it('puts a marker before what was said after it, however long the model took to load', async () => {
	core.handle('whisper_models', () => [BASE_INSTALLED]);
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', mode: 'transcribe' });
	const pressed = Date.parse('2026-12-23T10:00:00Z');
	vi.useFakeTimers({ toFake: ['Date'], now: pressed });
	try {
		core.handle('start_session', () => void vi.setSystemTime(pressed + 8000));
		render(Page);
		await pressButton('Start subtitles');
		await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
		await core.emit('status', { state: 'running', origin: 'microphone', elapsedMs: 0 });
		await screen.findByRole('button', { name: 'Stop captions' });
		vi.setSystemTime(pressed + 68_000);
		await fireEvent.keyDown(window, { key: 'M', code: 'KeyM', ctrlKey: true, shiftKey: true });
		const field = await screen.findByLabelText(en.marker.field);
		await fireEvent.input(field, { target: { value: 'Questions' } });
		await fireEvent.submit(field.closest('form')!);
		for (const [turn, seconds] of [60, 63, 69].entries())
			await core.emit('caption', {
				...said(turn, `Sentence ${turn}.`),
				startMs: seconds * 1000 + 200,
				endMs: seconds * 1000 + 2000
			});
		// Within half a second: the harness moves the clock on a little each time it waits.
		expect(get(markers)[0].atMs / 1000).toBeCloseTo(60, 0);
		const subtitles = formatTranscript(get(transcript), 'vtt', new Date(pressed), undefined, {
			markers: get(markers)
		});
		expect(subtitles).toContain('Questions');
		expect(subtitles.indexOf('Questions')).toBeLessThan(subtitles.indexOf('Sentence 0.'));
		await fireEvent.click(screen.getByRole('button', { name: 'Stop captions' }));
		await screen.findByRole('button', { name: 'Start subtitles' });
	} finally {
		vi.useRealTimers();
	}
});

// ---- A window reloaded during a run -------------------------------------------------------

/** What the core answers a page that loads `seconds` into a run on the microphone. */
const goingOn = (seconds: number, rest: Partial<CurrentRun> = {}): Omit<CurrentRun, 'run'> => ({
	elapsedMs: seconds * 1000,
	options: get(options),
	paused: false,
	statuses: [{ state: 'running', origin: 'microphone' }],
	...rest
});

/** The setup the page finds as it loads. */
function onWhisper() {
	core.handle('whisper_models', () => [BASE_INSTALLED]);
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', mode: 'transcribe' });
}

const spooled = () => ({
	path: 'C:\\recovery\\transcript.json',
	contents: encodeRecovery(
		[2, 1].map((id) => ({
			id,
			text: `Sentence ${id}.`,
			sourceText: '',
			origin: 'microphone' as const,
			startMs: id * 100_000,
			endMs: id * 100_000 + 900
		})),
		new Date()
	)
});

// macOS loads a window again when its web process dies. The core goes on capturing and sending
// audio all the while, and the page that could stop it was gone for good.
it('takes up the session that went on while the window was reloaded', async () => {
	const files = new Map<string, string>();
	core.handle('write_history', ({ id, contents }) => files.set(String(id), String(contents)));
	historyEnabled.set(true);
	try {
		onWhisper();
		core.handle('current_run', () => goingOn(90));
		render(Page);
		const button = await screen.findByRole('button', { name: 'Stop captions' });
		expect(screen.getByText(/^0?1:3\d$/)).toBeInTheDocument();
		expect(spoken()).toContain(en.window.reloaded);
		await core.emit('caption', said(91, 'Still captioned.'));
		expect(get(transcript)[0]).toMatchObject({ text: 'Still captioned.', startMs: 91_000 });

		await fireEvent.click(button);
		await screen.findByRole('button', { name: 'Start subtitles' });
		expect(core.callsTo('stop_session')).toHaveLength(1);
		expect(core.callsTo('start_session')).toEqual([]);
		// Its History entry is as old as the run.
		await waitFor(() => expect(files.size).toBe(1));
		const [record] = [...files].map(([id, contents]) => decodeSession(contents, id));
		expect((Date.now() - Date.parse(record!.startedAt)) / 1000).toBeCloseTo(90, -1);
	} finally {
		historyEnabled.set(false);
	}
});

it('finds a session paused, and resumes it', async () => {
	onWhisper();
	core.handle('current_run', () =>
		goingOn(90, { paused: true, statuses: [{ state: 'paused', origin: 'microphone' }] })
	);
	render(Page);
	await fireEvent.click(await screen.findByRole('button', { name: en.rail.resume }));
	await waitFor(() => expect(core.callsTo('pause_session')).toEqual([{ paused: false }]));
	await fireEvent.click(screen.getByRole('button', { name: 'Stop captions' }));
	await screen.findByRole('button', { name: 'Start subtitles' });
});

it('goes on with a dictation from where the window was reloaded', async () => {
	core.handle('write_clipboard', () => null);
	onWhisper();
	core.handle('current_run', () => goingOn(5, { options: { ...get(options), dictate: true } }));
	render(Page);
	const button = await screen.findByRole('button', { name: 'Stop & copy' });
	await core.emit('caption', said(6, 'From here on.'));
	await fireEvent.click(button);
	await waitFor(() => expect(core.callsTo('write_clipboard')).toEqual([{ text: 'From here on.' }]));
	expect(logged()).toEqual([]);
});

// Its lines are timed by the file, and it goes faster than the clock.
it('goes on with a recording, its earlier lines included, to its end', async () => {
	const line = { sourceText: '', origin: 'system', played: 'recording' } as const;
	core.handle('read_recovery', () => ({
		path: 'C:\\recovery\\transcript.json',
		contents: encodeRecovery(
			[{ ...line, id: 7, text: 'Thank you for having me.', startMs: 62_000, endMs: 64_000 }],
			new Date()
		)
	}));
	core.handle('current_run', () =>
		goingOn(15, {
			options: {
				...DEFAULT_START_OPTIONS,
				provider: 'whisper',
				mode: 'transcribe',
				recording: { name: 'interview.mp3', durationMs: 2_710_000 }
			},
			statuses: [{ state: 'running', origin: 'system' }]
		})
	);
	render(Page);
	await screen.findByRole('button', { name: 'Stop transcribing' });
	const stage = within(screen.getByRole('main'));
	expect(stage.getByText('interview.mp3')).toBeInTheDocument();
	expect(spoken()).toContain(en.window.reloaded);
	await core.emit('whisper-progress', {
		origin: 'system',
		pendingMs: 28_000,
		finalizing: false,
		reachedMs: 760_000
	});
	expect(await stage.findByText(/^12:40 of 45:10/)).toBeInTheDocument();
	await core.emit('caption', { ...said(700, 'It began in 1994.'), origin: 'system' });
	expect(get(transcript)).toMatchObject([
		{ text: 'It began in 1994.', startMs: 700_000 },
		{ text: 'Thank you for having me.', startMs: 62_000 }
	]);
	expect(core.callsTo('clear_recovery')).toEqual([]);

	await core.emit('status', { state: 'idle', origin: 'system' } satisfies StatusUpdate);
	await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
	expect(await stage.findAllByText('Transcribed to the end.')).not.toHaveLength(0);
});

// Nothing would ever stop it: the page that saw its sources end is gone.
it('stops a session whose sources ended while the window was reloaded, and says why', async () => {
	onWhisper();
	core.handle('current_run', () => goingOn(90, { statuses: [micLost] }));
	render(Page);
	await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
	await screen.findByRole('region', { name: en.devices.lost });
	expect(spoken()).toContain(describeError(micLost.message, en));
	await waitFor(() =>
		expect(screen.getByRole('button', { name: 'Start subtitles' })).toBeEnabled()
	);
});

// It ended the session instead, as soon as the window was back.
it('offers offline Whisper again in a window reloaded with the offer up', async () => {
	const stoppedAt = {
		state: 'error',
		message: { id: 'error.providerStopped', detail: 'Mistral — quota' }
	} as const;
	aiConsent.set(['Mistral']);
	core.handle('has_api_key', () => true);
	// The core is still looking at the models as it says how the run stands.
	core.handle('whisper_models', async () => {
		await waitFor(() => expect(core.callsTo('read_recovery')).toHaveLength(1));
		await new Promise((resolve) => setTimeout(resolve, 20));
		return [BASE_INSTALLED];
	});
	core.handle('current_run', () =>
		goingOn(90, {
			options: { ...DEFAULT_START_OPTIONS, provider: 'mistral', source: 'both' },
			statuses: [
				{ ...stoppedAt, origin: 'system' },
				{ ...stoppedAt, origin: 'microphone' }
			]
		})
	);
	render(Page);
	const banner = await screen.findByRole('region', { name: en.fallback.region });
	expect(screen.getByText(/^0?1:3\d$/)).toBeInTheDocument();
	expect(core.callsTo('stop_session')).toEqual([]);
	await fireEvent.click(within(banner).getByRole('button', { name: en.fallback.notNow }));
	await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
});

it('puts back what the recovery copy has of the session, and asks when none goes on', async () => {
	core.handle('read_recovery', spooled);
	onWhisper();
	core.handle('current_run', () => goingOn(90));
	render(Page);
	const button = await screen.findByRole('button', { name: 'Stop captions' });
	expect(screen.queryByRole('dialog')).toBeNull();
	await core.emit('caption', said(91, 'Sentence 3.'));
	expect(logged()).toEqual(['Sentence 3.', 'Sentence 2.', 'Sentence 1.']);
	// The copy ends at 200.9 s, so there was a session before this one, which is 90 s old.
	expect(get(transcript)[0].startMs).toBe(201_900);
	await fireEvent.click(button);
	await screen.findByRole('button', { name: 'Start subtitles' });
	cleanup();
	clearTranscript();

	core.handle('current_run', () => null);
	render(Page);
	await screen.findByRole('dialog', { name: en.prompt.recovery.title });
	expect(logged()).toEqual([]);
});

// The core answers once the start in hand is through, which a large model's load draws out. The
// window looks idle until then, and invites another press.
it('takes a Dictate pressed before the core has answered for the dictation there is', async () => {
	core.handle('write_clipboard', () => null);
	onWhisper();
	let answer = (_: unknown) => {};
	core.handle('current_run', () => new Promise((resolve) => (answer = resolve)));
	render(Page);
	await pressButton('Dictate');
	await screen.findByRole('button', { name: 'Starting…' });
	await waitFor(() => expect(core.callsTo('current_run')).toHaveLength(1));
	answer(goingOn(0, { options: { ...get(options), dictate: true }, statuses: [] }));
	// Its microphone reports only once the window has taken the dictation up.
	await waitFor(() => expect(core.callsTo('read_recovery')).toHaveLength(1));
	await new Promise((resolve) => setTimeout(resolve));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	const button = await screen.findByRole('button', { name: 'Stop & copy' });
	await core.emit('caption', said(1, 'My note.'));
	await fireEvent.click(button);
	await waitFor(() => expect(core.callsTo('write_clipboard')).toEqual([{ text: 'My note.' }]));
	expect(core.callsTo('start_session')).toEqual([]);
});

it('starts a session pressed before the core has answered once there is none', async () => {
	onWhisper();
	let answer = (_: unknown) => {};
	core.handle('current_run', () => new Promise((resolve) => (answer = resolve)));
	render(Page);
	await pressButton('Start subtitles');
	await screen.findByRole('button', { name: 'Starting…' });
	await waitFor(() => expect(core.callsTo('current_run')).toHaveLength(1));
	expect(core.callsTo('start_session')).toEqual([]);
	answer(null);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await fireEvent.click(await screen.findByRole('button', { name: 'Stop captions' }));
	await screen.findByRole('button', { name: 'Start subtitles' });
});
