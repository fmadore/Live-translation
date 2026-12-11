import { beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import OverlayPresets from './OverlayPresets.svelte';
import { createOverlayController } from './overlayController.svelte';
import { operatorContextMap } from './operatorContext';
import { OVERLAY_PRESETS_KEY, overlayPresets } from './overlayPresets';
import { api } from './tauri';
import { setLocale } from './i18n';

vi.mock('./tauri', () => ({
	isTauri: () => true,
	api: {
		getOverlayPlacement: vi.fn(),
		setOverlayPlacement: vi.fn(),
		displayLayout: vi.fn()
	}
}));

const RECT = { x: 1920, y: 840, width: 1400, height: 220 };

beforeEach(() => {
	setLocale('en');
	localStorage.removeItem(OVERLAY_PRESETS_KEY);
	overlayPresets.set([]);
	vi.mocked(api.getOverlayPlacement).mockResolvedValue(RECT);
	vi.mocked(api.setOverlayPlacement).mockResolvedValue();
	vi.mocked(api.displayLayout).mockResolvedValue('0,0 1920x1080 100%');
});

it('saves the current overlay position, applies it in one click, and removes it', async () => {
	const overlay = createOverlayController();
	const view = render(OverlayPresets, {
		context: operatorContextMap({ overlay })
	});

	await fireEvent.click(view.getByRole('button', { name: 'Save position…' }));
	await fireEvent.input(view.getByLabelText('Position name'), {
		target: { value: 'Projector bottom' }
	});
	await fireEvent.click(view.getByRole('button', { name: 'Save' }));

	const applyBtn = await waitFor(() => view.getByRole('button', { name: 'Projector bottom' }));
	expect(view.getByRole('status')).toHaveTextContent('Position “Projector bottom” saved.');

	await fireEvent.click(applyBtn);
	await waitFor(() => expect(api.setOverlayPlacement).toHaveBeenCalledWith(RECT));
	await waitFor(() =>
		expect(view.getByRole('status')).toHaveTextContent('Overlay moved to “Projector bottom”.')
	);

	await fireEvent.click(view.getByRole('button', { name: 'Remove “Projector bottom”' }));
	expect(view.queryByRole('button', { name: 'Projector bottom' })).toBeNull();
	expect(view.getByRole('status')).toHaveTextContent('Position “Projector bottom” removed.');
	view.unmount();
});
