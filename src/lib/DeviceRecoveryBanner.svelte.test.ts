import { beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import DeviceRecoveryBanner from './DeviceRecoveryBanner.svelte';
import { setLocale } from './i18n';
import { applyStatus, options } from './stores';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { api } from './tauri';
import type { Origin } from './types';

vi.mock('./tauri', () => ({
	isTauri: () => true,
	api: { openPage: vi.fn().mockResolvedValue(undefined) }
}));

function banner(failed: Origin, id: string) {
	const actions = { onRetry: vi.fn(), onFallback: vi.fn(), onReselect: vi.fn() };
	const view = render(DeviceRecoveryBanner, {
		props: { failed, reason: { id }, busy: false, ...actions }
	});
	return { view, actions };
}

beforeEach(() => {
	vi.clearAllMocks();
	setLocale('en');
	applyStatus({ state: 'idle' });
	options.set({
		...DEFAULT_START_OPTIONS,
		source: 'both',
		micDeviceId: 'mic-1',
		systemDeviceId: 'render-1',
		systemCapture: { kind: 'output' }
	});
});

it('says what failed, why, and that nothing is lost by trying again', async () => {
	const { view, actions } = banner('microphone', 'error.micStream');
	const region = view.getByRole('region', { name: 'Audio device lost' });
	expect(region).toHaveTextContent(/^Room mic: The microphone stopped sending audio\./);
	expect(region).toHaveTextContent('Trying again starts a new session. Your transcript is kept.');
	// The settings are a button, not an address to type.
	expect(region).not.toHaveTextContent('ms-settings');
	// Start, in the toolbar above, is the green button of a window with nothing running.
	const retry = view.getByRole('button', { name: 'Try again' });
	expect(retry).not.toHaveClass('primary');
	await fireEvent.click(retry);
	expect(actions.onRetry).toHaveBeenCalledOnce();
	await fireEvent.click(view.getByRole('button', { name: 'Use the default device' }));
	expect(actions.onFallback).toHaveBeenCalledOnce();
	view.unmount();
});

it('offers the default device only to a source that was on another one', () => {
	options.update((o) => ({ ...o, micDeviceId: null }));
	const onDefault = banner('microphone', 'error.micNone').view;
	expect(onDefault.getByRole('button', { name: 'Try again' })).toBeEnabled();
	expect(onDefault.queryByRole('button', { name: 'Use the default device' })).toBeNull();
	onDefault.unmount();
	const { view } = banner('system', 'error.outputDisconnected');
	expect(view.getByRole('button', { name: 'Use the default device' })).toBeEnabled();
	view.unmount();
});

it('warns that the source still captioned stops too', () => {
	applyStatus({ state: 'running', origin: 'system' });
	const { view } = banner('microphone', 'error.micStream');
	expect(view.getByRole('region')).toHaveTextContent('The other source is still captioned');
	expect(view.getByRole('button', { name: 'Stop and try again' })).toHaveClass('primary');
	expect(view.getByRole('button', { name: 'Stop and use the default device' })).toBeEnabled();
	view.unmount();
});

it.each([
	['microphone', 'error.micCapture', 'microphone'],
	['microphone', 'error.micNone', 'sound'],
	['system', 'error.systemCapture', 'systemAudio'],
	['system', 'error.outputDisconnected', 'sound']
] as const)('opens the settings where %s’s %s is put right', async (failed, id, page) => {
	const { view } = banner(failed, id);
	await fireEvent.click(view.getByRole('button', { name: 'Open system settings' }));
	expect(api.openPage).toHaveBeenCalledExactlyOnceWith({ systemSettings: page });
	view.unmount();
});

it('asks for the application again when it closed, which no setting puts right', async () => {
	options.update((o) => ({ ...o, systemCapture: { kind: 'application', process: null } }));
	const { view, actions } = banner('system', 'error.applicationClosed');
	expect(view.queryByRole('button', { name: 'Open system settings' })).toBeNull();
	await fireEvent.click(view.getByRole('button', { name: 'Select an application' }));
	expect(actions.onReselect).toHaveBeenCalledOnce();
	view.unmount();
});
