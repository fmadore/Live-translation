import { beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor, within } from '@testing-library/svelte';
import { get } from 'svelte/store';
import ComputerTest from './ComputerTest.svelte';
import { graphicsTried, modelSpeeds, modelTest, whisperThreads } from './computerTest';
import { setLocale } from './i18n';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { options, statusMessage, whisperModels } from './stores';
import { WHISPER_MODELS, type ModelSpeed, type WhisperModelId } from './types';

const mocks = vi.hoisted(() => ({ test: vi.fn(), models: vi.fn(), stop: vi.fn() }));
vi.mock('./tauri', () => ({
	api: {
		testWhisperModel: mocks.test,
		whisperModels: mocks.models,
		stopWhisperTest: mocks.stop
	}
}));

/** `seconds` for each second of audio, on the processor and on the graphics processor. */
const speed = (
	seconds: number,
	onGraphics?: number,
	{
		outcome = 'right',
		npu = false,
		...rest
	}: Partial<ModelSpeed> & {
		outcome?: NonNullable<ModelSpeed['graphics']>['outcome'];
		npu?: boolean;
	} = {}
): ModelSpeed => ({
	processor: { audioMs: 20_000, tookMs: 20_000 * seconds },
	graphics:
		onGraphics === undefined
			? null
			: {
					timed: { audioMs: 20_000, tookMs: 20_000 * onGraphics },
					device: npu ? 'Qualcomm Hexagon NPU' : 'GPU',
					npu,
					outcome
				},
	threads: null,
	busy: false,
	...rest
});
/** The time of a model that was not even done with the first window in time. */
const nothing = { audioMs: 0, tookMs: 0 };
const models = (...installed: WhisperModelId[]) =>
	WHISPER_MODELS.map((id) => ({
		id,
		bytes: 190_085_487,
		installed: installed.includes(id),
		downloading: false,
		downloadedBytes: 0,
		inUse: false
	}));
const setUp = (...installed: WhisperModelId[]) => {
	whisperModels.set(models(...installed));
	mocks.models.mockResolvedValue(models(...installed));
	return render(ComputerTest, { locked: false });
};
/** What each row of the table says, its cells joined. */
const rows = (table: HTMLElement) =>
	within(table)
		.getAllByRole('row')
		.map((row) => [...row.children].map((cell) => cell.textContent.trim()).join(' | '));

beforeEach(() => {
	vi.resetAllMocks();
	setLocale('en');
	options.set({ ...DEFAULT_START_OPTIONS, spokenLanguage: 'sv' });
	modelSpeeds.set({});
	modelTest.set(null);
	graphicsTried.set(false);
	whisperThreads.set(null);
	statusMessage.set('');
});

it('is offered once there is a model to test, and not while the setup is locked', async () => {
	const view = setUp();
	expect(view.queryByRole('button')).toBeNull();
	whisperModels.set(models('base'));
	const button = await view.findByRole('button', { name: 'Test this computer' });
	expect(button).toBeEnabled();
	await view.rerender({ locked: true });
	expect(button).toBeDisabled();
});

it('tests the downloaded models one after the other, and says which to use for what', async () => {
	const finish: ((speed: ModelSpeed) => void)[] = [];
	mocks.test.mockImplementation(() => new Promise((resolve) => finish.push(resolve)));
	const view = setUp('base', 'small', 'turbo');
	const button = view.getByRole('button', { name: 'Test this computer' });
	button.focus();
	await fireEvent.click(button);
	const status = view.getByRole('status');
	expect(status).toHaveTextContent('Testing Base, 1 of 3…');
	// The same button, so that whoever is on it can stop what they began.
	expect(button).toHaveTextContent('Stop the test');
	expect(button).toHaveFocus();
	finish[0](speed(0.12, undefined, { threads: 6 }));
	await waitFor(() => expect(status).toHaveTextContent('Testing Small, 2 of 3…'));
	expect(rows(view.getByRole('table'))).toEqual([
		'Model | Keeps up with | An hour takes',
		'Base | two sources | 7 min'
	]);
	finish[1](speed(0.4));
	await waitFor(() => expect(status).toHaveTextContent('Testing Large v3 Turbo, 3 of 3…'));
	expect(view.queryByRole('button', { name: /^Use/ })).toBeNull();
	finish[2](speed(0.95));
	await waitFor(() =>
		expect(status).toHaveTextContent(
			'Best for live captions here: Small. Best for recordings: Large v3 Turbo.'
		)
	);
	expect(rows(view.getByRole('table')).slice(1)).toEqual([
		'Base | two sources | 7 min',
		'Small | one source | 24 min',
		'Large v3 Turbo | recordings only | 57 min'
	]);
	expect(view.getByText(/works best with 6 threads/)).toBeInTheDocument();
	expect(button).toHaveTextContent('Test this computer');

	await fireEvent.click(view.getByRole('button', { name: 'Use Small' }));
	expect(get(options)).toMatchObject({ whisperModel: 'small', whisperGpu: true });
	expect(view.queryByRole('button', { name: /^Use/ })).toBeNull();
});

