import { beforeEach, describe, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';
import { createLaunchController, type LaunchPort } from './launchController.svelte';
import { createSessionController } from './sessionController';
import { applyStatus, describeStatus, inThisRun, options, run, statusMessage } from './stores';
import { aiConsent } from './aiConsent';
import { buildRecordingOptions } from './recording';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { en } from './i18n/en';
import { locale } from './i18n';
import type { AppError } from './errors';
import type { StartOptions, StatusUpdate } from './types';

// Start, Rehearse and the start shortcut, against the real session controller and stores with
// the core's start command scripted, as the page wires them.

const translation: StartOptions = {
	...DEFAULT_START_OPTIONS,
	mode: 'translate',
	provider: 'gemini',
	targetLanguage: 'en',
	source: 'system'
};

const recordingOptions = buildRecordingOptions(
	translation,
	{ name: 'interview.mp3', durationMs: 60_000 },
	{ model: 'base', spokenLanguage: null, translate: false }
);

let ready: { engine: boolean; application: boolean; profileBusy: boolean };

function setup(
	port: Partial<LaunchPort> = {},
	startSession = vi.fn().mockResolvedValue(undefined)
) {
	const session = createSessionController({
		startSession,
		stopSession: vi.fn().mockResolvedValue(undefined),
		pauseSession: vi.fn().mockResolvedValue(undefined)
	});
	const launching = vi.fn();
	const launch = createLaunchController({
		browserMode: false,
		start: (selected) => session.start(selected),
		sessionBusy: session.busy,
		profileBusy: () => ready.profileBusy,
		engineBlocker: () => (ready.engine ? null : 'model'),
		applicationReady: () => ready.application,
		settle: session.settle,
		launching,
		...port
	});
	/** A status from the core, as the page's listener hands it on. */
	const status = (update: StatusUpdate) => applyStatus(update);
	return { session, launch, launching, startSession, status };
}

beforeEach(() => {
	locale.set('en');
	applyStatus({ state: 'idle' });
	options.set(translation);
	statusMessage.set('');
	ready = { engine: true, application: true, profileBusy: false };
	// Agreed already, so a launch does not stop at the question; asked below.
	aiConsent.set(['Gemini', 'OpenAI', 'Mistral']);
});

describe('what blocks a start', () => {
	it('is nothing on a ready setup, and each blocker on its own', () => {
		const { launch } = setup();
		expect(launch.canStart).toBe(true);
		expect(launch.canRehearse).toBe(true);

		ready.profileBusy = true;
		expect(launch.blockers.busy).toBe(true);
		expect([launch.canStart, launch.canRehearse]).toEqual([false, false]);
		ready.profileBusy = false;

		ready.engine = false;
		expect([launch.canStart, launch.canRehearse]).toEqual([false, false]);
		ready.engine = true;

		// A rehearsal plays the bundled sample, so a missing application holds Start alone.
		ready.application = false;
		expect([launch.canStart, launch.canRehearse]).toEqual([false, true]);
		ready.application = true;

		options.set({ ...translation, provider: 'openai', targetLanguage: 'sw' });
		expect(launch.languageError).toBe('OpenAI does not support Swahili — choose another language.');
		expect([launch.canStart, launch.canRehearse]).toEqual([false, false]);
	});

	// A disabled button cannot say why, and the row that does can be scrolled out of view.
	it('is said beside Start, one thing at a time, and only when the operator can act on it', () => {
		const { launch } = setup();
		expect(launch.startReason).toBe('');
		ready.application = false;
		expect(launch.startReason).toBe('Choose an application to start');
		options.set({ ...translation, provider: 'openai', targetLanguage: 'sw' });
		expect(launch.startReason).toBe('Choose another caption language');
		ready.engine = false;
		expect(launch.startReason).toBe('Download a model to start');
		locale.set('fr');
		expect(launch.startReason).toBe('Téléchargez un modèle pour démarrer');
		// Busy, or an answer still on its way: nothing to do but wait.
		ready.profileBusy = true;
		expect(launch.startReason).toBe('');
		expect(setup({ engineBlocker: () => 'checking' }).launch.startReason).toBe('');
	});

	it('is a browser preview, which has no core to start', () => {
		const { launch } = setup({ browserMode: true });
		expect(launch.blockers.busy).toBe(true);
		expect(launch.canStart).toBe(false);
	});

	it('offers no rehearsal for the built-in demonstration, which plays its own timeline', () => {
		options.set({ ...DEFAULT_START_OPTIONS, provider: 'ondevice' });
		const { launch } = setup();
		expect([launch.canStart, launch.canRehearse]).toEqual([true, false]);
	});
});

// Review U7: `start_session` answers before any source has reported. In between, the run is
// open but not yet running, and Start used to be enabled again for that moment.
it('keeps Start held from the start until the run’s first status, and frees it at the end', async () => {
	const { launch, startSession, status } = setup();
	await launch.start();
	expect(startSession).toHaveBeenCalledOnce();
	expect(launch.opening).toBe(true);
	expect(launch.blockers.busy).toBe(true);
	expect(launch.canStart).toBe(false);
	// A second press, or the shortcut, lands in that window and is refused.
	await launch.start();
	expect(startSession).toHaveBeenCalledOnce();

	status({ state: 'connecting', origin: 'system' });
	status({ state: 'running', origin: 'system' });
	expect(launch.opening).toBe(false);
	expect(launch.canStart).toBe(false);
	status({ state: 'idle' });
	expect(launch.canStart).toBe(true);
});

it('frees Start again when the start itself fails', async () => {
	const failure: AppError = { id: 'error.providerRejected', detail: '401' };
	const { launch } = setup({}, vi.fn().mockRejectedValue(failure));
	await launch.start();
	expect(get(statusMessage)).toEqual(failure);
	expect(launch.canStart).toBe(true);
});

// Review U1: every source of a run fails, and the core keeps what is left of that session
// until the next start stops it — so that stop's whole-session Idle, carrying the old failure,
// arrives while the rehearsal is starting.
it('keeps the rehearsal’s rail after a run that ended by itself, without the old failure', async () => {
	const failure: AppError = { id: 'error.whisperSession', detail: 'decoder stalled' };
	const { launch, status, startSession } = setup();
	startSession.mockResolvedValueOnce(1);
	await launch.start();
	status({ state: 'running', origin: 'system' });
	status({ state: 'error', origin: 'system', message: failure });
	expect(launch.canRehearse).toBe(true);
	expect(get(run).kind).toBe('live');

	startSession.mockImplementationOnce(async () => {
		inThisRun(applyStatus)({ state: 'idle', message: failure, run: 1 });
		return 2;
	});
	await launch.rehearse();
	expect(startSession).toHaveBeenLastCalledWith(expect.objectContaining({ rehearsal: 'fr' }));
	status({ state: 'connecting', origin: 'system' });
	status({ state: 'running', origin: 'system' });
	expect(launch.rehearsalRunning).toBe(true);
	expect(get(statusMessage)).toBe('');

	// The next live start is not a rehearsal, and none is shown once the run is over.
	status({ state: 'idle' });
	expect(launch.rehearsalRunning).toBe(false);
	await launch.start();
	expect(startSession).toHaveBeenLastCalledWith(
		expect.not.objectContaining({ rehearsal: expect.anything() })
	);
	status({ state: 'running', origin: 'system' });
	expect(launch.rehearsalRunning).toBe(false);
});

describe('a refused launch', () => {
	it('says why on the status line when the operator can act on it, worded where it is read', async () => {
		const { launch, launching, startSession } = setup();
		ready.application = false;
		await launch.start();
		expect(describeStatus(get(statusMessage), en, 'en')).toBe(en.applications.missing);

		options.set({ ...translation, provider: 'openai', targetLanguage: 'sw' });
		await launch.rehearse();
		expect(describeStatus(get(statusMessage), en, 'en')).toBe(
			'OpenAI does not support Swahili — choose another language.'
		);
		expect(startSession).not.toHaveBeenCalled();
		expect(launching).not.toHaveBeenCalled();
	});

	it('stays quiet when the button says it already, or a start is under way', async () => {
		const { launch } = setup();
		ready.engine = false;
		await launch.start();
		ready.engine = true;
		ready.profileBusy = true;
		await launch.start();
		expect(get(statusMessage)).toBe('');
	});

	it('clears the last capture failure only for a launch that goes ahead', async () => {
		const { launch, launching } = setup();
		await launch.start();
		expect(launching).toHaveBeenCalledOnce();
	});
});

it('rehearses on the language the room is not reading, and subtitles in the spoken language', () => {
	const { launch } = setup();
	expect(launch.fixtureLanguage).toBe('fr');
	options.set({ ...translation, targetLanguage: 'fr' });
	expect(launch.fixtureLanguage).toBe('en');
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'mistral', targetLanguage: 'fr' });
	expect(launch.fixtureLanguage).toBe('en');
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'ondevice', targetLanguage: 'fr' });
	expect(launch.fixtureLanguage).toBe('fr');

	// The local engine follows the spoken language, whatever the hidden translation target.
	const local = { ...DEFAULT_START_OPTIONS, provider: 'whisper', targetLanguage: 'en' } as const;
	options.set({ ...local, whisperModel: 'cohere-nano', spokenLanguage: 'fr' });
	expect(launch.fixtureLanguage).toBe('fr');
	options.set({ ...local, whisperModel: 'base', spokenLanguage: 'fr' });
	expect(launch.fixtureLanguage).toBe('fr');
	options.set({ ...local, spokenLanguage: 'fr', targetLanguage: 'fr', mode: 'transcribe' });
	expect(launch.fixtureLanguage).toBe('fr');
	options.set({ ...local, spokenLanguage: null, targetLanguage: 'fr' });
	expect(launch.fixtureLanguage).toBe('en');
	options.set({ ...local, spokenLanguage: 'de' });
	expect(launch.fixtureLanguage).toBe('en');
	// A language the model does not know reads as automatic detection, as the run sends it.
	options.set({ ...local, whisperModel: 'cohere-nano', spokenLanguage: 'ru' });
	expect(launch.fixtureLanguage).toBe('en');
	// A cloud engine with a French hint hears French.
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'gemini-transcribe', spokenLanguage: 'fr' });
	expect(launch.fixtureLanguage).toBe('fr');
});

