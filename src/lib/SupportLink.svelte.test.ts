import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import SupportLink from './SupportLink.svelte';
import { mockTauri, type TauriMock } from './testing/tauriMock';

let core: TauriMock | null = null;

afterEach(async () => {
	cleanup();
	await core?.dispose();
	core = null;
});

describe('SupportLink', () => {
	// A link, named for what it does and saying where it goes, so Narrator reads it as one.
	it('is a link to the support page that says it leaves the app', () => {
		const link = render(SupportLink).getByRole('link');
		expect(link).toHaveAttribute('href', 'https://buymeacoffee.com/fmadore');
		// jsdom's name computation drops the space a browser keeps before the hidden half.
		expect(link).toHaveAccessibleName(/^Buy me a coffee ?\(opens in your browser\)$/);
	});

	it('asks the core to open the page in the default browser', async () => {
		core = mockTauri();
		await fireEvent.click(render(SupportLink).getByRole('link'));
		await vi.waitFor(() => expect(core!.callsTo('open_page')).toEqual([{ page: 'support' }]));
	});

	it('says so when Windows will not open it', async () => {
		core = mockTauri();
		core.handle('open_page', () => {
			throw { id: 'error.openLink', detail: 'ShellExecute returned 2' };
		});
		const view = render(SupportLink);
		await fireEvent.click(view.getByRole('link'));
		expect(await view.findByRole('alert')).toHaveTextContent('Windows could not open the page');
	});
});
