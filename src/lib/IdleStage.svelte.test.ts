import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { render, waitFor } from '@testing-library/svelte';
import IdleStage from './IdleStage.svelte';
import LaunchNotes from './LaunchNotes.svelte';
import { operatorContextMap } from './operatorContext';
import { createOverlayController } from './overlayController.svelte';
import { options, recoveryEnabled, statusMessage } from './stores';
import { historyEnabled } from './history';
import { recoveryFailure } from './recovery';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { setLocale } from './i18n';
import type { PreflightController } from './preflightController.svelte';

// S4: the idle stage around the saved transcript — the pre-flight head above it and the
// launch notes below — as the page lays them out.

/** Just the pre-flight surface the checklist reads with the demo selected. */
const preflight = {
	localReadiness: { ready: true, engine: 'built-in-demo', state: 'ready', canPrepare: false },
	micVerified: false,
	systemVerified: false,
	micSignal: false,
	systemSignal: false,
	audioTesting: false,
	audioTestBusy: false,
	applicationReady: () => true
} as unknown as PreflightController;

beforeEach(() => {
	setLocale('en');
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'ondevice' });
	statusMessage.set('');
});
afterEach(() => {
	historyEnabled.set(false);
	recoveryEnabled.set(false);
	statusMessage.set('');
});

it('heads the idle stage with what to check, then the checklist', () => {
	const view = render(IdleStage, {
		props: { browserMode: false, locked: false, usesMic: true, usesSystem: false },
		context: operatorContextMap({ preflight, overlay: createOverlayController() })
	});
	expect(view.getByRole('heading', { level: 2, name: 'Ready when you are' })).toBeInTheDocument();
	expect(view.getByText('Overlay placement')).toBeInTheDocument();
	expect(view.getByText('Running cost')).toBeInTheDocument();
});

it('changes the heading when blocked, surfaces status at the top, and lists a language blocker', () => {
	statusMessage.set('Disk full');
	const view = render(IdleStage, {
		props: {
			browserMode: false,
			locked: false,
			usesMic: true,
			usesSystem: false,
			ready: false,
			languageError: 'Whisper translates into English only — choose English.',
			statusText: 'Disk full'
		},
		context: operatorContextMap({ preflight, overlay: createOverlayController() })
	});
	expect(view.getByRole('heading', { level: 2, name: 'Before you start' })).toBeInTheDocument();
	expect(view.getByText('Disk full')).toHaveAttribute('aria-hidden', 'true');
	expect(
		view.getByText('Whisper translates into English only — choose English.')
	).toBeInTheDocument();
});

// Start is disabled while system capture names no usable application; the audio row says why
// rather than leaving a greyed-out button under "Ready when you are".
it.each([
	[null, 'Choose an application under Where the audio comes from — Start needs one'],
	[{ pid: 4, createdAt: '1' }, 'Application unavailable — select it again']
])('asks for the application Start is waiting for (%o)', (process, reason) => {
	options.set({
		...DEFAULT_START_OPTIONS,
		provider: 'whisper',
		source: 'both',
		systemCapture: { kind: 'application', process }
	});
	const waiting = {
		...preflight,
		applicationCaptureSupported: true,
		applicationReady: () => false
	} as unknown as PreflightController;
	const view = render(IdleStage, {
		props: { browserMode: true, locked: false, usesMic: true, usesSystem: true },
		context: operatorContextMap({ preflight: waiting, overlay: createOverlayController() })
	});
	expect(view.getByText(reason)).toBeInTheDocument();
});

it('says nothing about the application before the first list has arrived', () => {
	options.set({
		...DEFAULT_START_OPTIONS,
		provider: 'whisper',
		source: 'both',
		systemCapture: { kind: 'application', process: null }
	});
	const loading = {
		...preflight,
		applicationCaptureSupported: null,
		applicationReady: () => false
	} as unknown as PreflightController;
	const view = render(IdleStage, {
		props: { browserMode: true, locked: false, usesMic: true, usesSystem: true },
		context: operatorContextMap({ preflight: loading, overlay: createOverlayController() })
	});
	expect(view.queryByText(/Choose an application/)).not.toBeInTheDocument();
});

describe('the launch notes', () => {
	it('say where the transcript is kept: memory, the recovery spool or history', async () => {
		const view = render(LaunchNotes);
		expect(view.getByText(/^Transcript is held in memory until you save it\./)).toBeInTheDocument();
		recoveryEnabled.set(true);
		await waitFor(() =>
			expect(
				view.getByText(/^Transcript is held in memory and spooled locally/)
			).toBeInTheDocument()
		);
		// Review U3: a recovery copy that keeps failing is not described as being kept.
		recoveryFailure.set({ id: 'error.recoveryWrite', detail: 'disk full' });
		await waitFor(() =>
			expect(view.getByText(/Its local recovery copy is failing\./)).toBeInTheDocument()
		);
		recoveryFailure.set('');
		historyEnabled.set(true);
		await waitFor(() =>
			expect(view.getByText(/^Transcript history is saved locally/)).toBeInTheDocument()
		);
	});

	// Review V3: the note sat unlabelled under the checklist, far from the button it is about.
	it('lead the rehearsal note with the button’s name, and describe the button with the rest', () => {
		options.set({ ...DEFAULT_START_OPTIONS, provider: 'gemini' });
		const view = render(LaunchNotes);
		const note = view.container.querySelector('.rehearse-hint')!;
		expect(note.textContent).toMatch(/^Rehearse · Plays a bundled sample recording/);
		// What Rehearse's `aria-describedby` reads: the sentence alone, not its name again.
		expect(document.getElementById('rehearse-hint')!.textContent).toMatch(/^Plays a bundled/);
	});
});
