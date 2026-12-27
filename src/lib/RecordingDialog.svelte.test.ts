import { beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { get } from 'svelte/store';
import RecordingDialog from './RecordingDialog.svelte';
import { exportFormat } from './exportFormat';
import { setLocale } from './i18n';
import { createRecordingController } from './recordingController.svelte';
import { DEFAULT_START_OPTIONS } from './startOptions';
import {
	clearTranscript,
	options,
	restoreTranscript,
	transcriptDirty,
	whisperModels
} from './stores';
import type { Recording, WhisperModelId, WhisperModelInfo } from './types';

let models: WhisperModelInfo[] = [];
let chosen: Recording | null | Error = null;

vi.mock('./tauri', () => ({
	isTauri: () => true,
	api: {
		chooseRecording: vi.fn(async () => {
			if (chosen instanceof Error) throw { id: chosen.message };
			return chosen;
		}),
		whisperModels: vi.fn(async () => models),
		downloadWhisperModel: vi.fn(async (id: WhisperModelId) => {
			models = models.map((m) => (m.id === id ? { ...m, installed: true } : m));
		}),
		cancelWhisperDownload: vi.fn(async () => {}),
		saveTranscript: vi.fn(async () => '/home/operator/captions.md')
	}
}));
const { api } = await import('./tauri');

const model = (id: WhisperModelId, installed: boolean) =>
	({
		id,
		bytes: 57 * 1048576,
		downloadedBytes: 0,
		installed,
		downloading: false
	}) as WhisperModelInfo;

const launch = vi.fn().mockResolvedValue(undefined);

/** The dialog as it opens once the operator has chosen a file. */
async function open(answer: Recording | Error = { name: 'interview.mp3', durationMs: 2_710_000 }) {
	chosen = answer;
	whisperModels.set(models);
	const recording = createRecordingController({ launch });
	await recording.choose();
	return { recording, view: render(RecordingDialog, { recording }) };
}

const button = (name: string | RegExp) => screen.getByRole('button', { name });

beforeEach(() => {
	setLocale('en');
	clearTranscript();
	launch.mockClear();
	vi.mocked(api.downloadWhisperModel).mockClear();
	vi.mocked(api.chooseRecording).mockClear();
	vi.mocked(api.saveTranscript).mockClear();
	exportFormat.set('markdown');
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'gemini', mode: 'translate' });
	models = [model('tiny', false), model('base', true), model('small', false)];
});

