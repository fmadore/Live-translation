import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import { get } from 'svelte/store';
import LiveRail from './LiveRail.svelte';
import { createOverlayController } from './overlayController.svelte';
import { api } from './tauri';
import { setLocale } from './i18n';
import { beginRun, options, secondOverlay } from './stores';
import { DEFAULT_START_OPTIONS } from './startOptions';
import type { StartOptions } from './types';
import type { SessionClock } from './sessionClock.svelte';
import { operatorContextMap } from './operatorContext';

const clock = {
	now: Date.now(),
	elapsedMs: 3_600_000,
	elapsed: '1:00:00'
} as unknown as SessionClock;

// What the page works out for a live run on both sources, an hour in (`billing.test.ts`).
const costs = { costUsd: 3.46, costTags: ['twoSources' as const] };

/** The rail of a run started with the saved setup and `extra`. */
function rail(extra: Partial<StartOptions> = {}, overlay = createOverlayController()) {
	beginRun({ ...get(options), ...extra });
	return render(LiveRail, {
		context: operatorContextMap({ overlay }),
		props: { clock, usesMic: true, usesSystem: true, ...costs }
	});
}

beforeEach(() => {
	setLocale('en');
	options.set({
		...DEFAULT_START_OPTIONS,
		mode: 'translate',
		provider: 'gemini',
		targetLanguage: 'fr',
		source: 'both'
	});
});
afterEach(() => options.set({ ...DEFAULT_START_OPTIONS }));

// Issue #249: Gemini Transcribe locks in the spoken language it was told, or reads as automatic.
it('says which spoken language a Gemini Transcribe run was told', () => {
	for (const [spokenLanguage, label] of [
		['fr', 'French'],
		['yo', 'Auto'],
		[null, 'Auto']
	] as const) {
		options.set({
			...DEFAULT_START_OPTIONS,
			mode: 'transcribe',
			provider: 'gemini-transcribe',
			spokenLanguage
		});
		const view = rail();
		expect(view.getByText(label)).toBeInTheDocument();
		view.unmount();
	}
});

it('shows the estimate, and what multiplies the rate', () => {
	const view = rail();
	expect(view.getByText('$3.46')).toBeInTheDocument();
	expect(view.getByText('×2 sources')).toBeInTheDocument();
	view.unmount();
});

// Review U11: `$3.46` in a French rail, beside a contrast figure written `4,5`.
it('writes the estimate the way the interface language writes money', async () => {
	const view = rail();
	setLocale('fr');
	// Testing Library folds the non-breaking space into a plain one; `formatUsd`'s own test
	// checks which space it is.
	await waitFor(() => expect(view.getByText('3,46 $')).toBeInTheDocument());
	view.unmount();
});

it('says a free engine is free, and nothing at all of it in a dictation', () => {
	options.set({
		...DEFAULT_START_OPTIONS,
		mode: 'transcribe',
		provider: 'whisper',
		source: 'both'
	});
	const running = rail();
	expect(running.getByText('Running cost').nextElementSibling).toHaveTextContent('Free');
	expect(running.container).not.toHaveTextContent('$');
	expect(running.queryByText('×2 sources')).toBeNull();
	running.unmount();

	const dictating = rail({ dictate: true, source: 'microphone' });
	expect(dictating.queryByText('Running cost')).toBeNull();
	expect(dictating.queryByText('Room reads')).toBeNull();
	expect(dictating.getByText('Spoken language').nextElementSibling).toHaveTextContent('Auto');
	dictating.unmount();
});

it('says of a recording only what it is read with', () => {
	// Whatever the setup says of sessions, which is a cloud engine here.
	const view = rail({
		provider: 'whisper',
		mode: 'transcribe',
		source: 'system',
		whisperModel: 'base',
		spokenLanguage: 'de',
		recording: { name: 'interview.mp3', durationMs: 60_000 }
	});
	const chip = (label: string) => view.getByText(label).nextElementSibling;
	expect(chip('Mode')).toHaveTextContent('Subtitles');
	expect(chip('Source')).toHaveTextContent('Recording');
	expect(chip('Spoken language')).toHaveTextContent('German');
	expect(chip('Engine')).toHaveTextContent('Whisper');
	// Nothing to listen for, nothing to pay, and no overlay that anyone reads it on.
	for (const absent of ['Audio arriving', 'Running cost', 'Room reads', 'Overlay'])
		expect(view.queryByText(absent)).toBeNull();
	expect(view.container).not.toHaveTextContent('Stop the session to change');
	expect(view.queryByRole('button')).toBeNull();
	view.unmount();
});

it('names the overlay’s button by the words on it', () => {
	const view = rail();
	expect(view.getByRole('button', { name: 'Hide overlay' })).toHaveTextContent('Hide overlay');
	view.unmount();
});

// Review D21: the name already flips between moving and finishing, so a pressed state on top of
// it was read as "Done moving the overlay, toggle button, pressed".
it('names the move button by what a press does, without a pressed state', async () => {
	const overlay = createOverlayController({
		...api,
		showOverlay: vi.fn().mockResolvedValue(undefined),
		setOverlayClickThrough: vi.fn().mockResolvedValue(undefined),
		setOverlayConfig: vi.fn().mockResolvedValue(undefined)
	});
	const view = render(LiveRail, {
		props: { clock, usesMic: true, usesSystem: true, ...costs },
		context: operatorContextMap({ overlay })
	});
	const move = view.getByRole('button', { name: 'Move overlay' });
	expect(move).not.toHaveAttribute('aria-pressed');
	await fireEvent.click(move);
	const done = await waitFor(() => view.getByRole('button', { name: 'Done moving the overlay' }));
	expect(done).not.toHaveAttribute('aria-pressed');
	view.unmount();
});

it('moves the second overlay from here too, once there is one', async () => {
	const without = rail();
	expect(without.queryByRole('button', { name: 'Move second overlay' })).toBeNull();
	without.unmount();
	secondOverlay.set(true);
	const overlay = createOverlayController();
	const fit = { fontSize: 20, rows: 3, squeezed: true, originalHidden: false, room: true };
	overlay.applyState({ second: true, fit });
	const view = rail({}, overlay);
	expect(view.getByRole('button', { name: 'Move second overlay' })).toBeInTheDocument();
	expect(view.container.querySelector('.fit-notice')).toHaveTextContent(/^Second overlay/);
	view.unmount();
	secondOverlay.set(false);
});
