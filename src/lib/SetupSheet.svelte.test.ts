import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import { get } from 'svelte/store';
import SetupSheet from './SetupSheet.svelte';
import { createSetupActions, LAST_ENGINES_KEY } from './setupActions';
import { options } from './stores';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { setLocale } from './i18n';
import { en } from './i18n/en';
import type { PreflightController } from './preflightController.svelte';
import { operatorContextMap } from './operatorContext';
import { createRecordingController } from './recordingController.svelte';

/** Just the preflight surface the sheet reads with the demo selected. */
function preflight(whisperRefused: boolean) {
	return {
		microphones: [],
		outputs: [],
		applications: [],
		applicationCaptureSupported: null,
		refreshing: false,
		refreshingApplications: false,
		refresh: vi.fn(),
		refreshApplications: vi.fn(),
		invalidateAudioTest: vi.fn(),
		whisperRefused,
		whisperCpuMissing: whisperRefused ? 'AVX, AVX2, FMA…' : ''
	} as unknown as PreflightController;
}

function mount(whisperRefused: boolean) {
	const actions = createSetupActions({
		locked: () => false,
		invalidateAudioTest: vi.fn(),
		refreshDevices: vi.fn(),
		whisperRefused: () => whisperRefused
	});
	return render(SetupSheet, {
		props: {
			actions,
			recording: createRecordingController({ launch: vi.fn() }),
			locked: false,
			// Keeps the Whisper model panel from asking a core that is not there.
			browserMode: true,
			usesMic: true,
			usesSystem: false,
			languageError: ''
		},
		context: operatorContextMap({ preflight: preflight(whisperRefused) })
	});
}

beforeEach(() => {
	setLocale('en');
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'ondevice' });
	// Each test starts from the default engine of each mode, not one an earlier test chose.
	localStorage.removeItem(LAST_ENGINES_KEY);
});
// Storage outlives a file in this pool: leave no engine behind for the next one.
afterEach(() => localStorage.removeItem(LAST_ENGINES_KEY));

describe('the engine step', () => {
	it('shows Whisper as unavailable, with the reason, on a processor that cannot run it', async () => {
		const view = mount(true);
		const whisper = view.getByRole('button', { name: /On this computer/ });
		expect(whisper).toBeDisabled();
		expect(whisper).toHaveTextContent(
			'Not available on this processor (it lacks AVX, AVX2, FMA…). The other engines still work.'
		);
		await fireEvent.click(whisper);
		expect(get(options).provider).toBe('ondevice');
		expect(view.getByRole('button', { name: /Built-in demo/ })).toHaveAttribute(
			'aria-pressed',
			'true'
		);
	});

	// Review N1: the id broke off a lone "0" at a narrow width.
	it('breaks a model id only between its words', async () => {
		const view = mount(false);
		const voxtral = view.getByRole('button', { name: /^Mistral Voxtral/ });
		await fireEvent.click(voxtral);
		const parts = [...voxtral.querySelectorAll('.model-part')].map((part) => part.textContent);
		expect(parts).toEqual(['voxtral-', 'mini-', 'transcribe-', 'realtime-3-1']);
		expect(voxtral.querySelectorAll('wbr')).toHaveLength(3);
		// Whisper's label is words, and wraps at its spaces as before.
		const whisper = view.getByRole('button', { name: /^On this computer/ });
		expect(whisper.querySelector('.model-part')).toBeNull();
	});

	// Five cards of three lines each pushed the next step out of the window.
	it('gives an engine one line, its name and rate, until it is chosen', async () => {
		const view = mount(false);
		const gemini = view.getByRole('button', { name: /^Google Gemini/ });
		expect(gemini).toHaveTextContent(/^Google Gemini\s*\$[\d.–]+\/hr$/);
		expect(gemini).toHaveAttribute('title', expect.stringContaining('gemini'));
		await fireEvent.click(gemini);
		expect(gemini).toHaveTextContent('Writes speech word for word, fillers included.');
		expect(gemini.querySelector('.engine-model')).not.toBeNull();
		expect(gemini).not.toHaveAttribute('title');
	});

	it('offers Whisper as usual when the processor can run it', async () => {
		const view = mount(false);
		const whisper = view.getByRole('button', { name: /On this computer/ });
		expect(whisper).toBeEnabled();
		expect(whisper).not.toHaveTextContent('Not available');
		await fireEvent.click(whisper);
		expect(get(options).provider).toBe('whisper');
	});
});

describe('DeepL', () => {
	it('is offered among the translation engines, with its endpoint and why to choose it', async () => {
		options.set({ ...DEFAULT_START_OPTIONS });
		const view = mount(false);
		expect(view.queryByRole('button', { name: /^DeepL/ })).toBeNull();
		await fireEvent.click(view.getByRole('button', { name: /^Live translation/ }));
		const engine = view.getByRole('button', { name: /^DeepL/ });
		// A paid plan limits who can use it, so it is said before the choice, not after.
		expect(engine).toHaveTextContent('Experimental · needs a paid plan');
		expect(engine).toHaveTextContent('≈ $1.85/hr');
		await fireEvent.click(engine);
		expect(get(options)).toMatchObject({ mode: 'translate', provider: 'deepl' });
		expect(engine).toHaveAttribute('aria-pressed', 'true');
		expect(engine).toHaveTextContent('v3/voice/realtime');
		expect(engine).toHaveTextContent('Needs a paid DeepL API plan (Growth or higher).');
	});
});

