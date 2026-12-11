import { get } from 'svelte/store';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import GlossaryList from './GlossaryList.svelte';
import { options } from './stores';
import { DEFAULT_START_OPTIONS, SESSION_OPTIONS_KEY } from './startOptions';
import { MAX_GLOSSARY_TERMS } from './glossary';
import { setLocale } from './i18n';
import { api } from './tauri';

vi.mock('./tauri', async (original) => {
	const actual = await original<typeof import('./tauri')>();
	return { ...actual, api: { ...actual.api, saveTranscript: vi.fn() } };
});

const VOXTRAL = { ...DEFAULT_START_OPTIONS, provider: 'mistral' } as const;

beforeEach(() => {
	options.set({ ...VOXTRAL, glossary: ['UNESCO', 'Ki-Zerbo'] });
});

afterEach(() => {
	vi.mocked(api.saveTranscript).mockReset();
	options.set({ ...DEFAULT_START_OPTIONS });
	setLocale('en');
});

it('adds and removes names and terms in the saved setup', async () => {
	const view = render(GlossaryList, { locked: false });
	const field = view.getByLabelText('Add a name or term');

	await fireEvent.input(field, { target: { value: '  Université Joseph Ki-Zerbo ' } });
	await fireEvent.click(view.getByRole('button', { name: 'Add' }));
	expect(get(options).glossary).toEqual(['UNESCO', 'Ki-Zerbo', 'Université Joseph Ki-Zerbo']);
	// Saved with the rest of the setup, so the next launch and a profile both have it.
	expect(JSON.parse(localStorage.getItem(SESSION_OPTIONS_KEY)!).glossary).toEqual([
		'UNESCO',
		'Ki-Zerbo',
		'Université Joseph Ki-Zerbo'
	]);
	expect(field).toHaveValue('');
	await waitFor(() =>
		expect(view.getByRole('status')).toHaveTextContent('“Université Joseph Ki-Zerbo” added.')
	);

	await fireEvent.click(view.getByRole('button', { name: 'Remove “UNESCO”' }));
	expect(get(options).glossary).toEqual(['Ki-Zerbo', 'Université Joseph Ki-Zerbo']);
	// Focus stays in the list, on the term that took the removed one's place.
	await waitFor(() =>
		expect(view.getByRole('button', { name: 'Remove “Ki-Zerbo”' })).toHaveFocus()
	);
	await waitFor(() => expect(view.getByRole('status')).toHaveTextContent('“UNESCO” removed.'));
});

it('says the list is empty once the last term is removed, and returns to the field', async () => {
	const view = render(GlossaryList, { locked: false });
	for (const term of ['UNESCO', 'Ki-Zerbo'])
		await fireEvent.click(view.getByRole('button', { name: `Remove “${term}”` }));
	expect(get(options).glossary).toEqual([]);
	expect(view.queryByRole('list')).toBeNull();
	expect(view.getByText('No names or terms yet.')).toBeInTheDocument();
	await waitFor(() => expect(view.getByLabelText('Add a name or term')).toHaveFocus());
});

it('explains a rejected entry beside the field, and clears it on the next edit', async () => {
	const view = render(GlossaryList, { locked: false });
	const field = view.getByLabelText('Add a name or term');
	const add = view.getByRole('button', { name: 'Add' });

	await fireEvent.input(field, { target: { value: '   ' } });
	expect(add).toBeDisabled();

	await fireEvent.input(field, { target: { value: ' unesco ' } });
	await fireEvent.click(add);
	const alert = view.getByRole('alert');
	expect(alert).toHaveTextContent('“unesco” is already in the list.');
	expect(field).toHaveAttribute('aria-invalid', 'true');
	expect(field).toHaveAttribute('aria-describedby', alert.id);

	await fireEvent.input(field, { target: { value: 'x'.repeat(201) } });
	expect(view.queryByRole('alert')).toBeNull();
	expect(field).not.toHaveAttribute('aria-invalid');
	await fireEvent.click(add);
	expect(view.getByRole('alert')).toHaveTextContent('An entry can be at most 200 characters long.');

	expect(get(options).glossary).toEqual(['UNESCO', 'Ki-Zerbo']);
});

