import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import GlobalShortcutsSetting from './GlobalShortcutsSetting.svelte';
import { desktopKeys, globalShortcutStatus } from './globalShortcuts';
import { globalShortcuts } from './stores';
import { setLocale } from './i18n';

afterEach(() => {
	cleanup();
	globalShortcuts.set(false);
	globalShortcutStatus.set({ registered: [], failed: [] });
	desktopKeys.set(null);
	setLocale('en');
});

const SWITCH = 'Use shortcuts while other apps are in front';

describe('GlobalShortcutsSetting', () => {
	it('is off by default and lists the two keys, with an empty status region', () => {
		const view = render(GlobalShortcutsSetting, { browserMode: false });
		const toggle = view.getByRole('checkbox', { name: SWITCH });
		expect(toggle).not.toBeChecked();
		expect(view.getByText('Ctrl+Alt+Shift+P', { exact: false }));
		expect(view.getByText('Pause / resume captions'));
		expect(view.getByText('Show / hide overlay'));
		expect(view.getByRole('status')).toHaveTextContent('');
		// Two keys, and never a Start or Stop one.
		expect(view.container.querySelectorAll('dt')).toHaveLength(2);
		expect(view.queryByText('Start / stop session')).toBeNull();
	});

	it('persists the switch', async () => {
		const view = render(GlobalShortcutsSetting, { browserMode: false });
		await fireEvent.click(view.getByRole('checkbox', { name: SWITCH }));
		expect(localStorage.getItem('shortcuts.global')).toBe('true');
	});

	it('names a key another app holds, in a status region, in the interface language', async () => {
		globalShortcuts.set(true);
		globalShortcutStatus.set({ registered: ['toggle-pause'], failed: ['toggle-overlay'] });
		const view = render(GlobalShortcutsSetting, { browserMode: false });
		expect(view.getByRole('status')).toHaveTextContent(
			'Could not register Ctrl+Alt+Shift+O: another app already uses it.'
		);
		setLocale('fr');
		await expect
			.poll(() => view.getByRole('status').textContent)
			.toContain('Impossible d’enregistrer Ctrl+Alt+Maj+O');
	});

	it('says nothing of a refusal once the switch is off', () => {
		globalShortcutStatus.set({ registered: [], failed: ['toggle-pause'] });
		const view = render(GlobalShortcutsSetting, { browserMode: false });
		expect(view.getByRole('status')).toHaveTextContent('');
	});

	describe('on a desktop that holds the keys itself', () => {
		const listed = (view: { container: HTMLElement }) =>
			[...view.container.querySelectorAll('dt')].map((dt) => dt.textContent?.trim());

		it('says that the desktop is asking, and still names the keys it is asking about', () => {
			globalShortcuts.set(true);
			desktopKeys.set({ state: 'asking' });
			const view = render(GlobalShortcutsSetting, { browserMode: false });
			expect(view.getByRole('status')).toHaveTextContent('Your desktop is asking');
			expect(listed(view)).toEqual(['Ctrl+Alt+Shift+P', 'Ctrl+Alt+Shift+O']);
		});

		it('lists the keys the desktop gave, which may not be the ones asked for', async () => {
			globalShortcuts.set(true);
			desktopKeys.set({
				state: 'granted',
				keys: { 'toggle-pause': 'Press <Super><Shift>F9', 'toggle-overlay': 'Ctrl+Alt+Shift+O' }
			});
			const view = render(GlobalShortcutsSetting, { browserMode: false });
			expect(listed(view)).toEqual(['Super+Shift+F9', 'Ctrl+Alt+Shift+O']);
			// ARIA would be told of keys that do nothing.
			expect(view.container.querySelector('[aria-keyshortcuts]')).toBeNull();
			expect(view.getByRole('status')).toHaveTextContent(
				'You can change them in the desktop’s settings.'
			);
			// One of them taken away in the desktop's settings.
			desktopKeys.set({ state: 'granted', keys: { 'toggle-pause': 'F9' } });
			await expect.poll(() => listed(view)).toEqual(['F9', 'No keys']);
			expect(view.getByRole('status')).toHaveTextContent('Choose them in its settings.');
		});

		it('says so when the user has told the desktop no, though the switch is off again', () => {
			desktopKeys.set({ state: 'refused' });
			const view = render(GlobalShortcutsSetting, { browserMode: false });
			expect(view.getByRole('checkbox', { name: SWITCH })).not.toBeChecked();
			expect(view.getByRole('status')).toHaveTextContent('Turn this on to try again.');
			expect(listed(view)).toEqual(['Ctrl+Alt+Shift+P', 'Ctrl+Alt+Shift+O']);
		});

		it('gives the commands to run where the desktop gives no keys', () => {
			globalShortcuts.set(true);
			// What XWayland refuses is beside the point then.
			globalShortcutStatus.set({ registered: [], failed: ['toggle-pause'] });
			desktopKeys.set({
				state: 'missing',
				commands: {
					'toggle-pause': '/usr/bin/live-translation --toggle-pause',
					'toggle-overlay': '/usr/bin/live-translation --toggle-overlay'
				}
			});
			const view = render(GlobalShortcutsSetting, { browserMode: false });
			expect(listed(view)).toEqual([
				'/usr/bin/live-translation --toggle-pause',
				'/usr/bin/live-translation --toggle-overlay'
			]);
			expect(view.getByRole('status')).toHaveTextContent('a shortcut for each of these commands');
			expect(view.getByRole('status')).not.toHaveTextContent('Could not register');
		});
	});

	it('cannot be switched on in a browser preview', () => {
		const view = render(GlobalShortcutsSetting, { browserMode: true });
		expect(view.getByRole('checkbox', { name: SWITCH })).toBeDisabled();
	});
});
