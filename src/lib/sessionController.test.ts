import { beforeEach, describe, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';
import { createSessionController } from './sessionController';
import {
	applyStatus,
	beginSession,
	clearTranscript,
	describeStatus,
	inThisRun,
	isRunning,
	options,
	pauseRequested,
	run,
	sessionStartedAt,
	statusMessage
} from './stores';
import { locale, t } from './i18n';
import type { StatusUpdate } from './types';

beforeEach(() => {
	applyStatus({ state: 'idle' });
	clearTranscript();
});

/** The newest run's number: they go on from one test to the next, as from one run to the next. */
let newest = 0;

/** A controller on a core that numbers its runs, and sends Idle before it answers Stop. */
function fakeCore() {
	/** A status of a run, the newest unless said otherwise, as the page hears it. */
	const hear = (status: StatusUpdate, run = newest) => inThisRun(applyStatus)({ ...status, run });
	const startSession = vi.fn(async () => ++newest);
	const stopSession = vi.fn(async (): Promise<number | null> => {
		hear({ state: 'idle' });
		return newest;
	});
	const pauseSession = vi.fn(async () => {});
	const controller = createSessionController({ startSession, stopSession, pauseSession });
	return { controller, startSession, stopSession, pauseSession, hear };
}

/** The status line as the operator would read it now. */
function statusLine(): string {
	return describeStatus(get(statusMessage), get(t), get(locale));
}

describe('session coordination', () => {
	it('blocks unsupported targets before IPC or starting a transcript, in every interface locale', async () => {
		const startSession = vi.fn();
		const controller = createSessionController({
			startSession,
			stopSession: vi.fn(),
			pauseSession: vi.fn()
		});
		for (const language of ['en', 'fr', 'de'] as const) {
			locale.set(language);
			expect(
				await controller.start({
					...get(options),
					mode: 'translate',
					provider: 'openai',
					targetLanguage: 'sw'
				})
			).toBe(false);
			expect(statusLine()).toMatch(/OpenAI/);
			expect(statusLine()).toMatch(/swahili|Swahili|Suaheli/);
		}
		locale.set('en');
		expect(startSession).not.toHaveBeenCalled();
		expect(get(sessionStartedAt)).toBeNull();
	});

	// Issue #249: one spoken-language choice serves Whisper and Gemini Transcribe. Each run
	// sends it only where its picker shows it, so Gemini never gets a language it cannot name.
	it('sends the spoken language only with the engines that show the choice', async () => {
		const startSession = vi.fn().mockResolvedValue(undefined);
		const controller = createSessionController({
			startSession,
			stopSession: vi.fn(),
			pauseSession: vi.fn()
		});
		for (const [provider, spokenLanguage, sent] of [
			['whisper', 'fr', 'fr'],
			['gemini-transcribe', 'fr', 'fr'],
			// Whisper hears Yoruba; Google's table has no row for it.
			['whisper', 'yo', 'yo'],
			['gemini-transcribe', 'yo', null],
			['mistral', 'fr', 'fr'],
			['mistral', 'haw', null]
		] as const) {
			expect(
				await controller.start({
					...get(options),
					mode: 'transcribe',
					provider,
					spokenLanguage
				})
			).toBe(true);
			expect(startSession).toHaveBeenLastCalledWith(
				expect.objectContaining({ provider, spokenLanguage: sent })
			);
			applyStatus({ state: 'idle' });
		}
	});

	// Review U11: worded where it is shown, so it follows a change of interface language rather
	// than staying in the one that was active when Start was refused.
	it('re-words a refused start when the interface language changes', async () => {
		const controller = createSessionController({
			startSession: vi.fn(),
			stopSession: vi.fn(),
			pauseSession: vi.fn()
		});
		locale.set('en');
		await controller.start({
			...get(options),
			mode: 'translate',
			provider: 'openai',
			targetLanguage: 'sw'
		});
		expect(statusLine()).toBe('OpenAI does not support Swahili — choose another language.');
		locale.set('de');
		expect(statusLine()).toMatch(/^OpenAI unterstützt .*Suaheli/);
		locale.set('en');
	});

	// Review U1 and B4: every source of a run failed, so the core still holds that session, and
	// the next start stops it first. Its whole-session Idle, carrying the old failure, is sent
	// before anything of the new run, but events and command answers travel separately: it can
	// land while the start is in flight or after the start call has answered.
	describe('the Idle of the session a start replaced', () => {
		const failure = { id: 'error.whisperSession', detail: 'decoder stalled' };

		/** A run that started and then ended by itself: the core still holds it. */
		async function endedByItself() {
			const core = fakeCore();
			const { controller, hear } = core;
			expect(await controller.start(get(options))).toBe(true);
			hear({ state: 'running', origin: 'microphone' });
			hear({ state: 'error', origin: 'microphone', message: failure });
			expect(get(isRunning)).toBe(false);
			statusMessage.set('');
			return { ...core, old: newest };
		}

		it('is not taken for the new run ending when it arrives during the start', async () => {
			const { controller, startSession, hear, old } = await endedByItself();
			startSession.mockImplementationOnce(async () => {
				hear({ state: 'idle', message: failure }, old);
				return ++newest;
			});
			expect(await controller.start(get(options))).toBe(true);
			expect(get(run).phase).toBe('starting');
			expect(get(statusMessage)).toBe('');
			hear({ state: 'running', origin: 'microphone' });
			expect(get(isRunning)).toBe(true);
			await controller.stop();
			expect(get(isRunning)).toBe(false);
			expect(get(sessionStartedAt)).toBeNull();
		});

		it('is not taken for the new run ending when it arrives after the start call answered', async () => {
			const { controller, hear, old } = await endedByItself();
			expect(await controller.start(get(options))).toBe(true);
			hear({ state: 'idle', message: failure }, old);
			expect(get(run).phase).toBe('starting');
			expect(get(statusMessage)).toBe('');
			hear({ state: 'connecting', origin: 'microphone' });
			const startedAt = get(sessionStartedAt);
			hear({ state: 'idle', message: failure }, old);
			hear({ state: 'running', origin: 'microphone' });
			expect(get(isRunning)).toBe(true);
			expect(get(sessionStartedAt)).toBe(startedAt);

			hear({ state: 'idle' });
			expect(get(isRunning)).toBe(false);
			expect(get(sessionStartedAt)).toBeNull();
		});

		it('still lets Stop end a run pressed straight after its Start', async () => {
			const { controller, hear, old } = await endedByItself();
			expect(await controller.start(get(options))).toBe(true);
			// The old run's Idle, then Stop's own, before any source of the new run reported.
			hear({ state: 'idle', message: failure }, old);
			await controller.stop();
			expect(get(sessionStartedAt)).toBeNull();
			expect(get(statusMessage)).toBe('');
		});

		it('keeps a failed start’s reason when the old run’s Idle lands after it', async () => {
			const { controller, startSession, hear, old } = await endedByItself();
			startSession.mockRejectedValueOnce(new Error('missing credential'));
			expect(await controller.start(get(options))).toBe(false);
			expect(get(sessionStartedAt)).toBeNull();
			hear({ state: 'idle' }, old);
			expect(statusLine()).toContain('missing credential');
		});
	});

	it('resets the clock when startup fails', async () => {
		const controller = createSessionController({
			startSession: vi.fn().mockRejectedValue(new Error('missing credential')),
			stopSession: vi.fn(),
			pauseSession: vi.fn()
		});
		expect(await controller.start(get(options))).toBe(false);
		expect(get(run)).toMatchObject({ phase: 'over', failed: true });
		expect(get(sessionStartedAt)).toBeNull();
		expect(get(statusMessage)).toContain('missing credential');
		expect(get(controller.busy)).toBe(false);
	});

	it('serializes Stop behind startup and coalesces repeated stops', async () => {
		let finish!: () => void;
		const { controller, startSession, stopSession } = fakeCore();
		startSession.mockReturnValueOnce(
			new Promise((resolve) => {
				finish = () => resolve(++newest);
			})
		);
		const starting = controller.start(get(options));
		expect(await controller.start(get(options))).toBe(false);
		const stopping = controller.stop();
		expect(controller.stop()).toBe(stopping);
		expect(stopSession).not.toHaveBeenCalled();
		expect(get(controller.busy)).toBe(true);
		finish();
		await Promise.all([starting, stopping]);
		expect(startSession).toHaveBeenCalledTimes(1);
		expect(stopSession).toHaveBeenCalledTimes(1);
		expect(get(controller.busy)).toBe(false);
	});

	// The core sends the last captions and the Idle before it answers Stop, but the window can
	// receive the answer first.
	it('stays busy until the run’s end reaches the window', async () => {
		const { controller, stopSession, hear } = fakeCore();
		await controller.start(get(options));
		hear({ state: 'running', origin: 'microphone' });
		stopSession.mockImplementationOnce(async () => newest);
		const stopping = controller.stop();
		await new Promise((resolve) => setTimeout(resolve));
		expect(get(controller.busy)).toBe(true);
		expect(get(isRunning)).toBe(true);
		hear({ state: 'idle' });
		await stopping;
		expect(get(controller.busy)).toBe(false);
	});

	it('settles a run that ended by itself with one quiet stop, which Stop joins', async () => {
		const { controller, stopSession, hear } = fakeCore();
		await controller.start(get(options));
		hear({ state: 'running', origin: 'microphone' });
		// Nothing has ended yet.
		await controller.settle();
		expect(stopSession).not.toHaveBeenCalled();

		hear({ state: 'error', origin: 'microphone', message: { id: 'error.micStream' } });
		stopSession.mockImplementationOnce(async () => newest);
		const settling = controller.settle();
		await new Promise((resolve) => setTimeout(resolve));
		expect(get(controller.busy)).toBe(false);
		const stopping = controller.stop();
		expect(get(controller.busy)).toBe(true);
		hear({ state: 'idle' });
		await Promise.all([settling, stopping]);
		expect(stopSession).toHaveBeenCalledOnce();
		expect(get(controller.busy)).toBe(false);
	});

	// The device banner's Retry stops first, and a quit does; the run had ended before either.
	it('keeps the reason a run ended by itself through a later Stop', async () => {
		const { controller, hear } = fakeCore();
		await controller.start(get(options));
		hear({ state: 'running', origin: 'microphone' });
		hear({ state: 'error', origin: 'microphone', message: { id: 'error.micStream' } });
		await controller.stop();
		expect(get(statusMessage)).toEqual({ id: 'error.micStream' });
	});

	// Whisper transcribes what is left before its source ends.
	it('drops what a run said while it went on once it is stopped', async () => {
		const { controller, stopSession, hear } = fakeCore();
		await controller.start(get(options));
		hear({ state: 'running', origin: 'microphone' });
		statusMessage.set('The overlay is hidden.');
		stopSession.mockImplementationOnce(async () => {
			hear({ state: 'idle', origin: 'microphone' });
			hear({ state: 'idle' });
			return newest;
		});
		await controller.stop();
		expect(get(statusMessage)).toBe('');

		// The core says again that one of its sources had failed on the way.
		await controller.start(get(options));
		hear({ state: 'running', origin: 'microphone' });
		const failure = { id: 'error.whisperSession' };
		stopSession.mockImplementationOnce(async () => {
			hear({ state: 'idle', origin: 'microphone' });
			hear({ state: 'idle', message: failure });
			return newest;
		});
		await controller.stop();
		expect(get(statusMessage)).toBe(failure);
	});

	// The core sends the Idle before it answers, and the history is written after that.
	it('has a start wait for all of the ending, not for the Idle alone', async () => {
		const { controller, stopSession, hear } = fakeCore();
		await controller.start(get(options));
		hear({ state: 'running', origin: 'microphone' });
		hear({ state: 'error', origin: 'microphone', message: { id: 'error.micStream' } });
		let answer!: (ended: number) => void;
		stopSession.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)));
		void controller.settle();
		await new Promise((resolve) => setTimeout(resolve));
		hear({ state: 'idle' });
		const started = controller.settle().then(() => controller.start(get(options)));
		await new Promise((resolve) => setTimeout(resolve));
		answer(newest);
		expect(await started).toBe(true);
		await controller.stop();
	});

	it('ends the run itself when the core has none to stop', async () => {
		const { controller, stopSession, hear } = fakeCore();
		await controller.start(get(options));
		hear({ state: 'running', origin: 'microphone' });
		stopSession.mockResolvedValueOnce(null);
		await controller.stop();
		expect(get(isRunning)).toBe(false);
	});

	it('pauses and resumes a running session, and ignores a pause with none running', async () => {
		const pauseSession = vi.fn().mockResolvedValue(undefined);
		const controller = createSessionController({
			startSession: vi.fn(),
			stopSession: vi.fn(),
			pauseSession
		});
		await controller.pause(true);
		expect(pauseSession).not.toHaveBeenCalled();

		applyStatus({ state: 'running', origin: 'microphone' });
		await controller.pause(true);
		expect(pauseSession).toHaveBeenLastCalledWith(true);
		expect(get(pauseRequested)).toBe(true);
		await controller.pause(false);
		expect(get(pauseRequested)).toBe(false);

		pauseSession.mockRejectedValueOnce(new Error('gone'));
		await controller.pause(true);
		expect(get(pauseRequested)).toBe(false);
		expect(get(statusMessage)).toBeTruthy();
	});
});