it('refuses a term past the limit', async () => {
	const full = Array.from({ length: MAX_GLOSSARY_TERMS }, (_, i) => `Term ${i}`);
	options.set({ ...VOXTRAL, glossary: full });
	const view = render(GlossaryList, { locked: false });
	await fireEvent.input(view.getByLabelText('Add a name or term'), {
		target: { value: 'One more' }
	});
	await fireEvent.click(view.getByRole('button', { name: 'Add' }));
	expect(view.getByRole('alert')).toHaveTextContent(
		'The list holds up to 1000 names and terms. Remove one first.'
	);
	expect(get(options).glossary).toEqual(full);
});

it('cannot be changed while setup is locked', async () => {
	const view = render(GlossaryList, { locked: true });
	expect(view.getByLabelText('Add a name or term')).toBeDisabled();
	expect(view.getByRole('button', { name: 'Add' })).toBeDisabled();
	const remove = view.getByRole('button', { name: 'Remove “UNESCO”' });
	expect(remove).toBeDisabled();
	await fireEvent.click(remove);
	expect(get(options).glossary).toEqual(['UNESCO', 'Ki-Zerbo']);
});

it('is translated, with each language’s own quotation marks', () => {
	setLocale('fr');
	const fr = render(GlossaryList, { locked: false });
	expect(fr.getByRole('group', { name: 'Noms et termes' })).toBeInTheDocument();
	expect(fr.getByRole('button', { name: 'Retirer « UNESCO »' })).toBeInTheDocument();
	fr.unmount();
	setLocale('de');
	const de = render(GlossaryList, { locked: false });
	expect(de.getByRole('group', { name: 'Namen und Begriffe' })).toBeInTheDocument();
	expect(de.getByRole('button', { name: '„UNESCO“ entfernen' })).toBeInTheDocument();
});

it('says Cohere does not read the list, which stays for the other engines', () => {
	options.set({
		...DEFAULT_START_OPTIONS,
		provider: 'whisper',
		whisperModel: 'cohere-nano',
		glossary: ['UNESCO']
	});
	const view = render(GlossaryList, { locked: false });
	expect(
		view.getByText(
			'Cohere does not read names and terms: the list stays saved for the other engines and Whisper’s models.'
		)
	).toBeInTheDocument();
	expect(view.queryByText(/reads the list as a short prompt/)).toBeNull();
	expect(view.getByRole('button', { name: 'Remove “UNESCO”' })).toBeInTheDocument();
	view.unmount();
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', whisperModel: 'small' });
	const whisper = render(GlossaryList, { locked: false });
	expect(whisper.getByText(/Whisper favours these spellings/)).toBeInTheDocument();
	expect(whisper.getByText(/reads the list as a short prompt/)).toBeInTheDocument();
});

/** `count` distinct terms. */
const terms = (count: number) => Array.from({ length: count }, (_, i) => `Term ${i}`);

it('adds every line pasted into the field, and says what it left out', async () => {
	const view = render(GlossaryList, { locked: false });
	const field = view.getByLabelText('Add a name or term');
	await fireEvent.paste(field, {
		clipboardData: { getData: () => 'IWAC\r\nunesco\n\nOuagadougou\tBurkina Faso\n' }
	});
	expect(get(options).glossary).toEqual(['UNESCO', 'Ki-Zerbo', 'IWAC', 'Ouagadougou']);
	expect(field).toHaveValue('');
	await waitFor(() =>
		expect(view.getByRole('status')).toHaveTextContent('2 entries added. 1 already in the list.')
	);
});

it('leaves a single pasted line to the field', async () => {
	const view = render(GlossaryList, { locked: false });
	await fireEvent.paste(view.getByLabelText('Add a name or term'), {
		clipboardData: { getData: () => 'IWAC' }
	});
	expect(get(options).glossary).toEqual(['UNESCO', 'Ki-Zerbo']);
});

