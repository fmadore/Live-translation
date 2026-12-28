import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';
import { api } from './tauri';
import { createPreflightController } from './preflightController.svelte';
import { createOverlayController } from './overlayController.svelte';
import {
	describeStatus,
	micLevel,
	options,
	overlayFontSize,
	overlayCaptionWidth,
	statusMessage,
	systemLevel
} from './stores';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { describeError } from './errors';
import { en } from './i18n/en';
import type { StartOptions, WhisperModelInfo } from './types';

/** Pushes go out at once rather than once a frame, so each edit's push can be checked. */
const pushAtOnce = (push: () => void) => push();

beforeEach(() => {
	statusMessage.set('');
});
afterEach(() => {
	vi.useRealTimers();
});

it('expires live signal while retaining verification until the input changes', () => {
	vi.useFakeTimers();
	const probe = createPreflightController(false, { locked: () => false });
	probe.noteLevel({ source: 'microphone', rms: 0.2, peak: 0.4 });
	expect(probe.micSignal).toBe(true);
	vi.advanceTimersByTime(3000);
	expect(probe.micSignal).toBe(false);
	expect(probe.micVerified).toBe(true);
	probe.invalidateAudioTest();
	expect(probe.micVerified).toBe(false);
	probe.dispose();
	expect(vi.getTimerCount()).toBe(0);
});

it('never ticks the audio check from a rehearsal, whose sound is the bundled sample', () => {
	vi.useFakeTimers();
	let rehearsing = true;
	const probe = createPreflightController(false, {
		locked: () => false,
		rehearsing: () => rehearsing
	});
	probe.noteLevel({ source: 'system', rms: 0.2, peak: 0.4 });
	expect(probe.systemSignal).toBe(true);
	expect(probe.systemVerified).toBe(false);
	probe.noteLevel({ source: 'microphone', rms: 0.2, peak: 0.4 });
	expect(probe.micVerified).toBe(false);
	rehearsing = false;
	probe.noteLevel({ source: 'system', rms: 0.2, peak: 0.4 });
	expect(probe.systemVerified).toBe(true);
	probe.dispose();
	expect(vi.getTimerCount()).toBe(0);
});

it('holds the silenced warning while the core repeats it and drops it for real sound', () => {
	vi.useFakeTimers();
	const probe = createPreflightController(false, { locked: () => false });
	probe.noteLevel({ source: 'system', rms: 0, peak: 0, silenced: true });
	expect(probe.systemSilenced).toBe(true);
	expect(probe.systemSignal).toBe(false);
	vi.advanceTimersByTime(3000);
	expect(probe.systemSilenced).toBe(false);
	probe.noteLevel({ source: 'system', rms: 0, peak: 0, silenced: true });
	probe.noteLevel({ source: 'system', rms: 0.2, peak: 0.4 });
	expect(probe.systemSilenced).toBe(false);
	expect(probe.systemSignal).toBe(true);
	probe.dispose();
	expect(vi.getTimerCount()).toBe(0);
});

it('prevents overlapping test starts and leaves native events authoritative', async () => {
	let release!: () => void;
	const startAudioTest = vi.fn(
		() =>
			new Promise<void>((resolve) => {
				release = resolve;
			})
	);
	const probe = createPreflightController(
		true,
		{ locked: () => false },
		{ ...api, startAudioTest }
	);
	const starting = probe.startAudioTest();
	await probe.startAudioTest();
	expect(startAudioTest).toHaveBeenCalledTimes(1);
	expect(probe.audioTestBusy).toBe(true);
	probe.applyAudioTest({ active: true });
	// Review C12: the core sends its error, not a sentence (`Option<AppError>` in types.rs), and
	// it reaches the status line still structured, to be worded in the interface language.
	const failure = { id: 'error.micStream', detail: 'Device disconnected' };
	probe.applyAudioTest({ active: false, message: failure });
	release();
	await starting;
	expect(probe.audioTesting).toBe(false);
	expect(probe.audioTestBusy).toBe(false);
	expect(get(statusMessage)).toEqual(failure);
	expect(describeError(get(statusMessage), en)).toBe(`${en.error.micStream} (Device disconnected)`);
});

it('empties the meters when a sound test ends', () => {
	const probe = createPreflightController(true, { locked: () => false }, api);
	const levels = () => [get(micLevel).rms, get(systemLevel).rms];
	probe.applyAudioTest({ active: true });
	probe.noteLevel({ source: 'microphone', rms: 0.2, peak: 0.4 });
	probe.noteLevel({ source: 'system', rms: 0.3, peak: 0.5 });
	expect(levels()).toEqual([0.2, 0.3]);
	probe.applyAudioTest({ active: false, message: { id: 'error.applicationClosed' } });
	expect(levels()).toEqual([0, 0]);
	expect(probe.systemVerified).toBe(true);
});