it('can be stopped, and then says what is left to test', async () => {
	let end!: (nothing: null) => void;
	mocks.test
		.mockResolvedValueOnce(speed(0.05))
		.mockImplementationOnce(() => new Promise((resolve) => (end = resolve)));
	const view = setUp('tiny', 'base');
	await fireEvent.click(view.getByRole('button', { name: 'Test this computer' }));
	await waitFor(() => expect(view.getByRole('status')).toHaveTextContent('Testing Base, 2 of 2…'));
	await fireEvent.click(view.getByRole('button', { name: 'Stop the test' }));
	expect(mocks.stop).toHaveBeenCalledOnce();
	// A model that is reading cannot be stopped before it is done with that.
	await waitFor(() => expect(view.getByRole('status')).toHaveTextContent('Stopping…'));
	end(null);
	expect(await view.findByText('Not tested yet: Base.')).toBeInTheDocument();
	expect(rows(view.getByRole('table')).slice(1)).toEqual(['Tiny | two sources | 3 min']);
	// The best of those tested may not be the best there is.
	expect(view.getByRole('status')).toHaveTextContent('');
});

it('says when the graphics processor is better left alone, and leaves it alone', async () => {
	options.set({ ...DEFAULT_START_OPTIONS, spokenLanguage: 'sv', whisperModel: 'base' });
	modelSpeeds.set({ base: speed(0.2, 0.05, { outcome: 'wrong' }) });
	const view = setUp('base');
	expect(view.getByText(/writes the wrong words here/)).toBeInTheDocument();
	// By the processor's time: what the other wrote is worth nothing.
	expect(rows(view.getByRole('table')).slice(1)).toEqual(['Base | two sources | 12 min']);
	await fireEvent.click(view.getByRole('button', { name: 'Switch the graphics processor off' }));
	expect(get(options)).toMatchObject({ whisperModel: 'base', whisperGpu: false });

	modelSpeeds.set({ base: speed(0.2, 0.3) });
	expect(await view.findByText(/is no faster than the processor here/)).toBeInTheDocument();
	modelSpeeds.set({ base: speed(0.45, 0.03) });
	expect(await view.findByText(/is 15 times as fast as the processor/)).toBeInTheDocument();
	// Not even done with the first window in time: the processor, and then the other one.
	modelSpeeds.set({ base: { ...speed(1, 0.1), processor: nothing } });
	expect(await view.findByText(/is many times as fast as the processor/)).toBeInTheDocument();
	const tooSlow = { timed: nothing, device: null, outcome: 'right' } as const;
	modelSpeeds.set({ base: { ...speed(0.2), graphics: tooSlow } });
	expect(await view.findByText(/is no faster than the processor here/)).toBeInTheDocument();
	expect(view.queryByText(/wrong words/)).toBeNull();

	// As on a Snapdragon, whose driver Whisper does not use.
	expect(view.queryByText(/finds no graphics processor/)).toBeNull();
	modelSpeeds.set({ base: speed(0.2) });
	graphicsTried.set(true);
	expect(await view.findByText(/finds no graphics processor/)).toBeInTheDocument();
	modelSpeeds.set({ 'cohere-nano': speed(0.1) });
	whisperModels.set(models('cohere-nano'));
	await waitFor(() => expect(view.queryByText(/finds no graphics processor/)).toBeNull());
});

it('names the models that the graphics processor failed with, and how it does with the others', async () => {
	options.set({ ...DEFAULT_START_OPTIONS, spokenLanguage: 'sv', whisperModel: 'base' });
	const failed = speed(0.9, 0, { outcome: 'failed' });
	modelSpeeds.set({ base: speed(0.3, 0.1), small: failed, turbo: failed });
	const view = setUp('base', 'small', 'turbo');
	expect(
		view.getByText(
			'With Small and Large v3 Turbo, the graphics processor failed and the processor took over.'
		)
	).toBeInTheDocument();
	expect(
		view.getByText('The graphics processor is 3 times as fast as the processor.')
	).toBeInTheDocument();
	expect(view.queryByText(/wrong words|finds no graphics/)).toBeNull();
	// Base is to be used as it is, on the graphics processor.
	expect(view.queryByRole('button', { name: /^Use|^Switch/ })).toBeNull();
});

it('says when no model keeps up, and when the computer was busy', async () => {
	modelSpeeds.set({ base: { ...speed(1, undefined, { busy: true }), processor: nothing } });
	const view = setUp('base');
	expect(view.getByRole('status')).toHaveTextContent('None of these keeps up with live speech');
	expect(rows(view.getByRole('table')).slice(1)).toEqual(['Base | nothing | over 2 h']);
	expect(view.getByText(/Other programs were using the processor/)).toBeInTheDocument();
});

it('names the NPU when the test timed the Hexagon NPU', async () => {
	options.set({ ...DEFAULT_START_OPTIONS, spokenLanguage: 'sv', whisperModel: 'base' });
	const failed = speed(0.9, 0, { outcome: 'failed', npu: true });
	modelSpeeds.set({ base: speed(0.4, 0.05, { npu: true }), small: failed });
	const view = setUp('base', 'small');
	expect(
		view.getByText('With Small, the NPU failed and the processor took over.')
	).toBeInTheDocument();
	expect(view.getByText('The NPU is 8 times as fast as the processor.')).toBeInTheDocument();
	modelSpeeds.set({ base: speed(0.2, 0.3, { npu: true }) });
	expect(await view.findByText(/The NPU is no faster than the processor here/)).toBeInTheDocument();
});

it('names a more accurate model that would probably keep up too', () => {
	modelSpeeds.set({ tiny: speed(0.02) });
	const view = setUp('tiny');
	expect(view.getByText(/^Small \(182\sMB\) is more accurate/)).toBeInTheDocument();
});