it('imports a CSV file’s first column', async () => {
	const view = render(GlossaryList, { locked: false });
	const file = new File(['Term,Note\n"Ki-Zerbo, Joseph",historian\nIWAC,archive\n'], 'terms.csv', {
		type: 'text/csv'
	});
	const picker = view.container.querySelector<HTMLInputElement>('input[type="file"]')!;
	await fireEvent.change(picker, { target: { files: [file] } });
	await waitFor(() =>
		expect(get(options).glossary).toEqual([
			'UNESCO',
			'Ki-Zerbo',
			'Term',
			'Ki-Zerbo, Joseph',
			'IWAC'
		])
	);
	await waitFor(() => expect(view.getByRole('status')).toHaveTextContent('3 entries added.'));
});

it('imports a CSV file Excel saved on a French Windows', async () => {
	const view = render(GlossaryList, { locked: false });
	// Windows-1252 with semicolons, as Excel's "CSV" writes where `;` is the list separator.
	const text = 'Nom;Rôle\r\nAïssata Cissé;Oratrice\r\nUniversité de Lomé;Institution\r\n';
	const bytes = Uint8Array.from(text, (char) => char.charCodeAt(0));
	const file = new File([bytes], 'noms.csv', { type: 'text/csv' });
	const picker = view.container.querySelector<HTMLInputElement>('input[type="file"]')!;
	await fireEvent.change(picker, { target: { files: [file] } });
	await waitFor(() =>
		expect(get(options).glossary).toEqual([
			'UNESCO',
			'Ki-Zerbo',
			'Nom',
			'Aïssata Cissé',
			'Université de Lomé'
		])
	);
});

it('exports the list as a text file, one term per line', async () => {
	vi.mocked(api.saveTranscript).mockResolvedValue('C:\\names-and-terms.txt');
	const view = render(GlossaryList, { locked: false });
	await fireEvent.click(view.getByRole('button', { name: 'Export…' }));
	expect(api.saveTranscript).toHaveBeenCalledWith('UNESCO\nKi-Zerbo\n', 'names-and-terms.txt');
	await waitFor(() =>
		expect(view.getByRole('status')).toHaveTextContent('List saved to C:\\names-and-terms.txt.')
	);
});

it('says when the export failed', async () => {
	vi.mocked(api.saveTranscript).mockRejectedValue(new Error('disk full'));
	const view = render(GlossaryList, { locked: false });
	await fireEvent.click(view.getByRole('button', { name: 'Export…' }));
	await waitFor(() =>
		expect(view.getByRole('alert')).toHaveTextContent('The list could not be saved.')
	);
});

it('clears the whole list after asking once', async () => {
	const view = render(GlossaryList, { locked: false });
	await fireEvent.click(view.getByRole('button', { name: 'Clear all' }));
	expect(get(options).glossary).toEqual(['UNESCO', 'Ki-Zerbo']);
	await fireEvent.click(view.getByRole('button', { name: 'Remove all 2 entries' }));
	expect(get(options).glossary).toEqual([]);
	await waitFor(() => expect(view.getByRole('status')).toHaveTextContent('The list is empty.'));
});

it('finds entries in a long list, and says which engines are sent only the first ones', async () => {
	options.set({ ...VOXTRAL, glossary: terms(150) });
	const view = render(GlossaryList, { locked: false });
	expect(view.getByText('150 of 1000 entries.')).toBeInTheDocument();
	expect(
		view.getByText(/is sent the first 100 entries: put the most important at the top\./)
	).toBeInTheDocument();
	await fireEvent.input(view.getByLabelText('Find in the list'), { target: { value: 'term 14' } });
	// Term 14 and Term 140 to 149.
	expect(view.getAllByRole('button', { name: /^Remove “Term 14/ })).toHaveLength(11);
	await fireEvent.input(view.getByLabelText('Find in the list'), { target: { value: 'nothing' } });
	expect(view.getByText('No entry matches.')).toBeInTheDocument();
	view.unmount();

	// Gemini Transcribe is sent all of them.
	options.set({ ...VOXTRAL, provider: 'gemini-transcribe', glossary: terms(150) });
	const gemini = render(GlossaryList, { locked: false });
	expect(gemini.queryByText(/is sent the first/)).toBeNull();
});

