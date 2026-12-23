import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render, waitFor } from '@testing-library/svelte';
import LiveRail from './LiveRail.svelte';
import { createOverlayController } from './overlayController.svelte';
import { api } from './tauri';
import { setLocale } from './i18n';
import { options } from './stores';
import { DEFAULT_START_OPTIONS } from './startOptions';
import type { SessionClock } from './sessionClock.svelte';
import { operatorContextMap } from './operatorContext';

const clock = {
	now: Date.now(),
	elapsedMs: 3_600_000,
	elapsed: '1:00:00'
} as unknown as SessionClock;

// What the page works out for a live run on both sources, an hour in (`billing.test.ts`).
const costs = { costUsd: 3.46, costTags: ['twoSources' as const] };

function rail(dictating = false) {
	return render(LiveRail, {
		context: operatorContextMap({ overlay: createOverlayController() }),
		props: {
			clock,
			rehearsing: false,
			dictating,
			usesMic: true,
			usesSystem: !dictating,
			...costs
		}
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

	const dictating = rail(true);
	expect(dictating.queryByText('Running cost')).toBeNull();
	expect(dictating.queryByText('Room reads')).toBeNull();
	expect(dictating.getByText('Spoken language').nextElementSibling).toHaveTextContent('Auto');
	dictating.unmount();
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
		props: { clock, rehearsing: false, usesMic: true, usesSystem: true, ...costs },
		context: operatorContextMap({ overlay })
	});
	const move = view.getByRole('button', { name: 'Move overlay' });
	expect(move).not.toHaveAttribute('aria-pressed');
	await fireEvent.click(move);
	const done = await waitFor(() => view.getByRole('button', { name: 'Done moving the overlay' }));
	expect(done).not.toHaveAttribute('aria-pressed');
	view.unmount();
});
