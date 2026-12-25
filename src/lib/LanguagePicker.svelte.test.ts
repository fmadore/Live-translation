import { expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import LanguagePicker from './LanguagePicker.svelte';
import { locale } from './i18n';

const base = {
	value: 'en' as const,
	provider: 'gemini' as const,
	favourites: ['en', 'fr'] as ('en' | 'fr')[],
	onchange: vi.fn(),
	onpin: vi.fn()
};

it('opens on the current value, filters and selects with Enter, and restores on Escape', async () => {
	locale.set('en');
	const onchange = vi.fn();
	const view = render(LanguagePicker, { ...base, onchange });
	const input = view.getByRole('combobox') as HTMLInputElement;
	// The error's status is in the DOM before there is an error: a live region inserted
	// together with its text is often missed.
	expect(view.getAllByRole('status').map((s) => s.textContent)).toEqual(['']);
	input.focus();
	await waitFor(() => expect(input).toHaveAttribute('aria-expanded', 'true'));
	// The empty-filter status arrives with the list, before it has anything to say.
	expect(view.getAllByRole('status').map((s) => s.textContent)).toEqual(['', '']);
	expect(input.selectionEnd).toBe(input.value.length);
	await fireEvent.input(input, { target: { value: 'francais' } });
	// French, then its Canadian variant, which only DeepL offers.
	await waitFor(() => expect(view.getAllByRole('option')).toHaveLength(2));
	expect(
		document.getElementById(input.getAttribute('aria-activedescendant')!)?.textContent
	).toContain('French');
	await fireEvent.keyDown(input, { key: 'Enter' });
	expect(onchange).toHaveBeenCalledWith('fr');
	expect(input).toHaveAttribute('aria-expanded', 'false');
	await fireEvent.keyDown(input, { key: 'ArrowDown' });
	await fireEvent.input(input, { target: { value: 'nonsense' } });
	expect(view.getAllByRole('status').map((s) => s.textContent)).toContain('No matching languages.');
	await fireEvent.keyDown(input, { key: 'Escape' });
	expect(input.value).toBe('EN · English');
	view.unmount();
});

it('supports arrows, Home/End, a keyboard pin button, and blur without a focus trap', async () => {
	const onpin = vi.fn();
	const view = render(LanguagePicker, { ...base, onpin });
	const input = view.getByRole('combobox');
	input.focus();
	await fireEvent.keyDown(input, { key: 'ArrowDown' });
	await fireEvent.keyDown(input, { key: 'End' });
	const options = view.getAllByRole('option');
	expect(input.getAttribute('aria-activedescendant')).toBe(options.at(-1)?.id);
	await fireEvent.keyDown(input, { key: 'Home' });
	expect(input.getAttribute('aria-activedescendant')).toBe(options[0].id);
	const pin = view.getByRole('button', { name: 'Unpin English' });
	expect(pin).toHaveAttribute('tabindex', '0');
	// Its name says the state; a pressed "Unpin" would say the opposite.
	expect(pin).not.toHaveAttribute('aria-pressed');
	pin.focus();
	await fireEvent.keyDown(pin, { key: 'Escape' });
	expect(input).toHaveAttribute('aria-expanded', 'false');
	await fireEvent.keyDown(input, { key: 'ArrowDown' });
	await fireEvent.click(view.getByRole('button', { name: 'Unpin English' }));
	expect(onpin).toHaveBeenCalledWith('en');
	await fireEvent.focusOut(input, { relatedTarget: document.body });
	expect(input).toHaveAttribute('aria-expanded', 'false');
	view.unmount();
});

it('keeps unsupported favourites visible with a reason and refuses selection', async () => {
	const onchange = vi.fn();
	const view = render(LanguagePicker, {
		...base,
		provider: 'openai',
		favourites: ['sw', 'en'],
		value: 'sw',
		onchange,
		error: 'OpenAI Realtime Translate does not support Swahili — choose another language.'
	});
	const input = view.getByRole('combobox');
	input.focus();
	await waitFor(() =>
		expect(view.getByRole('option', { name: /Swahili/ })).toHaveAttribute('aria-disabled', 'true')
	);
	await fireEvent.keyDown(input, { key: 'Enter' });
	expect(onchange).not.toHaveBeenCalled();
	expect(input).toHaveAttribute('aria-invalid', 'true');
	const error = document.getElementById(
		input
			.getAttribute('aria-describedby')!
			.split(' ')
			.find((id) => id.endsWith('-error'))!
	);
	expect(error).toHaveAttribute('role', 'status');
	expect(error).toHaveTextContent('choose another language');
	view.unmount();
});

it('a search finds a language the engine lacks, says why, and refuses it', async () => {
	locale.set('en');
	const onchange = vi.fn();
	const view = render(LanguagePicker, { ...base, provider: 'deepl', onchange });
	const input = view.getByRole('combobox');
	input.focus();
	await waitFor(() => expect(input).toHaveAttribute('aria-expanded', 'true'));
	await fireEvent.input(input, { target: { value: 'zul' } });
	const zulu = view.getByRole('option', { name: /Zulu/ });
	expect(zulu).toHaveAttribute('aria-disabled', 'true');
	expect(zulu).toHaveTextContent(/DeepL/);
	expect(view.getAllByRole('status').map((s) => s.textContent)).not.toContain(
		'No matching languages.'
	);
	await fireEvent.keyDown(input, { key: 'Enter' });
	expect(onchange).not.toHaveBeenCalled();
	view.unmount();
});

it('closes when it is disabled under the operator, and stays closed when it is enabled again', async () => {
	const view = render(LanguagePicker, base);
	const input = view.getByRole('combobox');
	input.focus();
	await waitFor(() => expect(input).toHaveAttribute('aria-expanded', 'true'));
	await view.rerender({ ...base, disabled: true });
	expect(input).toHaveAttribute('aria-expanded', 'false');
	await view.rerender({ ...base, disabled: false });
	expect(input).toHaveAttribute('aria-expanded', 'false');
	view.unmount();
});

it('keeps the first match active while typing, even after a pin reorders the list', async () => {
	const view = render(LanguagePicker, { ...base, favourites: [] });
	const input = view.getByRole('combobox');
	input.focus();
	await fireEvent.input(input, { target: { value: 'ish' } });
	const active = () => document.getElementById(input.getAttribute('aria-activedescendant')!);
	await waitFor(() => expect(active()).toBe(view.getAllByRole('option')[0]));
	const first = active()?.textContent;
	expect(first).not.toContain('Turkish');
	// Pinning another match moves it to the top; the operator's place in the list stays put.
	await view.rerender({ ...base, favourites: ['tr'] });
	expect(view.getAllByRole('option')[0]).toHaveTextContent('Turkish');
	expect(active()?.textContent).toBe(first);
	view.unmount();
});

it('offers no language first, leaves out the excluded one, and chooses none as null', async () => {
	locale.set('en');
	const onchange = vi.fn();
	const view = render(LanguagePicker, {
		...base,
		value: null,
		label: 'Second caption language',
		none: 'None',
		exclude: 'en',
		onchange
	});
	const input = view.getByRole('combobox', { name: 'Second caption language' }) as HTMLInputElement;
	expect(input.value).toBe('None');
	input.focus();
	await waitFor(() => expect(input).toHaveAttribute('aria-expanded', 'true'));
	const options = view.getAllByRole('option');
	expect(options[0]).toHaveTextContent('None');
	expect(options[0]).toHaveAttribute('aria-selected', 'true');
	expect(options.some((o) => o.textContent?.includes('English'))).toBe(false);
	await fireEvent.keyDown(input, { key: 'ArrowDown' });
	await fireEvent.keyDown(input, { key: 'ArrowUp' });
	await fireEvent.keyDown(input, { key: 'Enter' });
	expect(onchange).toHaveBeenCalledWith(null);
	view.unmount();
});
