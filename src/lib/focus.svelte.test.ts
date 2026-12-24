// Actions that remove the control they were pressed from: the keyboard goes to what took its
// place instead of falling back to the top of the page.

import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import ApiKeyPanel, { forgetKnownKeys } from './ApiKeyPanel.svelte';
import DictationPanel from './DictationPanel.svelte';
import OverlayNoticeControl from './OverlayNoticeControl.svelte';
import OverlayPresets from './OverlayPresets.svelte';
import SessionControls from './SessionControls.svelte';
import ConfirmButton from './ui/ConfirmButton.svelte';
import { createDictationController } from './dictationController.svelte';
import { handFocus } from './focus';
import { setLocale } from './i18n';
import { operatorContextMap } from './operatorContext';
import { createOverlayController } from './overlayController.svelte';
import { overlayPresets } from './overlayPresets';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { applyStatus, beginSession } from './stores';

vi.mock('./tauri', () => ({
	isTauri: () => true,
	api: {
		hasApiKey: vi.fn().mockResolvedValue(true),
		setApiKey: vi.fn().mockResolvedValue(undefined),
		clearApiKey: vi.fn().mockResolvedValue(undefined),
		setOverlayConfig: vi.fn().mockResolvedValue(undefined)
	}
}));

/** Press a button the way the keyboard does: it holds focus as it acts. */
async function press(button: HTMLElement) {
	button.focus();
	await fireEvent.click(button);
}
const button = (name: string | RegExp) => screen.getByRole('button', { name });

beforeEach(() => {
	setLocale('en');
	forgetKnownKeys();
	applyStatus({ state: 'idle' });
});

describe('handing the keyboard on', () => {
	it('leaves focus alone once it has gone somewhere else', async () => {
		const [first, second] = [document.createElement('button'), document.createElement('button')];
		document.body.append(first, second);
		first.focus();
		handFocus(() => second);
		await Promise.resolve();
		await new Promise((resolve) => setTimeout(resolve));
		expect(first).toHaveFocus();
		first.remove();
		handFocus(() => second);
		await waitFor(() => expect(second).toHaveFocus());
		second.remove();
	});

	it('goes between the key’s buttons and its field', async () => {
		render(ApiKeyPanel, {
			props: { provider: 'gemini', onAvailability: vi.fn(), onError: vi.fn() }
		});
		await press(await screen.findByRole('button', { name: 'Replace' }));
		const field = screen.getByLabelText('Gemini key');
		await waitFor(() => expect(field).toHaveFocus());

		await press(button('Cancel'));
		await waitFor(() => expect(button('Replace')).toHaveFocus());

		await press(button('Replace'));
		const again = screen.getByLabelText('Gemini key');
		await waitFor(() => expect(again).toHaveFocus());
		await fireEvent.input(again, { target: { value: 'a-key' } });
		await fireEvent.keyDown(again, { key: 'Enter' });
		await waitFor(() => expect(button('Replace')).toHaveFocus());

		await press(button('Remove'));
		await press(button('Remove key'));
		await waitFor(() => expect(screen.getByLabelText('Gemini key')).toHaveFocus());
	});

	it('goes to Clear when a notice is shown, and back to its opener', async () => {
		const overlay = createOverlayController();
		render(OverlayNoticeControl, { context: operatorContextMap({ overlay }) });
		await press(button('Show a notice on the overlay…'));
		await press(screen.getAllByRole('group', { name: 'Suggestions' })[0].querySelector('button')!);
		await waitFor(() => expect(button('Clear notice')).toHaveFocus());
		await press(button('Clear notice'));
		await waitFor(() => expect(button('Show a notice on the overlay…')).toHaveFocus());
	});

	it('goes to the next saved position when one is removed, then to Save position', async () => {
		const placement = { x: 0, y: 0, width: 1400, height: 220 };
		overlayPresets.set(['One', 'Two'].map((name) => ({ id: name, name, placement })));
		render(OverlayPresets, {
			context: operatorContextMap({ overlay: createOverlayController() })
		});
		await press(button('Remove “One”'));
		await waitFor(() => expect(button('Remove “Two”')).toHaveFocus());
		await press(button('Remove “Two”'));
		await waitFor(() => expect(button('Save position…')).toHaveFocus());
	});

	it('goes to the stage when a dictation is dismissed', async () => {
		const dictation = createDictationController({ writeClipboard: async () => {} });
		dictation.lastResult = { text: 'A note.', copied: true, error: null };
		const main = document.createElement('main');
		main.tabIndex = -1;
		document.body.append(main);
		render(DictationPanel, { target: main, props: { dictation } });
		await press(button('Dismiss'));
		await waitFor(() => expect(main).toHaveFocus());
		main.remove();
	});

	it('stays on a confirmation’s button when it is cancelled', async () => {
		const props = {
			confirming: true,
			label: 'Delete',
			confirmLabel: 'Really delete',
			cancelLabel: 'Cancel',
			onask: vi.fn(),
			onconfirm: vi.fn(),
			oncancel: () => void view.rerender({ confirming: false })
		};
		const view = render(ConfirmButton, { props });
		await press(button('Cancel'));
		await waitFor(() => expect(button('Delete')).toHaveFocus());
	});

	it('stays on Cancel while a cancelled dictation stops, and it acts once', async () => {
		beginSession({ ...DEFAULT_START_OPTIONS, source: 'microphone', dictate: true });
		applyStatus({ state: 'running', origin: 'microphone' });
		const onCancelDictate = vi.fn();
		const props = {
			busy: false,
			startDisabled: false,
			rehearseDisabled: false,
			paused: false,
			onStart: vi.fn(),
			onRehearse: vi.fn(),
			onStop: vi.fn(),
			onPause: vi.fn(),
			onCancelDictate
		};
		const view = render(SessionControls, { props });
		await press(button('Cancel'));
		await view.rerender({ busy: true });
		expect(button('Cancel')).toHaveFocus();
		expect(button('Cancel')).toHaveAttribute('aria-disabled', 'true');
		await fireEvent.click(button('Cancel'));
		expect(onCancelDictate).toHaveBeenCalledOnce();
	});
});
