import { beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';
import { get } from 'svelte/store';
import DeepLVocabulary from './DeepLVocabulary.svelte';
import { setLocale } from './i18n';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { options } from './stores';
import type { DeepLVocabulary as Vocabulary, StartOptions } from './types';

const mocks = vi.hoisted(() => ({ list: vi.fn() }));
vi.mock('./tauri', () => ({
	isTauri: () => true,
	api: { deeplVocabulary: mocks.list }
}));

const BOARD = { id: 'g-1', name: 'Board', into: ['fr', 'fr-CA'] } as const;
const SPEAKERS = { id: 't-1', name: 'Speakers' };
const ACCOUNT: Vocabulary = {
	glossaries: [{ ...BOARD, into: [...BOARD.into] }],
	spokenTerms: [SPEAKERS]
};

function mount(setup: Partial<StartOptions> = {}, { ask = true, locked = false } = {}) {
	options.set({
		...DEFAULT_START_OPTIONS,
		mode: 'translate',
		provider: 'deepl',
		targetLanguage: 'fr',
		...setup
	});
	return render(DeepLVocabulary, { locked, ask });
}

/** The names a list offers. */
const offered = (select: HTMLElement) =>
	[...(select as HTMLSelectElement).options].map((option) => option.text);

beforeEach(() => {
	cleanup();
	setLocale('en');
	mocks.list.mockReset().mockResolvedValue(ACCOUNT);
});

describe('choosing from the DeepL account', () => {
	it('lists what the account holds by name, and keeps the choice in the setup', async () => {
		const view = mount();
		const glossary = view.getByRole('combobox', { name: 'Glossary' });
		const terms = view.getByRole('combobox', { name: 'Spoken terms' });
		await waitFor(() => expect(offered(glossary)).toEqual(['None', 'Board']));
		expect(offered(terms)).toEqual(['None', 'Speakers']);

		await fireEvent.change(glossary, { target: { value: 'g-1' } });
		await fireEvent.change(terms, { target: { value: 't-1' } });
		expect(get(options)).toMatchObject({ deeplGlossary: BOARD, deeplSpokenTerms: SPEAKERS });
		await fireEvent.change(glossary, { target: { value: '' } });
		expect(get(options).deeplGlossary).toBeNull();
	});

	it('asks DeepL nothing until it is told to, and offers the saved choice meanwhile', async () => {
		const saved = { deeplGlossary: { ...ACCOUNT.glossaries[0] } };
		const view = mount(saved, { ask: false });
		expect(mocks.list).not.toHaveBeenCalled();
		const glossary = view.getByRole('combobox', { name: 'Glossary' });
		expect(glossary).toHaveValue('g-1');
		expect(offered(glossary)).toEqual(['None', 'Board']);
		await fireEvent.click(view.getByRole('button', { name: 'Read my DeepL account' }));
		expect(mocks.list).toHaveBeenCalledOnce();
	});

	it('takes over a new name, and says when the choice has gone', async () => {
		const renamed: Vocabulary = {
			glossaries: [{ id: 'g-1', name: 'Board 2027', into: ['de'] }],
			spokenTerms: []
		};
		mocks.list.mockResolvedValue(renamed);
		const view = mount({
			deeplGlossary: { ...ACCOUNT.glossaries[0] },
			deeplSpokenTerms: SPEAKERS
		});
		await waitFor(() =>
			expect(view.getByRole('status')).toHaveTextContent(
				'“Speakers” is no longer in your DeepL account.'
			)
		);
		expect(get(options)).toMatchObject({
			deeplGlossary: renamed.glossaries[0],
			deeplSpokenTerms: null
		});
	});

	it('names the caption languages the glossary does not cover', async () => {
		const view = mount({ secondTargetLanguage: 'de' });
		const glossary = view.getByRole('combobox', { name: 'Glossary' });
		await waitFor(() => expect(offered(glossary)).toContain('Board'));
		expect(view.queryByText(/has no entries for/)).toBeNull();
		await fireEvent.change(glossary, { target: { value: 'g-1' } });
		expect(view.getByText(/has no entries for/)).toHaveTextContent(
			'“Board” has no entries for: German. It is not used there.'
		);
	});

	it('says so when the account is empty, and when DeepL does not answer', async () => {
		mocks.list.mockResolvedValue({ glossaries: [], spokenTerms: [] });
		const view = mount();
		await waitFor(() =>
			expect(view.getByRole('status')).toHaveTextContent('Your DeepL account has none yet.')
		);
		mocks.list.mockRejectedValue({ id: 'error.deeplVocabulary', detail: 'HTTP 503: Try later' });
		await fireEvent.click(view.getByRole('button', { name: 'Read my DeepL account' }));
		expect(await view.findByRole('alert')).toHaveTextContent('HTTP 503: Try later');
	});

	it('is locked with the rest of the setup', () => {
		const view = mount({}, { locked: true });
		for (const select of view.getAllByRole('combobox')) expect(select).toBeDisabled();
		expect(view.getByRole('button')).toBeDisabled();
		expect(mocks.list).not.toHaveBeenCalled();
	});
});
