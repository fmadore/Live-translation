import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import ApiKeyPanel, { forgetKnownKeys } from './ApiKeyPanel.svelte';

beforeEach(forgetKnownKeys);

// Hoisted so `vi.mock` below can reach them: the factory runs before these declarations do.
const mocks = vi.hoisted(() => ({
	tauriPresent: true,
	hasApiKey: vi.fn(),
	setApiKey: vi.fn(),
	clearApiKey: vi.fn(),
	openPage: vi.fn()
}));

vi.mock('./tauri', () => ({
	isTauri: () => mocks.tauriPresent,
	api: {
		hasApiKey: mocks.hasApiKey,
		setApiKey: mocks.setApiKey,
		clearApiKey: mocks.clearApiKey,
		openPage: mocks.openPage
	}
}));

function mount(provider: 'gemini' | 'openai' | 'deepl' = 'gemini') {
	const onAvailability = vi.fn();
	const onError = vi.fn();
	const view = render(ApiKeyPanel, { props: { provider, onAvailability, onError } });
	return { ...view, onAvailability, onError };
}

describe('ApiKeyPanel', () => {
	it('renders the key entry for its provider', () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(false);
		const { getByPlaceholderText } = mount('gemini');
		expect(getByPlaceholderText('Paste your Gemini API key')).toBeInTheDocument();
	});

	// Issue #24: the field had a placeholder and nothing else, so a screen reader landing on it
	// announced an unlabelled password box, and the placeholder vanishes as soon as typing
	// starts. The row title is its label, and the description explains what the key is for.
	it('gives the key field a real label and a description', () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(false);
		const { getByLabelText } = mount('gemini');

		const field = getByLabelText('Gemini key');
		expect(field).toHaveAttribute('type', 'password');
		expect(field).toHaveAccessibleDescription(/Windows Credential Manager/);
	});

	// The one step a new user cannot skip, and nothing else in the app says where a key comes from.
	it('opens the page where the engine’s key is made', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(false);
		const link = mount('deepl').getByRole('link', { name: /^Get a key/ });
		expect(link).toHaveAttribute('href', 'https://www.deepl.com/your-account/keys');
		await fireEvent.click(link);
		await waitFor(() => expect(mocks.openPage).toHaveBeenCalledWith({ apiKeys: 'deepl' }));
	});

	// DeepL Voice is not on DeepL's free API: the row says so before a free key is pasted.
	it('says a DeepL key has to come from a paid plan, and only for DeepL', () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(false);
		const deepl = mount('deepl');
		expect(deepl.getByLabelText('DeepL key')).toHaveAccessibleDescription(
			/paid DeepL API plan \(Growth or higher\): free API keys, which end in :fx, are refused/
		);
		deepl.unmount();
		expect(mount('gemini').getByLabelText('Gemini key')).not.toHaveAccessibleDescription(/DeepL/);
	});

	// Issue #29: a browser preview has no Credential Manager, and invoking anyway put an
	// un-actionable Tauri IPC error on screen during `npm run dev`.
	it('does not reach for the Tauri runtime in a browser preview', async () => {
		mocks.tauriPresent = false;
		mocks.hasApiKey.mockResolvedValue(true);
		const { onAvailability, onError } = mount('gemini');

		await waitFor(() => expect(onAvailability).toHaveBeenCalledWith('gemini', false, 'asking'));
		expect(mocks.hasApiKey).not.toHaveBeenCalled();
		expect(onError).not.toHaveBeenCalled();
	});

	it('asks the keychain when the desktop runtime is there', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(true);
		const { onAvailability } = mount('gemini');

		await waitFor(() => expect(onAvailability).toHaveBeenCalledWith('gemini', true));
		expect(mocks.hasApiKey).toHaveBeenCalledWith('gemini');
	});

	// The reason `checkKey` numbers its questions at all: switching provider while a slow
	// keychain read is in flight must not let the old answer decide the new provider's state,
	// which would leave Start enabled against a provider that has no key.
	it('ignores a key check that resolves after the provider has already changed', async () => {
		mocks.tauriPresent = true;
		let answerGemini: (hasKey: boolean) => void = () => {};
		mocks.hasApiKey.mockImplementation((provider: string) =>
			provider === 'gemini'
				? new Promise<boolean>((resolve) => {
						answerGemini = resolve;
					})
				: Promise.resolve(false)
		);

		const { rerender, onAvailability } = mount('gemini');
		await rerender({ provider: 'openai' });
		await waitFor(() => expect(mocks.hasApiKey).toHaveBeenCalledWith('openai'));

		// Gemini's read now lands, late, and says a key was present.
		answerGemini(true);
		await Promise.resolve();

		expect(onAvailability).not.toHaveBeenCalledWith('gemini', true);
		expect(onAvailability).toHaveBeenLastCalledWith('openai', false);
	});

	// Switching Gemini → OpenAI → Gemini used to show the key form for a keychain round trip
	// before the saved row came back: the whole checklist flashed.
	it('shows an engine it has already asked about as it was, while asking again', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(true);
		const { rerender, queryByLabelText, onAvailability } = mount('gemini');
		await waitFor(() => expect(onAvailability).toHaveBeenCalledWith('gemini', true));
		await rerender({ provider: 'openai' });
		await waitFor(() => expect(onAvailability).toHaveBeenCalledWith('openai', true));

		mocks.hasApiKey.mockReturnValue(new Promise<boolean>(() => {}));
		onAvailability.mockClear();
		await rerender({ provider: 'gemini' });

		expect(onAvailability).toHaveBeenCalledWith('gemini', true);
		expect(onAvailability).not.toHaveBeenCalledWith('gemini', false);
		expect(queryByLabelText('Gemini key')).toBeNull();
	});

	// Review U10: the engine cards stay enabled while a key is saved, and the answer used to be
	// credited to whichever engine was selected when the keychain replied.
	it('credits a saved key to the engine it was typed for, not the one selected since', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(false);
		let stored!: () => void;
		mocks.setApiKey.mockImplementationOnce(
			() => new Promise<void>((resolve) => (stored = resolve))
		);
		const { getByLabelText, getByRole, rerender, onAvailability } = mount('gemini');
		await fireEvent.input(getByLabelText('Gemini key'), { target: { value: 'test-key-123' } });
		await fireEvent.click(getByRole('button', { name: 'Save' }));
		expect(mocks.setApiKey).toHaveBeenCalledWith('gemini', 'test-key-123');

		await rerender({ provider: 'openai' });
		await waitFor(() => expect(onAvailability).toHaveBeenLastCalledWith('openai', false));
		stored();
		await waitFor(() => expect(onAvailability).toHaveBeenCalledWith('gemini', true));
		expect(onAvailability).not.toHaveBeenCalledWith('openai', true);
		// The panel stays on OpenAI's key, which is still to be entered.
		expect(getByLabelText('OpenAI key')).toHaveValue('');
	});

	// A keychain that is still locked answers its first question late. A key saved meanwhile was
	// shown as missing by that older answer, and Start was turned off again.
	it('shows a key saved before the keychain first answered as saved', async () => {
		mocks.tauriPresent = true;
		let answer!: (hasKey: boolean) => void;
		mocks.hasApiKey.mockImplementationOnce(
			() => new Promise<boolean>((resolve) => (answer = resolve))
		);
		mocks.setApiKey.mockResolvedValueOnce(undefined);
		const { getByLabelText, getByRole, queryByLabelText, rerender, onAvailability } =
			mount('gemini');
		await fireEvent.input(getByLabelText('Gemini key'), { target: { value: 'test-key-123' } });
		await fireEvent.click(getByRole('button', { name: 'Save' }));
		await waitFor(() => expect(onAvailability).toHaveBeenLastCalledWith('gemini', true));

		answer(false);
		await new Promise((resolve) => setTimeout(resolve));
		expect(onAvailability).toHaveBeenLastCalledWith('gemini', true);
		expect(queryByLabelText('Gemini key')).toBeNull();
		// Nor is the older answer what the row opens on when the engine is chosen again.
		mocks.hasApiKey.mockReturnValue(new Promise<boolean>(() => {}));
		await rerender({ provider: 'openai' });
		await rerender({ provider: 'gemini' });
		expect(onAvailability).toHaveBeenLastCalledWith('gemini', true);
	});

	it('does not bring a removed key back with an answer from before it was removed', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValueOnce(true);
		mocks.clearApiKey.mockResolvedValueOnce(undefined);
		const first = mount('openai');
		await waitFor(() => expect(first.onAvailability).toHaveBeenCalledWith('openai', true));
		first.unmount();

		let answer!: (hasKey: boolean) => void;
		mocks.hasApiKey.mockImplementationOnce(
			() => new Promise<boolean>((resolve) => (answer = resolve))
		);
		const { getByRole, findByLabelText, onAvailability } = mount('openai');
		await fireEvent.click(getByRole('button', { name: 'Remove' }));
		await fireEvent.click(getByRole('button', { name: 'Remove key' }));
		await findByLabelText('OpenAI key');
		answer(true);
		await new Promise((resolve) => setTimeout(resolve));
		expect(onAvailability).toHaveBeenLastCalledWith('openai', false);
	});

	it('Remove, once confirmed, forgets the stored key and brings the key form back', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(true);
		mocks.clearApiKey.mockResolvedValue(undefined);
		const { getByRole, queryByRole, findByLabelText, onAvailability } = mount('openai');
		await waitFor(() => expect(onAvailability).toHaveBeenCalledWith('openai', true));
		await fireEvent.click(getByRole('button', { name: 'Remove' }));
		await fireEvent.click(getByRole('button', { name: 'Remove key' }));
		expect(mocks.clearApiKey).toHaveBeenCalledExactlyOnceWith('openai');
		expect(queryByRole('dialog')).toBeNull();
		expect(await findByLabelText('OpenAI key')).toHaveValue('');
		expect(onAvailability).toHaveBeenLastCalledWith('openai', false);
	});

	// A removed key has to be found and pasted again, so a stray click on Remove asks first,
	// with Keep key focused: Enter or Escape keeps the key.
	it('asks before Remove deletes the key, with Keep key as the focused answer', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(true);
		mocks.clearApiKey.mockReset();
		const { getByRole, onAvailability } = mount('openai');
		await waitFor(() => expect(onAvailability).toHaveBeenCalledWith('openai', true));
		await fireEvent.click(getByRole('button', { name: 'Remove' }));

		expect(getByRole('dialog')).toHaveAccessibleName('Remove the OpenAI key?');
		expect(mocks.clearApiKey).not.toHaveBeenCalled();
		await waitFor(() => expect(getByRole('button', { name: 'Keep key' })).toHaveFocus());
	});

	it('keeps the key when the question is declined or dismissed', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(true);
		mocks.clearApiKey.mockReset();
		const { getByRole, queryByRole, onAvailability } = mount('openai');
		await waitFor(() => expect(onAvailability).toHaveBeenCalledWith('openai', true));
		onAvailability.mockClear();

		await fireEvent.click(getByRole('button', { name: 'Remove' }));
		await fireEvent.click(getByRole('button', { name: 'Keep key' }));
		expect(queryByRole('dialog')).toBeNull();

		await fireEvent.click(getByRole('button', { name: 'Remove' }));
		await fireEvent.keyDown(window, { key: 'Escape' });
		expect(queryByRole('dialog')).toBeNull();

		expect(mocks.clearApiKey).not.toHaveBeenCalled();
		expect(onAvailability).not.toHaveBeenCalled();
		expect(getByRole('button', { name: 'Remove' })).toBeInTheDocument();
	});

	it('Replace then Cancel keeps the stored key and reports nothing new', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(true);
		const { getByRole, getByLabelText, queryByLabelText, onAvailability } = mount('gemini');
		await waitFor(() => expect(onAvailability).toHaveBeenCalledWith('gemini', true));
		await fireEvent.click(getByRole('button', { name: 'Replace' }));
		await fireEvent.input(getByLabelText('Gemini key'), { target: { value: 'half-typed' } });
		onAvailability.mockClear();
		await fireEvent.click(getByRole('button', { name: 'Cancel' }));
		expect(queryByLabelText('Gemini key')).toBeNull();
		expect(getByRole('button', { name: 'Replace' })).toBeInTheDocument();
		expect(mocks.setApiKey).not.toHaveBeenCalled();
		expect(onAvailability).not.toHaveBeenCalled();
		// The typed text did not survive the cancel.
		await fireEvent.click(getByRole('button', { name: 'Replace' }));
		expect(getByLabelText('Gemini key')).toHaveValue('');
	});

	// The core refuses a free DeepL key with an id the interface words; it reaches the page as
	// that id, never as text, and the form stays open with what was typed.
	it('passes a refused DeepL key on as error.deeplPaidPlan and keeps the form', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockResolvedValue(false);
		const refusal = { id: 'error.deeplPaidPlan' };
		mocks.setApiKey.mockRejectedValueOnce(refusal);
		const { getByLabelText, getByRole, onAvailability, onError } = mount('deepl');
		await fireEvent.input(getByLabelText('DeepL key'), { target: { value: 'abc:fx' } });
		await fireEvent.click(getByRole('button', { name: 'Save' }));
		await waitFor(() => expect(onError).toHaveBeenCalledExactlyOnceWith(refusal));
		expect(onAvailability).not.toHaveBeenCalledWith('deepl', true);
		expect(getByLabelText('DeepL key')).toHaveValue('abc:fx');
		expect(getByRole('button', { name: 'Save' })).toBeEnabled();
	});

	// A locked keychain used to read as "no key saved", so the form asked for a key the operator
	// had already given.
	it('says the keychain refused instead of asking for a key, and asks it again', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockRejectedValueOnce({ id: 'error.keychain', detail: 'locked' });
		const { findByRole, getByRole, queryByLabelText, queryByRole, onAvailability } =
			mount('openai');
		expect(await findByRole('alert')).toHaveTextContent(
			'Windows Credential Manager refused the request (locked)'
		);
		expect(queryByLabelText('OpenAI key')).toBeNull();
		expect(onAvailability).toHaveBeenLastCalledWith('openai', false, 'unreadable');

		mocks.hasApiKey.mockResolvedValue(true);
		const again = getByRole('button', { name: 'Try again' });
		again.focus();
		await fireEvent.click(again);
		await waitFor(() => expect(getByRole('button', { name: 'Remove' })).toBeInTheDocument());
		await waitFor(() => expect(getByRole('button', { name: 'Replace' })).toHaveFocus());
		expect(queryByRole('alert')).toBeNull();
		expect(onAvailability).toHaveBeenLastCalledWith('openai', true);
	});

	it('still takes a new key while the keychain cannot be read, or the wait can be resumed', async () => {
		mocks.tauriPresent = true;
		mocks.hasApiKey.mockRejectedValue({ id: 'error.keychain' });
		mocks.setApiKey.mockResolvedValue(undefined);
		const { findByRole, getByRole, getByLabelText, onAvailability } = mount('openai');
		await fireEvent.click(await findByRole('button', { name: 'Replace' }));
		await fireEvent.click(getByRole('button', { name: 'Cancel' }));
		expect(getByRole('alert')).toBeInTheDocument();

		await fireEvent.click(getByRole('button', { name: 'Replace' }));
		await fireEvent.input(getByLabelText('OpenAI key'), { target: { value: 'sk-new' } });
		await fireEvent.click(getByRole('button', { name: 'Save' }));
		await waitFor(() => expect(onAvailability).toHaveBeenLastCalledWith('openai', true));
		expect(getByRole('button', { name: 'Remove' })).toBeInTheDocument();
	});
});