describe('Whisper translation', () => {
	it('is offered among the translation engines, and not among the subtitle ones', async () => {
		options.set({ ...DEFAULT_START_OPTIONS });
		const view = mount(false);
		expect(view.queryByRole('button', { name: /into English only/ })).toBeNull();
		await fireEvent.click(view.getByRole('button', { name: /^Live translation/ }));
		const engine = view.getByRole('button', {
			name: /^On this computer Whisper · into English only/
		});
		await fireEvent.click(engine);
		expect(get(options)).toMatchObject({ mode: 'translate', provider: 'whisper-translate' });
		expect(engine).toHaveAttribute('aria-pressed', 'true');
	});

	it('says English is the only caption language instead of offering a second one', () => {
		options.set({
			...DEFAULT_START_OPTIONS,
			mode: 'translate',
			provider: 'whisper-translate',
			targetLanguage: 'en',
			secondTargetLanguage: 'fr'
		});
		const view = mount(false);
		expect(
			view.getByText(
				'Whisper translates into English only, so there is no second caption language.'
			)
		).toBeInTheDocument();
		expect(view.queryByRole('combobox', { name: 'Second caption language' })).toBeNull();
		// Nothing to flip to, so no F2 hint either.
		expect(view.queryByText(en.rail.flipHint)).toBeNull();
		// It still listens for the spoken language, which it translates from…
		expect(view.getByRole('combobox', { name: 'Spoken language' })).toBeEnabled();
		expect(view.getByText(/The language Whisper translates from/)).toBeInTheDocument();
		// …and the model step says which model translates well.
		expect(view.getByText(/Choose Small: Tiny and Base translate poorly/)).toBeInTheDocument();
	});
});

describe('Names and terms', () => {
	it('are offered with Voxtral, under its spoken-language hint, and with Gemini Transcribe', async () => {
		options.set({ ...DEFAULT_START_OPTIONS, provider: 'mistral', glossary: ['UNESCO'] });
		const view = mount(false);
		expect(view.getByText(/Sent to Mistral as a hint/)).toBeInTheDocument();
		expect(view.getByRole('group', { name: 'Names and terms' })).toBeInTheDocument();
		expect(view.getByText(/^Voxtral favours these spellings/)).toBeInTheDocument();
		expect(view.getByRole('button', { name: 'Remove “UNESCO”' })).toBeInTheDocument();

		await fireEvent.click(view.getByRole('button', { name: /^Google Gemini/ }));
		expect(get(options)).toMatchObject({ provider: 'gemini-transcribe', glossary: ['UNESCO'] });
		expect(view.getByText(/^Gemini favours these spellings/)).toBeInTheDocument();
		expect(view.getByRole('button', { name: 'Remove “UNESCO”' })).toBeInTheDocument();
		// Only Whisper cuts a long list.
		expect(view.queryByText(/reads the list as a short prompt/)).toBeNull();
	});

	it('are offered with Whisper, which says a long list is cut', () => {
		for (const [mode, provider] of [
			['transcribe', 'whisper'],
			['translate', 'whisper-translate']
		] as const) {
			options.set({ ...DEFAULT_START_OPTIONS, mode, provider, glossary: ['UNESCO'] });
			const view = mount(false);
			expect(view.getByRole('group', { name: 'Names and terms' })).toBeInTheDocument();
			expect(view.getByText(/^Whisper reads the list as a short prompt/)).toBeInTheDocument();
			view.unmount();
		}
	});

	it('are offered with Gemini Live Translate, hidden with OpenAI translate, and kept across switches', async () => {
		options.set({ ...DEFAULT_START_OPTIONS, provider: 'mistral', glossary: ['UNESCO'] });
		const view = mount(false);
		await fireEvent.click(view.getByRole('button', { name: /^Live translation/ }));
		expect(get(options).provider).toBe('gemini');
		expect(view.getByRole('group', { name: 'Names and terms' })).toBeInTheDocument();
		expect(get(options).glossary).toEqual(['UNESCO']);

		await fireEvent.click(view.getByRole('button', { name: /^OpenAI/ }));
		expect(get(options).provider).toBe('openai');
		expect(view.queryByRole('group', { name: 'Names and terms' })).toBeNull();
		expect(get(options).glossary).toEqual(['UNESCO']);
	});
});

describe('leaving out the call heard by the room mic', () => {
	const label = 'Leave out the call heard by the room mic';

	it('is offered with Both sources only, and off until turned on', async () => {
		options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', source: 'microphone' });
		const view = mount(false);
		expect(view.queryByLabelText(label)).toBeNull();
		options.set({ ...get(options), source: 'both' });
		const toggle = await view.findByLabelText(label);
		expect(toggle).not.toBeChecked();
		await fireEvent.click(toggle);
		expect(get(options).dropMicEcho).toBe(true);
	});

	it('is not offered with the demonstration', () => {
		options.set({ ...DEFAULT_START_OPTIONS, provider: 'ondevice', source: 'both' });
		const view = mount(false);
		expect(view.queryByLabelText(label)).toBeNull();
	});
});
