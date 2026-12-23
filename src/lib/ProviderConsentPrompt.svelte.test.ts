import { describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import { flushSync } from 'svelte';
import ProviderConsentPrompt from './ProviderConsentPrompt.svelte';
import type { Provider } from './types';

function mount(provider: Provider = 'gemini') {
	const onChoice = vi.fn();
	const view = render(ProviderConsentPrompt, { props: { provider, onChoice } });
	flushSync();
	return { ...view, onChoice };
}

describe('ProviderConsentPrompt', () => {
	it('is a labelled modal dialog naming the provider', () => {
		const dialog = mount().getByRole('dialog');
		expect(dialog).toHaveAttribute('aria-modal', 'true');
		expect(dialog).toHaveAccessibleName('Send audio to Google Gemini?');
	});

	// Review B8: the other decision prompts focus the safe answer, and so does this one. Enter on
	// the prompt as it opens sends nothing.
	it('puts focus on Cancel, not on Send', () => {
		const { getByRole } = mount();
		expect(getByRole('button', { name: 'Cancel' })).toHaveFocus();
		expect(getByRole('button', { name: 'Send to Google Gemini' })).not.toHaveFocus();
	});

	it('links to the privacy policy by its address, which can be read or copied', () => {
		const address = 'https://live-translation.frederickmadore.com/privacy.html';
		const link = mount().getByRole('link', { name: new RegExp(`^${address}`) });
		expect(link).toHaveAttribute('href', address);
	});

	it('reports Send and Cancel', async () => {
		const { getByRole, onChoice } = mount();
		await fireEvent.click(getByRole('button', { name: 'Send to Google Gemini' }));
		expect(onChoice).toHaveBeenLastCalledWith(true);
		await fireEvent.click(getByRole('button', { name: 'Cancel' }));
		expect(onChoice).toHaveBeenLastCalledWith(false);
	});

	// Two providers may keep what they receive for more than the captions, and only about them is
	// it said.
	it.each([
		['gemini', /free.*Google uses this audio/, /Anonymous improvement data/],
		['gemini-transcribe', /free.*Google uses this audio/, /Anonymous improvement data/],
		['mistral', /Anonymous improvement data/, /Google uses this audio/]
	] as const)('says what %s may do with the audio', (provider, said, notSaid) => {
		const { getByText, queryByText } = mount(provider);
		expect(getByText(said)).toBeVisible();
		expect(queryByText(notSaid)).toBeNull();
	});

	it.each(['openai', 'openai-transcribe', 'deepl', 'qwen'] as const)(
		'adds nothing for %s',
		(id) => {
			expect(mount(id).queryByText(/improve its (products|services)/)).toBeNull();
		}
	);
});
