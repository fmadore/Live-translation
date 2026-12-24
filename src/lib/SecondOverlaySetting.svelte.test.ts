import { afterEach, beforeEach, expect, it } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import { get } from 'svelte/store';
import OverlayFitNotice from './OverlayFitNotice.svelte';
import SecondOverlaySetting from './SecondOverlaySetting.svelte';
import { LOCALES, setLocale } from './i18n';
import { operatorContextMap } from './operatorContext';
import { createOverlayController } from './overlayController.svelte';
import { options, secondOverlay, secondOverlayLanguages } from './stores';
import { mockTauri, type TauriMock } from './testing/tauriMock';
import { DEFAULT_START_OPTIONS } from './startOptions';
import type { Placement } from './profiles';

const strip: Placement = { x: 2608, y: 880, width: 1824, height: 160 };
let core: TauriMock;
/** Where the core puts the second overlay; null with no display free. */
let place: Placement | null;

beforeEach(() => {
	setLocale('en');
	secondOverlay.set(false);
	secondOverlayLanguages.set('both');
	options.set({
		...DEFAULT_START_OPTIONS,
		provider: 'openai',
		mode: 'translate',
		targetLanguage: 'fr',
		secondTargetLanguage: null
	});
	place = strip;
	core = mockTauri();
	core.handle('set_second_overlay', ({ on }) => (on ? place : null));
});

afterEach(async () => {
	await core.dispose();
	options.set({ ...DEFAULT_START_OPTIONS });
});

function mount() {
	const overlay = createOverlayController();
	const view = render(SecondOverlaySetting, {
		context: operatorContextMap({ overlay })
	});
	return { ...view, overlay, toggle: () => view.getByRole('checkbox') };
}

it('is one switch until it is on, then the button that moves the second overlay', async () => {
	const view = mount();
	expect(view.toggle()).toHaveAccessibleName('Captions on a second display');
	expect(view.toggle()).not.toBeChecked();
	expect(view.queryByRole('button')).toBeNull();
	expect(view.queryByRole('combobox')).toBeNull();
	await fireEvent.click(view.toggle());
	expect(core.callsTo('set_second_overlay')).toHaveLength(0); // asks where it was left first
	await waitFor(() => expect(core.callsTo('set_second_overlay')).toHaveLength(1));
	await fireEvent.click(view.getByRole('button', { name: 'Move second overlay' }));
	const done = await waitFor(() =>
		view.getByRole('button', { name: 'Done moving the second overlay' })
	);
	expect(done).toHaveTextContent('Done');
	expect(view.overlay.moveOverlay).toBe(false);
	await fireEvent.click(view.toggle());
	await waitFor(() => expect(core.callsTo('set_second_overlay').at(-1)?.on).toBe(false));
	expect(view.queryByRole('button')).toBeNull();
});

it('says it needs another display, and can be switched off again', async () => {
	place = null;
	const view = mount();
	await fireEvent.click(view.toggle());
	await waitFor(() =>
		expect(view.getByRole('status')).toHaveTextContent(/hidden: no other display is free/)
	);
	expect(view.queryByRole('button')).toBeNull();
	await fireEvent.click(view.toggle());
	expect(get(secondOverlay)).toBe(false);
	expect(view.queryByRole('status')).toBeNull();
});

it('offers a language for each display only with two of them', async () => {
	secondOverlay.set(true);
	const view = mount();
	expect(view.queryByRole('combobox')).toBeNull();
	options.update((current) => ({ ...current, secondTargetLanguage: 'de' }));
	const select = await waitFor(() =>
		view.getByRole('combobox', { name: 'Caption language on each display' })
	);
	expect([...select.querySelectorAll('option')].map((option) => option.textContent)).toEqual([
		'Both languages on both',
		'First overlay: French. Second overlay: German',
		'First overlay: German. Second overlay: French'
	]);
	expect(select).toHaveValue('both');
	await fireEvent.change(select, { target: { value: 'swapped' } });
	expect(get(secondOverlayLanguages)).toBe('swapped');
	expect(select).toHaveValue('swapped');
});

it('names the second overlay in what it says of its captions', () => {
	const view = render(OverlayFitNotice, {
		fit: { fontSize: 20, rows: 1, squeezed: true, originalHidden: false, room: true },
		second: true
	});
	expect(view.container.querySelector('.fit-notice')?.textContent?.replace(/\s+/g, ' ')).toContain(
		'Second overlay. Drawn at 20 px'
	);
	expect(view.container.querySelector('.fit-notice')).toHaveTextContent(
		/Move second overlay, then/
	);
	expect(view.getByRole('status')).toHaveTextContent(/^Second overlay\. Captions are drawn/);
});

// Voice control finds a button by the words on it, so its name has to contain them.
it.each(LOCALES)('names its button with the words on it (%s)', async (code) => {
	setLocale(code);
	secondOverlay.set(true);
	const view = mount();
	const button = view.getByRole('button');
	const words = button.textContent?.trim();
	expect(button).toHaveAccessibleName(words);
	await fireEvent.click(button);
	await waitFor(() => expect(button.textContent?.trim()).not.toBe(words));
	expect(button.getAttribute('aria-label')).toContain(button.textContent?.trim());
});
