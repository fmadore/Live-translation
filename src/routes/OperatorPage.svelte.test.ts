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
import type { AppError } from '#lib/errors.js';
import type { Caption, StatusUpdate, WhisperModelInfo } from '#lib/types.js';

// The stores read their preferences as they load, and in this pool storage outlives a test
// file, so the page is imported only once nothing is stored.
localStorage.clear();
const { default: Page } = await import('./+page.svelte');
const { applyStatus, clearTranscript, options, stageView, whisperModels } =
	await import('#lib/stores.js');
const { aiConsent } = await import('#lib/aiConsent.js');
const { DEFAULT_START_OPTIONS } = await import('#lib/startOptions.js');
const { exportFormat } = await import('#lib/exportFormat.js');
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

// U1: every source of a run fails, and the core keeps what is left of that session until the
// next start stops it — so the stop's whole-session Idle, carrying the old failure, reaches the
// window while the rehearsal is starting. It used to take the rehearsal's rail with it (the
// saved source, its meter and its cost) and put the old failure back on the status line.
it('rehearses on the sample after a run that ended by itself, without its old failure', async () => {
	core.handle('whisper_models', () => [BASE_INSTALLED]);
	render(Page);
	const start = await screen.findByRole('button', { name: 'Start subtitles' });
	await waitFor(() => expect(start).toBeEnabled());
	await fireEvent.click(start);
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(1));
	await core.emit('status', { state: 'running', origin: 'microphone' } satisfies StatusUpdate);
	await screen.findByRole('button', { name: 'Stop captions' });
	const failure: AppError = { id: 'error.whisperSession', detail: 'decoder stalled' };
	await core.emit('status', {
		state: 'error',
		origin: 'microphone',
		message: failure
	} satisfies StatusUpdate);
	const rehearse = await screen.findByRole('button', { name: 'Rehearse' });
	expect(screen.getAllByText(/decoder stalled/).length).toBeGreaterThan(0);

	// As `SessionManager::start` does with a session nobody stopped: `stop_active` first.
	core.handle('start_session', async () => {
		await core.emit('status', { state: 'idle', message: failure } satisfies StatusUpdate);
	});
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

it('copies the last words of a dictation when they arrive after the core answered Stop', async () => {
	core.handle('write_clipboard', () => null);
	core.handle('stop_session', () => null);
	await dictate();
	await core.emit('caption', said(1, 'First.'));
	await fireEvent.click(screen.getByRole('button', { name: 'Stop & copy' }));
	await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
	await core.emit('caption', said(2, 'And last.'));
	await core.emit('status', { state: 'idle' } satisfies StatusUpdate);
	await waitFor(() => expect(core.callsTo('write_clipboard')).toHaveLength(1));
	expect(core.callsTo('write_clipboard')[0]).toEqual({ text: 'First. And last.' });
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

it('drops Whisper’s backlog when a dictation is cancelled, without reporting it as a failure', async () => {
	await dictate();
	await core.emit('whisper-progress', {
		origin: 'microphone',
		pendingMs: 60_000,
		finalizing: false
	});
	core.handle('stop_session', async () => {
		await core.emit('status', {
			state: 'idle',
			message: { id: 'error.whisperSession', detail: 'Remaining audio was discarded' }
		} satisfies StatusUpdate);
	});
	await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
	await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
	expect(core.callsTo('discard_whisper_pending')).toHaveLength(1);
	await waitFor(() => expect(screen.queryByText(/Remaining audio was discarded/)).toBeNull());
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

const micLost = {
	state: 'error',
	origin: 'microphone',
	message: { id: 'error.micStream' }
} satisfies StatusUpdate;

it('copies the words still on their way when the microphone of a dictation fails', async () => {
	core.handle('write_clipboard', () => null);
	core.handle('stop_session', async () => {
		await core.emit('caption', said(2, 'And last.'));
		await core.emit('status', { state: 'idle' } satisfies StatusUpdate);
	});
	await dictate();
	await core.emit('caption', said(1, 'First.'));
	await core.emit('status', micLost);
	await waitFor(() => expect(core.callsTo('write_clipboard')).toHaveLength(1));
	expect(core.callsTo('write_clipboard')[0]).toEqual({ text: 'First. And last.' });
	expect(screen.getAllByText(en.error.micStream, { exact: false })).not.toHaveLength(0);
});

it('does not say that nothing was heard when the microphone never opened', async () => {
	await dictate();
	await core.emit('status', { ...micLost, message: { id: 'error.micCapture' } });
	await waitFor(() => expect(core.callsTo('stop_session')).toHaveLength(1));
	await waitFor(() => expect(screen.queryByRole('region', { name: 'Dictation' })).toBeNull());
	expect(screen.queryByText(en.dictation.nothingHeard)).toBeNull();
	expect(core.callsTo('write_clipboard')).toHaveLength(0);
});

it('keeps the dictated text when a retry does not start', async () => {
	core.handle('write_clipboard', () => Promise.reject({ id: 'error.clipboardWrite' }));
	await dictate();
	await core.emit('caption', said(1, 'Before.'));
	await core.emit('status', micLost);
	await waitFor(() => expect(core.callsTo('write_clipboard')).toHaveLength(1));
	core.handle('start_session', () => Promise.reject({ id: 'error.whisperSession' }));
	await fireEvent.click(await screen.findByRole('button', { name: en.devices.alone.retry }));
	await waitFor(() => expect(core.callsTo('start_session')).toHaveLength(2));
	const panel = await screen.findByRole('region', { name: 'Dictation' });
	await waitFor(() => expect(panel).toHaveTextContent('Before.'));
});

it('does not report a cancelled backlog that the core reports after its answer', async () => {
	await dictate();
	await core.emit('whisper-progress', {
		origin: 'microphone',
		pendingMs: 60_000,
		finalizing: false
	});
	const message = { id: 'error.whisperSession', detail: 'Remaining audio was discarded' } as const;
	core.handle('stop_session', async () => {
		await core.emit('status', { state: 'error', origin: 'microphone', message });
		setTimeout(() => void core.emit('status', { state: 'idle', message }), 30);
	});
	await fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
	const again = await screen.findByRole('button', { name: 'Dictate' });
	await waitFor(() => expect(again).not.toHaveAttribute('aria-disabled', 'true'));
	expect(screen.queryByText(/Remaining audio was discarded/)).toBeNull();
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