it('asks the core once whether this processor can run local Whisper', async () => {
	// A browser preview has no engine to protect and never asks.
	const preview = createPreflightController(false, { locked: () => false });
	expect(preview.whisperCpu).toEqual({ supported: true, missing: [] });
	await preview.refreshWhisperCpu();
	expect(preview.whisperRefused).toBe(false);

	const whisperCpuSupport = vi.fn().mockResolvedValue({
		supported: false,
		missing: ['AVX', 'AVX2', 'FMA', 'F16C', 'BMI2']
	});
	const probe = createPreflightController(
		true,
		{ locked: () => false },
		{ ...api, whisperCpuSupport }
	);
	// Unknown until answered: not refused, but not known to be supported either.
	expect(probe.whisperCpu).toBeNull();
	expect(probe.whisperRefused).toBe(false);
	await probe.refreshWhisperCpu();
	expect(probe.whisperRefused).toBe(true);
	expect(probe.whisperCpuMissing).toBe('AVX, AVX2, FMA…');

	// A failed question is not a refusal: the core still checks at Start.
	const failing = createPreflightController(
		true,
		{ locked: () => false },
		{
			...api,
			whisperCpuSupport: vi.fn().mockRejectedValue(new Error('ipc'))
		}
	);
	await failing.refreshWhisperCpu();
	expect(failing.whisperCpu).toEqual({ supported: true, missing: [] });
});

it('lets a capture failure hold the saved devices without refusing an audio test', async () => {
	options.update((value) => ({
		...value,
		provider: 'gemini',
		source: 'microphone',
		micDeviceId: 'unplugged'
	}));
	const startAudioTest = vi.fn().mockResolvedValue(undefined);
	const probe = createPreflightController(
		true,
		{ locked: () => false, holdSelection: () => true },
		{
			...api,
			startAudioTest,
			listMicrophones: vi
				.fn()
				.mockResolvedValue([{ id: 'mic-1', name: 'Available', isDefault: true }]),
			listOutputs: vi.fn().mockResolvedValue([])
		}
	);
	await probe.refresh();
	// The failure banner's Retry still needs the endpoint the operator chose.
	expect(get(options).micDeviceId).toBe('unplugged');
	await probe.startAudioTest();
	expect(startAudioTest).toHaveBeenCalledOnce();
});

// Review U11: both used to be stored as finished sentences in whichever language was showing,
// so a change of interface language left them in the old one.
it('words its own status messages where they are read', async () => {
	const { fr } = await import('./i18n/fr');
	const previous = get(options);
	const startAudioTest = vi.fn();
	const probe = createPreflightController(
		true,
		{ locked: () => false },
		{
			...api,
			startAudioTest,
			listMicrophones: vi.fn().mockResolvedValue([{ id: 'mic-1', name: 'Mic', isDefault: true }]),
			listOutputs: vi.fn().mockResolvedValue([{ id: 'render-1', name: 'Dock', isDefault: true }])
		}
	);
	try {
		// The application to capture is not running.
		options.set({
			...DEFAULT_START_OPTIONS,
			mode: 'translate',
			provider: 'gemini',
			source: 'system',
			systemCapture: {
				kind: 'application',
				process: { pid: 42, createdAt: '2026-10-23T08:00:00Z' }
			}
		});
		await probe.startAudioTest();
		expect(startAudioTest).not.toHaveBeenCalled();
		const missing = get(statusMessage);
		expect(describeStatus(missing, en, 'en')).toBe(en.applications.missing);
		expect(describeStatus(missing, fr, 'fr')).toBe(fr.applications.missing);

		// The saved microphone is gone, so the idle setup falls back to the default.
		statusMessage.set('');
		options.set({ ...DEFAULT_START_OPTIONS, micDeviceId: 'unplugged' });
		await probe.refresh();
		expect(get(options).micDeviceId).toBeNull();
		const fallback = get(statusMessage);
		expect(describeStatus(fallback, en, 'en')).toBe(en.devices.idleFallback);
		expect(describeStatus(fallback, fr, 'fr')).toBe(fr.devices.idleFallback);
	} finally {
		probe.dispose();
		options.set(previous);
	}
});