// App Review Guideline 5.1.2(i): audio reaches a cloud provider only after the operator agreed.
describe('the provider question', () => {
	beforeEach(() => aiConsent.set([]));

	it('asks about the engine’s provider before a start or a rehearsal, and remembers yes', async () => {
		const { launch, startSession } = setup();
		const rehearsing = launch.rehearse();
		await Promise.resolve();
		expect(launch.consentAsk).toBe('gemini');
		expect(startSession).not.toHaveBeenCalled();
		launch.answerConsent(true);
		await rehearsing;
		expect(launch.consentAsk).toBeNull();
		expect(startSession).toHaveBeenCalledOnce();
		expect(get(aiConsent)).toEqual(['Gemini']);

		// Agreed once for the company: its subtitle engine is not asked about again.
		applyStatus({ state: 'running', origin: 'system' });
		applyStatus({ state: 'idle' });
		options.set({ ...DEFAULT_START_OPTIONS, provider: 'gemini-transcribe', source: 'system' });
		await launch.start();
		expect(launch.consentAsk).toBeNull();
		expect(startSession).toHaveBeenCalledTimes(2);
	});

	it('starts nothing, records nothing and keeps the capture-failure banner on no', async () => {
		const { launch, launching, startSession } = setup();
		const starting = launch.start();
		await Promise.resolve();
		expect(launch.consentAsk).toBe('gemini');
		launch.answerConsent(false);
		await starting;
		expect(launch.consentAsk).toBeNull();
		expect(startSession).not.toHaveBeenCalled();
		expect(launching).not.toHaveBeenCalled();
		expect(get(aiConsent)).toEqual([]);
		expect(launch.canStart).toBe(true);
	});

	it('never asks about an engine that sends nothing', async () => {
		options.set({ ...DEFAULT_START_OPTIONS, provider: 'ondevice' });
		const { launch, startSession } = setup();
		await launch.start();
		expect(launch.consentAsk).toBeNull();
		expect(startSession).toHaveBeenCalledOnce();
	});

	it('asks nothing for a recording, whichever provider the setup is on', async () => {
		const { launch, startSession } = setup();
		await launch.transcribe(recordingOptions);
		expect(launch.consentAsk).toBeNull();
		expect(startSession).toHaveBeenCalledOnce();
	});
});

