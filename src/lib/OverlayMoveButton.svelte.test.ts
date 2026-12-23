import { beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import OverlayMoveButton from './OverlayMoveButton.svelte';
import { createOverlayController } from './overlayController.svelte';
import { operatorContextMap } from './operatorContext';
import { api } from './tauri';
import { LOCALES, setLocale } from './i18n';

// S6: one button for the rail, the pre-flight row and Settings, so the three cannot drift apart.

function controller() {
	return createOverlayController({
		...api,
		showOverlay: vi.fn().mockResolvedValue(undefined),
		setOverlayClickThrough: vi.fn().mockResolvedValue(undefined),
		setOverlayConfig: vi.fn().mockResolvedValue(undefined)
	});
}

function mount(props: Record<string, unknown>) {
	return render(OverlayMoveButton, {
		props,
		context: operatorContextMap({ overlay: controller() })
	});
}

beforeEach(() => setLocale('en'));

it('enters move mode and names the way out, as a plain button rather than a pressed toggle', async () => {
	const view = mount({});
	const move = view.getByRole('button', { name: 'Move overlay' });
	expect(move).not.toHaveAttribute('aria-pressed');
	expect(move).not.toHaveClass('primary');
	await fireEvent.click(move);
	const done = await waitFor(() => view.getByRole('button', { name: 'Done moving the overlay' }));
	expect(done).toHaveTextContent('Done');
	expect(done).toHaveClass('primary');
	expect(done).not.toHaveAttribute('aria-pressed');
});

it('draws itself as asked while idle', async () => {
	const view = mount({ idleVariant: 'warn', size: 'sm', icon: false });
	const move = view.getByRole('button', { name: 'Move overlay' });
	expect(move).toHaveClass('warn', 'sm');
	expect(move.querySelector('svg')).toBeNull();
	await fireEvent.click(move);
	await waitFor(() => expect(move).toHaveClass('primary', 'sm'));
	expect(move).not.toHaveClass('warn');
});

// Voice control finds a button by the words on it, so its name has to contain them.
it.each(LOCALES)('has a name with its visible words in it (%s)', async (code) => {
	setLocale(code);
	const view = mount({});
	const button = view.getByRole('button');
	const name = () => button.getAttribute('aria-label') ?? button.textContent ?? '';
	expect(name()).toContain(button.textContent?.trim());
	const idle = button.textContent;
	await fireEvent.click(button);
	await waitFor(() => expect(button.textContent).not.toBe(idle));
	expect(name()).toContain(button.textContent?.trim());
});

it('stays out of reach where there is no overlay to move', () => {
	const view = mount({ wide: true, disabled: true });
	const button = view.getByRole('button', { name: 'Move overlay' });
	expect(button).toBeDisabled();
	expect(button).toHaveClass('wide');
	expect(button.querySelector('svg')).not.toBeNull();
});

it('says what is missing when mounted without the page’s context', () => {
	expect(() => render(OverlayMoveButton)).toThrow('No overlay controller in context');
});