// #248: the fallback banner asks the core through the same queue as Start and Stop, so a switch
// never runs alongside either, and a held run has nothing left to pause.
describe('continuing a source with another engine', () => {
	const request = { origin: 'system', from: 'gemini', to: 'whisper' } as const;

	it('is refused while a start is under way, then runs alone in the queue', async () => {
		let finishStart = () => {};
		const startSession = vi.fn(
			() => new Promise<number>((resolve) => (finishStart = () => resolve(1)))
		);
		const switchSourceEngine = vi.fn(async () => {});
		const controller = createSessionController({
			startSession,
			stopSession: vi.fn(),
			pauseSession: vi.fn(),
			switchSourceEngine
		});
		const starting = controller.start({ ...get(options), provider: 'gemini' });
		expect(await controller.switchSource(request)).toBe(false);
		finishStart();
		await starting;
		expect(await controller.switchSource(request)).toBe(true);
		expect(switchSourceEngine).toHaveBeenCalledExactlyOnceWith(request);
		applyStatus({ state: 'idle' });
	});

	it('sends Stop while Whisper is loading and keeps Start locked until both settle', async () => {
		let refuse!: (error: Error) => void;
		const stopSession = vi.fn(async () => null);
		const controller = createSessionController({
			startSession: vi.fn(),
			pauseSession: vi.fn(),
			switchSourceEngine: () =>
				new Promise<void>((_, reject) => {
					refuse = reject;
				}),
			stopSession
		});
		const switching = controller.switchSource(request);
		await Promise.resolve();
		const stopping = controller.stop();
		await Promise.resolve();
		expect(stopSession).toHaveBeenCalledOnce();
		expect(await controller.start(get(options))).toBe(false);
		expect(get(controller.busy)).toBe(true);
		refuse(new Error('cancelled'));
		expect(await switching).toBe(false);
		await stopping;
		expect(get(controller.busy)).toBe(false);
	});

	it('passes a refusal on to the banner', async () => {
		const refusal = { id: 'error.sessionFallback', detail: 'the source is still running' };
		const controller = createSessionController({
			startSession: vi.fn(),
			stopSession: vi.fn(),
			pauseSession: vi.fn(),
			switchSourceEngine: vi.fn(async () => {
				throw refusal;
			})
		});
		await expect(controller.switchSource(request)).rejects.toBe(refusal);
		// The queue is free again.
		await expect(controller.switchSource(request)).rejects.toBe(refusal);
	});

	it('does not pause a held run, which has no source left to pause', async () => {
		beginSession({ ...get(options), source: 'system' });
		const pauseSession = vi.fn();
		const controller = createSessionController({
			startSession: vi.fn(),
			stopSession: vi.fn(),
			pauseSession
		});
		applyStatus({ state: 'running', origin: 'system' });
		applyStatus({ state: 'error', origin: 'system', message: { id: 'error.providerStopped' } });
		expect(get(isRunning)).toBe(true);
		await controller.pause(true);
		expect(pauseSession).not.toHaveBeenCalled();
		applyStatus({ state: 'idle' });
	});
});
