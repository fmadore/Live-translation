import { beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import { get } from 'svelte/store';

const native = vi.hoisted(() => ({
	handlers: {} as Record<string, (value?: unknown) => void>,
	startSession: vi.fn(),
	stopSession: vi.fn(),
	startAudioTest: vi.fn()
}));
vi.mock('./tauri', () => ({
	isTauri: () => true,
	api: new Proxy(
		{
			startSession: native.startSession,
			stopSession: native.stopSession,
			startAudioTest: native.startAudioTest,
			listMicrophones: vi.fn().mockResolvedValue([{ id: 'mic-1', name: 'Mic', isDefault: true }]),
			listOutputs: vi.fn().mockResolvedValue([{ id: 'render-1', name: 'Dock', isDefault: true }]),
			listApplications: vi.fn().mockResolvedValue({ supported: true, applications: [] }),
			onDeviceReadiness: vi.fn().mockResolvedValue({ ready: true }),
			readRecovery: vi.fn().mockResolvedValue(null)
		},
		{
			get: (target, key) =>
				key in target ? target[key as keyof typeof target] : vi.fn().mockResolvedValue(undefined)
		}
	),
	on: new Proxy(
		{},
		{
			get: (_, key) => (handler: (value?: unknown) => void) => {
				native.handlers[String(key)] = handler;
				return Promise.resolve(() => {
					delete native.handlers[String(key)];
				});
			}
		}
	)
}));
vi.mock('./textScale', () => ({ followTextScale: async () => () => {} }));
// The page follows the theme at init; with `isTauri` true, the real module would ask a window
// that is not there for its title bar and log the TypeError.
vi.mock('./theme', async (importOriginal) => ({
	...(await importOriginal<typeof import('./theme')>()),
	followTheme: () => () => {}
}));
vi.mock('./overlayController.svelte', () => ({
	createOverlayController: () => ({
		captionFaces: [],
		initialize() {},
		async restorePlacement() {},
		pushOverlayConfig() {},
		applyState() {},
		overlayVisible: true,
		moveOverlay: false,
		notice: '',
		setNotice() {},
		clearNotice() {},
		noteCaption() {},
		noteSessionState() {}
	})
}));
import Page from '../routes/+page.svelte';
import {
	options,
	applyStatus,
	beginSession,
	transcript,
	pushCaption,
	clearTranscript
} from './stores';
import { locale } from './i18n';
import { aiConsent } from './aiConsent';
import type { RunStatus, StatusUpdate } from './types';

// The sessions below were started, so their provider was agreed to.
aiConsent.set(['Gemini']);

/** The newest run's number, and a status of that run as the core sends it. */
let run = 0;
const report = (status: StatusUpdate) =>
	native.handlers.status({ ...status, run, elapsedMs: 0 } satisfies RunStatus);

beforeEach(() => {
	run += 1;
});

it('reselecting an application stops capture without widening scope or discarding text', async () => {
	vi.clearAllMocks();
	locale.set('en');
	clearTranscript();
	applyStatus({ state: 'idle' });
	options.set({
		source: 'both',
		provider: 'gemini',
		mode: 'translate',
		targetLanguage: 'en',
		systemCapture: { kind: 'application', process: { pid: 123, createdAt: 'old' } }
	});
	native.stopSession.mockImplementation(async () => {
		report({ state: 'idle' });
		return run;
	});
	const view = render(Page);
	await waitFor(() => expect(native.handlers.status).toBeTypeOf('function'));
	beginSession();
	report({ state: 'running', origin: 'microphone' });
	pushCaption({
		origin: 'microphone',
		turnId: 1,
		text: 'Keep application transcript',
		sourceText: '',
		final: true,
		startMs: 0,
		endMs: 100
	});
	report({
		state: 'error',
		origin: 'system',
		message: { id: 'error.systemCapture', detail: 'Application closed' }
	});
	await waitFor(() =>
		expect(view.getByRole('button', { name: 'Stop and select an application' })).toBeInTheDocument()
	);
	expect(view.queryByRole('button', { name: /default device/ })).toBeNull();
	await fireEvent.click(view.getByRole('button', { name: 'Stop and select an application' }));
	await waitFor(() =>
		expect(get(options).systemCapture).toEqual({ kind: 'application', process: null })
	);
	expect(native.stopSession).toHaveBeenCalledOnce();
	expect(native.startSession).not.toHaveBeenCalled();
	expect(get(transcript)[0].text).toBe('Keep application transcript');
	view.unmount();
});

it('keeps the failed endpoint until an explicit fallback and drains before restarting', async () => {
	vi.clearAllMocks();
	locale.set('en');
	clearTranscript();
	options.set({
		source: 'both',
		provider: 'gemini',
		mode: 'translate',
		targetLanguage: 'en',
		micDeviceId: 'mic-1',
		systemDeviceId: 'render-1'
	});
	applyStatus({ state: 'idle' });
	const order: string[] = [];
	native.stopSession.mockImplementation(async () => {
		order.push('stop');
		report({ state: 'idle' });
		return run;
	});
	native.startSession.mockImplementation(async () => {
		order.push('start');
		return ++run;
	});
	const view = render(Page);
	await waitFor(() => expect(native.handlers.status).toBeTypeOf('function'));
	beginSession();
	report({ state: 'running', origin: 'microphone' });
	pushCaption({
		origin: 'microphone',
		turnId: 1,
		text: 'Keep this transcript',
		sourceText: '',
		final: true,
		startMs: 0,
		endMs: 100
	});
	report({
		state: 'error',
		origin: 'system',
		message: { id: 'error.systemCapture', detail: 'Dock unplugged' }
	});
	await waitFor(() =>
		expect(view.getByRole('button', { name: 'Stop and use the default device' })).toBeDefined()
	);
	expect(get(options).systemDeviceId).toBe('render-1');
	await fireEvent.click(view.getByRole('button', { name: 'Stop and use the default device' }));
	await waitFor(() => expect(native.startSession).toHaveBeenCalled());
	expect(order).toEqual(['stop', 'start']);
	expect(native.startSession).toHaveBeenCalledWith(
		expect.objectContaining({ micDeviceId: 'mic-1', systemDeviceId: null })
	);
	expect(get(transcript).some((line) => line.text === 'Keep this transcript')).toBe(true);
	view.unmount();
});

// Review D16: the button followed only the setup lock while the action also refused during a
// capture failure, so after a failure, choosing another mic and clicking Test audio did nothing.
it('tests audio while the capture-failure banner is up', async () => {
	vi.clearAllMocks();
	locale.set('en');
	clearTranscript();
	options.set({
		source: 'microphone',
		provider: 'gemini',
		mode: 'translate',
		targetLanguage: 'en',
		micDeviceId: 'mic-1'
	});
	applyStatus({ state: 'idle' });
	native.startAudioTest.mockResolvedValue(undefined);
	const view = render(Page);
	await waitFor(() => expect(native.handlers.status).toBeTypeOf('function'));
	beginSession();
	report({ state: 'running', origin: 'microphone' });
	report({
		state: 'error',
		origin: 'microphone',
		message: { id: 'error.micCapture', detail: 'Headset unplugged' }
	});
	await waitFor(() =>
		expect(view.getByRole('button', { name: 'Use the default device' })).toBeDefined()
	);
	const test = view.getByRole('button', { name: 'Test audio' });
	expect(test).toBeEnabled();
	await fireEvent.click(test);
	await waitFor(() => expect(native.startAudioTest).toHaveBeenCalledOnce());
	// The automatic fallback stays held, so Retry still means the chosen endpoint.
	expect(get(options).micDeviceId).toBe('mic-1');
	view.unmount();
});