it('shows import, export and clear feedback visibly (not only in sr-only)', async () => {
	vi.mocked(api.saveTranscript).mockResolvedValue('C:\\names-and-terms.txt');
	const view = render(GlossaryList, { locked: false });
	const field = view.getByLabelText('Add a name or term');

	await fireEvent.paste(field, { clipboardData: { getData: () => 'IWAC\nunesco\n' } });
	const notice = view.container.querySelector('.notice');
	expect(notice).not.toBeNull();
	expect(notice).toHaveTextContent('1 entry added. 1 already in the list.');
	expect(notice).not.toHaveClass('sr-only');

	await fireEvent.click(view.getByRole('button', { name: 'Export…' }));
	await waitFor(() =>
		expect(view.container.querySelector('.notice')).toHaveTextContent(
			'List saved to C:\\names-and-terms.txt.'
		)
	);

	// Rejecting an oversized clipboard paste surfaces the import error without hanging.
	await fireEvent.paste(field, {
		clipboardData: { getData: () => `${'a'.repeat(1024 * 1024 + 10)}\nb` }
	});
	expect(view.getByRole('alert')).toHaveTextContent('The file could not be read.');
	expect(view.container.querySelector('.notice')).toBeNull();
});

it('resets clear confirmation on lock, empty list, or batch import, and clears search on import', async () => {
	options.set({ ...VOXTRAL, glossary: terms(35) });
	const view = render(GlossaryList, { locked: false });

	// Filter to a non-matching query, then paste new entries: the filter resets so they appear.
	const search = view.getByLabelText('Find in the list');
	await fireEvent.input(search, { target: { value: 'does-not-match' } });
	expect(view.getByText('No entry matches.')).toBeInTheDocument();

	await fireEvent.click(view.getByRole('button', { name: 'Clear all' }));
	expect(view.getByRole('button', { name: 'Remove all 35 entries' })).toBeInTheDocument();

	await fireEvent.paste(view.getByLabelText('Add a name or term'), {
		clipboardData: { getData: () => 'Abidjan\nLomé\n' }
	});
	expect(search).toHaveValue('');
	expect(view.getByRole('button', { name: 'Remove “Abidjan”' })).toBeInTheDocument();
	expect(view.queryByRole('button', { name: /Remove all/ })).toBeNull();
	expect(view.getByRole('button', { name: 'Clear all' })).toBeInTheDocument();

	// Removing the last entry while confirming clear resets confirmation mode.
	options.set({ ...VOXTRAL, glossary: ['Only'] });
	await fireEvent.click(view.getByRole('button', { name: 'Clear all' }));
	expect(view.getByRole('button', { name: 'Remove the entry' })).toBeInTheDocument();
	await fireEvent.click(view.getByRole('button', { name: 'Remove “Only”' }));
	await waitFor(() => expect(view.queryByRole('button', { name: 'Remove the entry' })).toBeNull());
	expect(view.getByRole('button', { name: 'Clear all' })).toBeDisabled();

	// Locking while confirming clear also cancels confirmation.
	options.set({ ...VOXTRAL, glossary: ['Only'] });
	await fireEvent.click(view.getByRole('button', { name: 'Clear all' }));
	expect(view.getByRole('button', { name: 'Remove the entry' })).toBeInTheDocument();
	await view.rerender({ locked: true });
	expect(view.queryByRole('button', { name: 'Remove the entry' })).toBeNull();
	expect(view.getByRole('button', { name: 'Clear all' })).toBeDisabled();
});