describe('the kind of a run', () => {
	it('is a recording, whatever the setup still needs for a session', async () => {
		ready = { engine: false, application: false, profileBusy: false };
		const { launch, startSession, status } = setup();
		expect(launch.canStart).toBe(false);
		await launch.transcribe(recordingOptions);
		expect(startSession.mock.lastCall?.[0]).toMatchObject({
			provider: 'whisper',
			recording: { name: 'interview.mp3' }
		});
		status({ state: 'running', origin: 'system' });
		expect(launch.recordingRunning).toBe(true);
		// Not two at once.
		await launch.transcribe(recordingOptions);
		expect(startSession).toHaveBeenCalledOnce();
	});

	it('is a dictation again when its microphone is retried, with the text so far', async () => {
		const onDictateBegin = vi.fn();
		const { launch, startSession, status } = setup({ onDictateBegin });
		await launch.dictate();
		expect(onDictateBegin).toHaveBeenLastCalledWith(false);
		status({ state: 'error', origin: 'microphone', message: { id: 'error.micStream' } });
		status({ state: 'idle' });

		await launch.relaunch({ ...translation, micDeviceId: null });
		expect(get(run).kind).toBe('dictation');
		expect(onDictateBegin).toHaveBeenLastCalledWith(true);
		// The setup captures system audio; the dictation it was still does not.
		expect(startSession.mock.lastCall?.[0]).toMatchObject({ source: 'microphone', dictate: true });
	});

	it('is a meeting again after a dictation, for a retry too', async () => {
		const { launch, startSession, status } = setup();
		await launch.dictate();
		status({ state: 'idle' });
		await launch.start();
		status({ state: 'idle' });
		await launch.relaunch(translation);
		expect(get(run).kind).toBe('live');
		expect(startSession.mock.lastCall?.[0].dictate).toBeUndefined();
	});

	it('stays opening until a failed dictation has been dropped', async () => {
		const seen: boolean[] = [];
		const { launch } = setup(
			{ onDictateAbort: () => seen.push(launch.opening) },
			vi.fn().mockRejectedValue(new Error('no microphone'))
		);
		await launch.dictate();
		// Taken for a run that ended by itself, it would be copied: "nothing heard".
		expect(seen).toEqual([true]);
		expect(launch.opening).toBe(false);
	});
});
