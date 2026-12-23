import { readdirSync, readFileSync } from 'node:fs';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import { setLocale } from './i18n';
import PageLink from './PageLink.svelte';
import { mockTauri, type TauriMock } from './testing/tauriMock';
import type { AppPage } from './types';

let core: TauriMock | null = null;

afterEach(async () => {
	cleanup();
	await core?.dispose();
	core = null;
	setLocale('en');
	vi.restoreAllMocks();
});

const KEYS: AppPage = { apiKeys: 'mistral' };

const mount = (page: AppPage = KEYS) =>
	render(PageLink, {
		props: { page, children: createRawSnippet(() => ({ render: () => '<span>Get a key</span>' })) }
	});

describe('PageLink', () => {
	it('is a link that shows its address and says it leaves the app', () => {
		const link = mount().getByRole('link');
		expect(link).toHaveAttribute('href', 'https://console.mistral.ai/api-keys');
		// jsdom's name computation drops the space a browser keeps before the hidden half.
		expect(link).toHaveAccessibleName(/^Get a key ?\(opens in your browser\)$/);
	});

	// By name, never by address: the core looks the address up itself.
	it('asks the core to open the page it names', async () => {
		core = mockTauri();
		const open = vi.spyOn(window, 'open');
		await fireEvent.click(mount().getByRole('link'));
		await vi.waitFor(() => expect(core!.callsTo('open_page')).toEqual([{ page: KEYS }]));
		expect(open).not.toHaveBeenCalled();
	});

	it('says so when no browser opens, in the language shown', async () => {
		core = mockTauri();
		core.handle('open_page', () => {
			throw { id: 'error.openLink', detail: 'ShellExecute returned 2' };
		});
		const view = mount();
		await fireEvent.click(view.getByRole('link'));
		const alert = await view.findByRole('alert');
		expect(alert).toHaveTextContent('Windows could not open the page');
		setLocale('fr');
		await vi.waitFor(() => expect(alert).toHaveTextContent('Windows n’a pas pu ouvrir la page'));
	});

	// A browser preview has no core: a new tab is the closest thing to the default browser.
	it('opens a tab in a browser preview', async () => {
		const open = vi.spyOn(window, 'open').mockReturnValue(null);
		await fireEvent.click(mount('privacyPolicy').getByRole('link'));
		expect(open).toHaveBeenCalledWith(
			'https://live-translation.frederickmadore.com/privacy.html',
			'_blank',
			'noopener,noreferrer'
		);
	});
});

describe('links out of the app', () => {
	// Tauri refuses the new window such a link asks for, so in the app it does nothing, and no
	// other test sees that: a browser opens it.
	it('never rely on target="_blank"', () => {
		const files = readdirSync('src', { recursive: true, encoding: 'utf8' }).filter((file) =>
			file.endsWith('.svelte')
		);
		expect(files.length).toBeGreaterThan(20);
		const dead = files.filter((file) => readFileSync(`src/${file}`, 'utf8').includes('_blank'));
		expect(dead).toEqual([]);
	});
});
