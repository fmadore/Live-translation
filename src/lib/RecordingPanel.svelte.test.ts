import { beforeEach, expect, it, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/svelte';
import RecordingPanel from './RecordingPanel.svelte';
import { setLocale } from './i18n';
import { createRecordingController } from './recordingController.svelte';
import {
	applyStatus,
	beginSession,
	clearTranscript,
	pauseRequested,
	pushCaption,
	statusMessage
} from './stores';
import type { Recording, StartOptions } from './types';

let chosen: Recording;
vi.mock('./tauri', () => ({
	isTauri: () => true,
	api: { chooseRecording: vi.fn(async () => chosen) }
}));

/** The panel of a recording that has just begun to be transcribed. */
async function begin(durationMs: number | null = 2_710_000) {
	chosen = { name: 'interview.mp3', durationMs };
	const recording = createRecordingController({
		launch: async (options: StartOptions) => beginSession(options)
	});
	await recording.choose();
	await recording.start({ model: 'base', spokenLanguage: null, translate: false });
	render(RecordingPanel, { recording });
	applyStatus({ state: 'running', origin: 'system' });
	return recording;
}

const reached = (reachedMs: number) => ({
	origin: 'system' as const,
	pendingMs: 28_000,
	finalizing: false,
	reachedMs
});
const over = () => applyStatus({ state: 'idle', origin: 'system' });

beforeEach(() => {
	setLocale('en');
	clearTranscript();
	statusMessage.set('');
});

it('shows how far it has got and, once it can tell, how long the rest takes', async () => {
	vi.useFakeTimers({ toFake: ['Date'] });
	try {
		const recording = await begin();
		const bar = screen.getByRole('progressbar', { name: 'Transcribing' });
		// While the model loads there is no saying how far it is.
		expect(bar).not.toHaveAttribute('value');
		for (let i = 1; i <= 6; i++) {
			recording.noteProgress(reached(i * 60_000));
			vi.advanceTimersByTime(5000);
		}
		await waitFor(() =>
			expect(screen.getByText(/^06:00 of 45:10/)).toHaveTextContent(
				'06:00 of 45:10 · about 3 min left'
			)
		);
		expect(bar).toHaveAttribute('value', '360000');
		expect(bar).toHaveAttribute('aria-valuetext', '06:00 of 45:10');

		// Paused, the rest takes as long as the operator likes.
		pauseRequested.set(true);
		applyStatus({ state: 'paused', origin: 'system' });
		await waitFor(() => expect(screen.getByText(/^06:00 of 45:10/)).not.toHaveTextContent('left'));
	} finally {
		vi.useRealTimers();
	}
});

it('says only how far it has got in a file that does not give its length', async () => {
	const recording = await begin(null);
	recording.noteProgress(reached(75_000));
	await waitFor(() => expect(screen.getByText('01:15')).toBeInTheDocument());
	expect(screen.getByRole('progressbar')).not.toHaveAttribute('value');
});

it('says that nobody was heard in it', async () => {
	await begin();
	over();
	await waitFor(() =>
		expect(screen.getByRole('status')).toHaveTextContent('No speech was found in it.')
	);
});

const said = {
	turnId: 1,
	origin: 'system',
	lane: 0,
	text: 'Thank you.',
	sourceText: '',
	final: true,
	startMs: 0,
	endMs: 2000
} as const;

// A file that could not be saved meanwhile, say.
it('says that it came to its end, whatever else the status line says', async () => {
	const recording = await begin();
	pushCaption(said);
	recording.noteProgress(reached(2_710_000));
	statusMessage.set('Could not save the file');
	over();
	await waitFor(() =>
		expect(screen.getByRole('status')).toHaveTextContent('Transcribed to the end.')
	);
});

it('says where it broke off', async () => {
	const recording = await begin();
	pushCaption(said);
	recording.noteProgress(reached(125_000));
	applyStatus({ state: 'error', origin: 'system', message: { id: 'error.recordingRead' } });
	await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent('02:05'));
	expect(screen.queryByText('Transcribed to the end.')).toBeNull();
});