it('calls an engine ready only on the key, model or check that belongs to it', async () => {
	const probe = createPreflightController(
		true,
		{ locked: () => false },
		{
			...api,
			whisperCpuSupport: vi.fn().mockResolvedValue({ supported: true, missing: [] }),
			onDeviceReadiness: vi.fn().mockResolvedValue({
				ready: true,
				engine: 'built-in-demo',
				state: 'ready',
				canPrepare: false
			})
		}
	);

	const gemini: StartOptions = { ...DEFAULT_START_OPTIONS, mode: 'translate', provider: 'gemini' };
	expect(probe.engineBlocker(gemini, [])).toBe('checking');
	probe.noteKey('gemini', false, 'asking');
	expect(probe.engineBlocker(gemini, [])).toBe('checking');
	probe.noteKey('gemini', false, 'unreadable');
	expect(probe.engineBlocker(gemini, [])).toBe('keyUnreadable');
	probe.noteKey('gemini', true);
	expect(probe.engineBlocker(gemini, [])).toBeNull();
	// Switching engines never borrows the previous one's answer while the panel asks again.
	expect(probe.engineBlocker({ ...gemini, provider: 'openai' }, [])).toBe('checking');
	probe.noteKey('gemini', false);
	expect(probe.engineBlocker(gemini, [])).toBe('key');

	const whisper: StartOptions = { ...DEFAULT_START_OPTIONS, provider: 'whisper' };
	const base: WhisperModelInfo = {
		id: 'base',
		bytes: 1,
		installed: true,
		downloading: false,
		downloadedBytes: 0,
		inUse: false
	};
	// Not until the core has said this processor can run it.
	expect(probe.engineBlocker(whisper, [base])).toBe('checking');
	await probe.refreshWhisperCpu();
	expect(probe.engineBlocker(whisper, [base])).toBeNull();
	// The core has not listed its models yet, which is not the same as having none.
	expect(probe.engineBlocker(whisper, [])).toBe('checking');
	expect(probe.engineBlocker(whisper, [{ ...base, installed: false, downloading: true }])).toBe(
		'downloading'
	);
	expect(probe.engineBlocker({ ...whisper, whisperModel: 'small' }, [base])).toBe('model');
	// Turbo transcribes, and cannot translate however installed it is.
	const turbo: WhisperModelInfo = { ...base, id: 'turbo' };
	expect(probe.engineBlocker({ ...whisper, whisperModel: 'turbo' }, [turbo])).toBeNull();
	expect(
		probe.engineBlocker(
			{ ...whisper, provider: 'whisper-translate', whisperModel: 'turbo', mode: 'translate' },
			[turbo]
		)
	).toBe('translatingModel');

	const demo: StartOptions = { ...DEFAULT_START_OPTIONS, provider: 'ondevice' };
	expect(probe.engineBlocker(demo, [])).toBe('checking');
	await probe.refreshLocalReadiness();
	expect(probe.engineBlocker(demo, [])).toBeNull();
});

it('falls back to the default microphone when a saved device disappears', async () => {
	options.update((value) => ({ ...value, provider: 'gemini', micDeviceName: 'Unplugged' }));
	const probe = createPreflightController(
		true,
		{ locked: () => false },
		{
			...api,
			listMicrophones: vi
				.fn()
				.mockResolvedValue([{ id: 'mic-1', name: 'Available', isDefault: true }]),
			listOutputs: vi.fn().mockResolvedValue([])
		}
	);
	await probe.refresh();
	expect(get(options).micDeviceName).toBeNull();
	expect(probe.microphones).toHaveLength(1);
});

it('keeps confirmed move mode when the native click-through command fails', async () => {
	const controller = createOverlayController({
		...api,
		showOverlay: vi.fn().mockResolvedValue(undefined),
		setOverlayClickThrough: vi.fn().mockRejectedValue(new Error('Window unavailable'))
	});
	await controller.toggleMoveOverlay();
	expect(controller.moveOverlay).toBe(false);
	expect(get(statusMessage)).not.toBe('');
});

it('sends the full appearance after edits and handles failed config writes', async () => {
	const setOverlayConfig = vi.fn().mockResolvedValue(undefined);
	const controller = createOverlayController({ ...api, setOverlayConfig }, pushAtOnce);
	controller.setFont(42);
	controller.setCaptionWidth(70);
	expect(setOverlayConfig).toHaveBeenLastCalledWith(
		expect.objectContaining({
			fontSize: get(overlayFontSize),
			captionWidth: get(overlayCaptionWidth),
			captionFace: expect.any(String),
			captionColour: expect.any(String),
			scrimColour: expect.any(String),
			scrimOpacity: expect.any(Number),
			interactive: false
		})
	);
	setOverlayConfig.mockRejectedValue(new Error('Window unavailable'));
	controller.setFont(44);
	await Promise.resolve();
	expect(get(statusMessage)).not.toBe('');
});