describe('the recording dialog', () => {
	it('names the file with its length, and starts it with the model and language chosen', async () => {
		const { recording } = await open();
		expect(screen.getByRole('dialog', { name: 'Transcribe a recording' })).toBeInTheDocument();
		expect(screen.getByText('interview.mp3')).toBeInTheDocument();
		expect(screen.getByText('45:10')).toBeInTheDocument();
		expect(button('Transcribe')).toHaveFocus();
		// Nothing on screen to make way for it.
		expect(screen.queryByRole('status')).toBeNull();

		await fireEvent.change(screen.getByRole('combobox', { name: 'Spoken language' }), {
			target: { value: 'fr' }
		});
		await fireEvent.click(screen.getByRole('checkbox', { name: 'Translate into English' }));
		await fireEvent.click(button('Transcribe'));
		expect(launch).toHaveBeenCalledExactlyOnceWith(
			expect.objectContaining({
				provider: 'whisper-translate',
				whisperModel: 'base',
				spokenLanguage: 'fr',
				recording: { name: 'interview.mp3', durationMs: 2_710_000 }
			})
		);
		expect(recording.asked).toBeNull();
		expect(recording.current?.name).toBe('interview.mp3');
	});

	it('has the main button in focus from the start, before the models are known', async () => {
		const known = models;
		models = [];
		const { recording } = await open();
		const main = button('Transcribe');
		expect(main).toHaveFocus();
		expect(main).toHaveAttribute('aria-busy', 'true');
		await fireEvent.click(main);
		expect(recording.asked).not.toBeNull();

		whisperModels.set(known);
		await waitFor(() => expect(main).not.toHaveAttribute('aria-disabled'));
		expect(main).toHaveAttribute('aria-busy', 'false');
		expect(main).toHaveFocus();
		await fireEvent.click(main);
		expect(launch).toHaveBeenCalledOnce();
	});

	it('downloads the model it needs, then offers to start', async () => {
		await open();
		const main = button('Transcribe');
		const picker = screen.getByRole('combobox', { name: 'Model' });
		await fireEvent.change(picker, { target: { value: 'small' } });
		expect(screen.queryByRole('button', { name: 'Transcribe' })).toBeNull();
		await fireEvent.click(button(/^Download Small \(57/));
		expect(api.downloadWhisperModel).toHaveBeenCalledExactlyOnceWith('small');
		await waitFor(() => expect(button('Transcribe')).not.toHaveAttribute('aria-disabled'));
		expect(button('Transcribe')).toBe(main);
	});

	it('says why a download failed, where the operator is looking', async () => {
		await open();
		const picker = screen.getByRole('combobox', { name: 'Model' });
		await fireEvent.change(picker, { target: { value: 'small' } });
		vi.mocked(api.downloadWhisperModel).mockRejectedValueOnce({ id: 'error.whisperNoSpace' });
		await fireEvent.click(button(/^Download Small/));
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent('free disk space'));
		// It was about that model.
		await fireEvent.change(picker, { target: { value: 'tiny' } });
		expect(screen.queryByRole('alert')).toBeNull();

		// Not when the operator ended it.
		let fail = (_: unknown) => {};
		const ending = new Promise<void>((_, reject) => (fail = reject));
		vi.mocked(api.downloadWhisperModel).mockReturnValueOnce(ending);
		models = models.map((m) => ({ ...m, downloading: m.id === 'tiny' }));
		await fireEvent.click(button(/^Download Tiny/));
		await fireEvent.click(await screen.findByRole('button', { name: 'Cancel download' }));
		models = models.map((m) => ({ ...m, downloading: false }));
		fail({ id: 'error.whisperModel', detail: 'Model download cancelled' });
		await waitFor(() => expect(button(/^Download Tiny/)).not.toHaveAttribute('aria-disabled'));
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('saves a transcript without times as something other than subtitles', async () => {
		exportFormat.set('srt');
		restoreTranscript([{ id: 1, text: 'No times.', sourceText: '', origin: 'microphone' }]);
		await open();
		await fireEvent.click(button('Save it first…'));
		await waitFor(() => expect(get(transcriptDirty)).toBe(false));
		expect(api.saveTranscript).toHaveBeenCalledExactlyOnceWith(
			expect.stringContaining('No times.'),
			expect.stringMatching(/\.md$/)
		);
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('says when saving it first would leave its markers out', async () => {
		const spoken = { id: 1, text: 'Welcome.', sourceText: '', origin: 'microphone' } as const;
		restoreTranscript(
			[{ ...spoken, startMs: 0, endMs: 900 }],
			[{ id: 2, atMs: 1000, label: 'Second speaker' }]
		);
		await open();
		expect(screen.queryByText(/without your markers/)).toBeNull();
		exportFormat.set('srt');
		expect(await screen.findByText(/saved as SRT, without your markers/)).toBeInTheDocument();
		await fireEvent.click(button('Save it first…'));
		await waitFor(() => expect(get(transcriptDirty)).toBe(false));
		expect(screen.queryByText(/without your markers/)).toBeNull();
	});

	it('warns of a transcript that was never saved, and saves it', async () => {
		restoreTranscript([
			{ id: 1, text: 'What was said before.', sourceText: '', origin: 'microphone' }
		]);
		await open();
		expect(screen.getByRole('status')).toHaveTextContent('has not been saved');
		expect(button('Transcribe without saving it')).toBeInTheDocument();

		await fireEvent.click(button('Save it first…'));
		await waitFor(() => expect(get(transcriptDirty)).toBe(false));
		expect(screen.getByRole('status')).toHaveTextContent('takes the place of the one on screen');
		expect(button('Transcribe')).toBeInTheDocument();
	});

	it('says why a file cannot be read, and asks for another', async () => {
		const { recording } = await open(new Error('error.recordingSilent'));
		expect(screen.getByRole('alert')).toHaveTextContent('This file has no sound');
		expect(screen.queryByRole('button', { name: 'Transcribe' })).toBeNull();

		chosen = { name: 'talk.wav', durationMs: null };
		await fireEvent.click(button('Choose another file…'));
		await waitFor(() => expect(screen.getByText('talk.wav')).toBeInTheDocument());
		expect(screen.getByText('Length unknown')).toBeInTheDocument();
		expect(screen.queryByRole('alert')).toBeNull();
		expect(button('Transcribe')).toHaveFocus();

		// Cancelled, the file it was about stays.
		chosen = null;
		await fireEvent.click(button('Choose another file…'));
		await waitFor(() => expect(recording.choosing).toBe(false));
		expect(screen.getByText('talk.wav')).toBeInTheDocument();

		// The button pressed goes with its file when the next cannot be read either.
		chosen = new Error('error.recordingSilent');
		button('Choose another file…').focus();
		await fireEvent.click(button('Choose another file…'));
		await waitFor(() => expect(screen.getByRole('alert')).toBeInTheDocument());
		await waitFor(() => expect(button('Choose another file…')).toHaveFocus());
		await fireEvent.click(button('Cancel'));
		expect(recording.asked).toBeNull();
		expect(launch).not.toHaveBeenCalled();
	});

	it('offers nothing on a processor that runs no local model', async () => {
		chosen = { name: 'talk.wav', durationMs: null };
		const recording = createRecordingController({ launch });
		await recording.choose();
		render(RecordingDialog, { recording, cpuUnsupported: 'This processor lacks AVX2.' });
		expect(screen.getByRole('alert')).toHaveTextContent('AVX2');
		expect(screen.getAllByRole('button')).toEqual([button('Cancel')]);
	});
});
