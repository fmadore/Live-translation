import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import ApiKeyPanel, { forgetKnownKeys } from './ApiKeyPanel.svelte';
import { setLocale } from './i18n';

const mocks = vi.hoisted(() => ({
	hasApiKey: vi.fn(),
	clearApiKey: vi.fn()
}));
vi.mock('./tauri', () => ({
	isTauri: () => true,
	api: { hasApiKey: mocks.hasApiKey, clearApiKey: mocks.clearApiKey }
}));

async function mountWithKey() {
	const onAvailability = vi.fn();
	render(ApiKeyPanel, { provider: 'openai', onAvailability, onError: vi.fn() });
	const remove = await screen.findByRole('button', { name: 'Remove' });
	return { onAvailability, remove };
}

describe('ApiKeyPanel removal', () => {
	beforeEach(() => {
		setLocale('en');
		forgetKnownKeys();
		mocks.hasApiKey.mockReset().mockResolvedValue(true);
		mocks.clearApiKey.mockReset().mockResolvedValue(undefined);
	});

	it('asks before deleting, with keeping the key as the focused answer', async () => {
		const { remove } = await mountWithKey();
		await fireEvent.click(remove);

		const dialog = screen.getByRole('dialog');
		expect(dialog).toHaveAccessibleName(/Remove the .* key\?/);
		expect(mocks.clearApiKey).not.toHaveBeenCalled();
		await waitFor(() => expect(screen.getByRole('button', { name: 'Keep key' })).toHaveFocus());
	});

	it('keeps the key when the question is declined or dismissed', async () => {
		const { remove } = await mountWithKey();
		await fireEvent.click(remove);
		await fireEvent.click(screen.getByRole('button', { name: 'Keep key' }));
		expect(screen.queryByRole('dialog')).toBeNull();

		await fireEvent.click(remove);
		await fireEvent.keyDown(window, { key: 'Escape' });
		expect(screen.queryByRole('dialog')).toBeNull();

		expect(mocks.clearApiKey).not.toHaveBeenCalled();
		expect(screen.getByRole('button', { name: 'Remove' })).toBeInTheDocument();
	});

	it('deletes the key once confirmed', async () => {
		const { remove, onAvailability } = await mountWithKey();
		await fireEvent.click(remove);
		await fireEvent.click(screen.getByRole('button', { name: 'Remove key' }));

		await waitFor(() => expect(mocks.clearApiKey).toHaveBeenCalledWith('openai'));
		expect(screen.queryByRole('dialog')).toBeNull();
		await waitFor(() => expect(onAvailability).toHaveBeenLastCalledWith('openai', false));
	});
});
