import { beforeEach, describe, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';

const mocks = vi.hoisted(() => ({ test: vi.fn(), models: vi.fn(), stop: vi.fn() }));
vi.mock('./tauri', () => ({
	api: {
		testWhisperModel: mocks.test,
		whisperModels: mocks.models,
		stopWhisperTest: mocks.stop
	}
}));
const {
	advise,
	graphicsVerdict,
	modelSpeeds,
	modelTest,
	paceOf,
	sourcesFollowed,
	stopComputerTest,
	testComputer,
	whisperThreads
} = await import('./computerTest');
const { options, statusMessage, whisperModels } = await import('./stores');
const { DEFAULT_START_OPTIONS } = await import('./startOptions');
const { WHISPER_MODELS } = await import('./types');
import type { ModelSpeed, WhisperModelId, WhisperModelInfo } from './types';

/** A model that needs `seconds` for each second of audio on the processor, and `onGraphics` on the
 *  graphics processor, where it wrote what was said unless `outcome` says otherwise. */
const speed = (
	seconds: number,
	onGraphics?: number,
	outcome: NonNullable<ModelSpeed['graphics']>['outcome'] = 'right'
): ModelSpeed => ({
	processor: { audioMs: 20_000, tookMs: 20_000 * seconds },
	graphics:
		onGraphics === undefined
			? null
			: {
					timed: { audioMs: 20_000, tookMs: 20_000 * onGraphics },
					device: 'GPU',
					outcome
				},
	threads: null,
	busy: false
});
/** Not even done with the first window in time. */
const nothing = { audioMs: 0, tookMs: 0 };
const tooSlow: ModelSpeed = { ...speed(1), processor: nothing };

const models = (...installed: WhisperModelId[]): WhisperModelInfo[] =>
	WHISPER_MODELS.map((id) => ({
		id,
		bytes: 1_048_576,
		installed: installed.includes(id),
		downloading: false,
		downloadedBytes: 0,
		inUse: false
	}));

const stored = new Map<string, string>();
vi.stubGlobal('localStorage', {
	getItem: (key: string) => stored.get(key) ?? null,
	setItem: (key: string, value: string) => void stored.set(key, value),
	removeItem: (key: string) => void stored.delete(key)
});

beforeEach(() => {
	vi.resetAllMocks();
	options.set({ ...DEFAULT_START_OPTIONS });
	whisperModels.set(models('tiny', 'base'));
	mocks.models.mockResolvedValue(models('tiny', 'base'));
	modelSpeeds.set({});
	whisperThreads.set(null);
	statusMessage.set('');
});

describe('testing the computer', () => {
	it('tries each downloaded model, and keeps the threads found with the first that tells', async () => {
		options.set({ ...DEFAULT_START_OPTIONS, spokenLanguage: 'fr', whisperGpu: false });
		whisperModels.set(models('small', 'tiny', 'base'));
		mocks.test
			.mockResolvedValueOnce(speed(0.1))
			.mockResolvedValueOnce({ ...speed(0.2), threads: 6 })
			.mockResolvedValueOnce({ ...speed(0.8), threads: 6 });
		await testComputer();
		expect(mocks.test.mock.calls).toEqual([
			['tiny', false, false, null],
			['base', false, false, null],
			['small', false, false, 6]
		]);
		expect(Object.keys(get(modelSpeeds))).toEqual(['tiny', 'base', 'small']);
		expect(get(whisperThreads)).toBe(6);
		expect(stored.get('whisper.threads')).toBe('6');
		expect(get(modelTest)).toBeNull();
		// Each was in use while it was tested, which the list says until it is read again.
		expect(mocks.models).toHaveBeenCalled();
	});

	it('goes no further once the core has ended it', async () => {
		mocks.test.mockResolvedValueOnce(null);
		await testComputer();
		expect(mocks.test).toHaveBeenCalledTimes(1);
		expect(get(modelSpeeds)).toEqual({});
		expect(get(modelTest)).toBeNull();
	});

	it('is stopped even between two models, and says so while the core cannot stop yet', async () => {
		let done!: (speed: ModelSpeed) => void;
		mocks.test.mockImplementationOnce(() => new Promise((resolve) => (done = resolve)));
		const testing = testComputer();
		expect(get(modelTest)).toMatchObject({ model: 'tiny', stopping: false });
		await stopComputerTest();
		expect(mocks.stop).toHaveBeenCalledOnce();
		expect(get(modelTest)).toMatchObject({ model: 'tiny', stopping: true });
		// It was done before the core heard of it.
		done(speed(0.1));
		await testing;
		expect(mocks.test).toHaveBeenCalledOnce();
		expect(Object.keys(get(modelSpeeds))).toEqual(['tiny']);
		expect(get(modelTest)).toBeNull();
	});

	it('goes on after a model that does not load, and says why it did not', async () => {
		mocks.test
			.mockRejectedValueOnce({ id: 'error.whisperTest', detail: 'digest' })
			.mockResolvedValueOnce(speed(0.2));
		await testComputer();
		expect(Object.keys(get(modelSpeeds))).toEqual(['base']);
		expect(get(statusMessage)).toMatchObject({ id: 'error.whisperTest' });
	});
});

describe('what the times mean', () => {
	it('counts on a model for as many sources as it follows in half their time', () => {
		expect(sourcesFollowed(speed(0.25))).toBe(2);
		expect(sourcesFollowed(speed(0.26))).toBe(1);
		expect(sourcesFollowed(speed(0.5))).toBe(1);
		expect(sourcesFollowed(speed(0.51))).toBe(0);
		expect(sourcesFollowed(tooSlow)).toBe(0);
	});

	it('uses the graphics processor only where it is quicker and writes what was said', () => {
		expect(graphicsVerdict(speed(0.6, 0.2))).toMatchObject({ on: true, outcome: 'right' });
		expect(graphicsVerdict(speed(0.6, 0.2))!.times).toBeCloseTo(3);
		expect(paceOf(speed(0.6, 0.2))).toBeCloseTo(0.2);
		expect(graphicsVerdict(speed(0.2, 0.6))).toMatchObject({ on: false, outcome: 'right' });
		for (const outcome of ['wrong', 'failed'] as const) {
			expect(graphicsVerdict(speed(0.6, 0.1, outcome))).toMatchObject({ on: false, outcome });
			expect(paceOf(speed(0.6, 0.1, outcome))).toBeCloseTo(0.6);
		}
		expect(graphicsVerdict(speed(0.6))).toBeNull();
	});

	it('compares the two processors as far as they came in time', () => {
		// A model that is too slow for the processor may be quick enough on the other.
		const onlyThere = { ...speed(1, 0.3), processor: nothing };
		expect(paceOf(onlyThere)).toBeCloseTo(0.3);
		expect(graphicsVerdict(onlyThere)).toMatchObject({ on: true, times: Infinity });
		const right = { timed: nothing, device: null, outcome: 'right' } as const;
		expect(graphicsVerdict({ ...speed(0.6), graphics: right })).toMatchObject({
			on: false,
			times: 0
		});
		expect(graphicsVerdict({ ...tooSlow, graphics: right })).toMatchObject({
			on: false,
			times: NaN
		});
	});
});

describe('the advice', () => {
	const setup = DEFAULT_START_OPTIONS;
	const all = models(...WHISPER_MODELS);
	const tested = {
		tiny: speed(0.05),
		base: speed(0.13),
		small: speed(0.4),
		turbo: speed(0.9),
		'cohere-nano': speed(0.06),
		cohere: speed(1.2)
	};

	it('is the most accurate model that keeps up with the setup', () => {
		expect(advise(tested, setup, all)).toEqual({
			live: 'cohere-nano',
			recordings: 'cohere-nano',
			worthTrying: null
		});
		// A language that Cohere's models do not know.
		const swedish = { ...setup, spokenLanguage: 'sv' };
		expect(advise(tested, swedish, all)).toMatchObject({ live: 'small', recordings: 'turbo' });
		expect(advise(tested, { ...swedish, source: 'both' }, all).live).toBe('base');
		// Only some translate.
		const translation = { ...setup, mode: 'translate', provider: 'whisper-translate' } as const;
		expect(advise(tested, translation, all)).toMatchObject({ live: 'small', recordings: 'small' });
	});

	it('is no model when none keeps up', () => {
		expect(advise({ tiny: speed(0.7), base: tooSlow }, setup, models('tiny', 'base'))).toEqual({
			live: null,
			recordings: 'tiny',
			worthTrying: null
		});
	});

	it('names a better model to download where the time of a tested one leaves room for it', () => {
		const some = models('tiny', 'base');
		const quick = { tiny: speed(0.03), base: speed(0.08) };
		expect(advise(quick, setup, some).worthTrying?.id).toBe('cohere');
		expect(advise(quick, { ...setup, spokenLanguage: 'sv' }, some).worthTrying?.id).toBe('small');
		// Not one that would only just keep up, by a rough estimate.
		const slower = { tiny: speed(0.2), base: speed(0.4) };
		expect(advise(slower, setup, some).worthTrying?.id).toBe('cohere-nano');
		expect(advise(slower, { ...setup, spokenLanguage: 'sv' }, some).worthTrying).toBeNull();
		// Nor one less accurate than the one that is used.
		expect(advise({ cohere: speed(0.1) }, setup, models('cohere')).worthTrying).toBeNull();
	});
});
