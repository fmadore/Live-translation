import { beforeEach, expect, it, vi } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import { get } from 'svelte/store';
import WhisperModels from './WhisperModels.svelte';
import WhisperActivity from './WhisperActivity.svelte';
import { options, whisperModels, statusMessage, applyStatus } from './stores';
import { DEFAULT_START_OPTIONS } from './startOptions';
import type { WhisperModelInfo } from './types';
import { setLocale } from './i18n';
import {
	noteWhisperProgress,
	whisperEngine,
	whisperPendingSeconds,
	whisperProgress
} from './whisperProgress';

const mocks = vi.hoisted(() => ({
	models: vi.fn(),
	download: vi.fn(),
	cancel: vi.fn(),
	remove: vi.fn(),
	discard: vi.fn()
}));
vi.mock('./tauri', () => ({
	api: {
		whisperModels: mocks.models,
		downloadWhisperModel: mocks.download,
		cancelWhisperDownload: mocks.cancel,
		removeWhisperModel: mocks.remove,
		discardWhisperPending: mocks.discard
	}
}));
const base: WhisperModelInfo = {
	id: 'base',
	bytes: 59707625,
	installed: false,
	downloading: false,
	downloadedBytes: 0,
	inUse: false
};

beforeEach(() => {
	vi.resetAllMocks();
	setLocale('en');
	options.set({ ...DEFAULT_START_OPTIONS });
	whisperModels.set([]);
	statusMessage.set('');
	applyStatus({ state: 'idle' });
	whisperProgress.set({});
	whisperEngine.set(undefined);
	mocks.models.mockResolvedValue([{ ...base }]);
});

it('says each model’s size, and leaves downloading one to the checklist', async () => {
	const view = render(WhisperModels, { locked: false, browserMode: false });
	const model = view.getByRole('combobox', { name: 'Model' });
	expect(model).toHaveValue('base');
	await waitFor(() => expect(model).toHaveTextContent(/Base — balanced \(57\sMB\)/));
	expect(view.queryByRole('button')).toBeNull();
	// The checklist says in amber that a model is missing; here it is only announced.
	const status = view.getByRole('status');
	expect(status).toHaveTextContent('Download a model before starting.');
	expect(status).toHaveClass('sr-only');
	expect(mocks.download).not.toHaveBeenCalled();
});

it('removes an installed model, except while it is in use or another downloads', async () => {
	mocks.models.mockResolvedValue([{ ...base, installed: true }]);
	const view = render(WhisperModels, { locked: false, browserMode: false });
	const remove = await waitFor(() => view.getByRole('button', { name: 'Remove model' }));
	expect(view.getByText('Model ready for offline transcription.')).not.toHaveClass('sr-only');
	whisperModels.set([{ ...base, installed: true, inUse: true }]);
	await waitFor(() => expect(remove).toBeDisabled());
	whisperModels.set([{ ...base, installed: true }]);
	await waitFor(() => expect(remove).toBeEnabled());
	await fireEvent.click(remove);
	expect(mocks.remove).toHaveBeenCalledWith('base');
});

it('prevents model changes in a running session and avoids native calls in a browser preview', async () => {
	whisperModels.set([{ ...base, installed: true }]);
	const view = render(WhisperModels, { locked: true, browserMode: true });
	expect(view.getByRole('button', { name: 'Remove model' })).toBeDisabled();
	expect(view.getByRole('combobox')).toBeDisabled();
	expect(mocks.models).not.toHaveBeenCalled();
	await view.rerender({ locked: false, browserMode: true });
	expect(view.getByRole('button', { name: 'Remove model' })).toBeDisabled();
});

it('requires a separate confirmation to discard pending audio and clears progress when finished', async () => {
	options.update((setup) => ({ ...setup, source: 'system' }));
	applyStatus({ state: 'running', origin: 'system' });
	const view = render(WhisperActivity);
	noteWhisperProgress({ origin: 'system', pendingMs: 30000, finalizing: true, reachedMs: 0 });
	await waitFor(() => expect(view.getByText(/Finishing the transcript.*30 s/)).toBeInTheDocument());
	// Shared with the quit prompt, which says how much closing would discard. The longer
	// source is what finishing waits for.
	noteWhisperProgress({ origin: 'microphone', pendingMs: 41500, finalizing: true, reachedMs: 0 });
	expect(get(whisperPendingSeconds)).toBe(42);
	await fireEvent.click(view.getByRole('button', { name: 'Discard remaining audio' }));
	expect(mocks.discard).not.toHaveBeenCalled();
	expect(view.getByRole('alert')).toHaveTextContent('transcript will be incomplete');
	await fireEvent.click(view.getByRole('button', { name: 'Cancel' }));
	expect(view.queryByRole('alert')).not.toBeInTheDocument();
	await fireEvent.click(view.getByRole('button', { name: 'Discard remaining audio' }));
	await fireEvent.click(view.getAllByRole('button', { name: 'Discard remaining audio' })[1]);
	expect(mocks.discard).toHaveBeenCalledOnce();
	applyStatus({ state: 'idle', origin: 'system' });
	await waitFor(() => expect(view.queryByText(/Finishing the transcript/)).not.toBeInTheDocument());
	expect(get(whisperPendingSeconds)).toBe(0);
	view.unmount();
});

// A recording is read ahead of the transcript, up to a full window, and says itself how far it
// has got: what is waiting is no news, until Stop has to wait for it.
it('says nothing of what is waiting when the page says not to', async () => {
	applyStatus({ state: 'running', origin: 'system' });
	const view = render(WhisperActivity, { backlog: false });
	noteWhisperProgress({ origin: 'system', pendingMs: 30000, finalizing: false, reachedMs: 0 });
	await tick();
	expect(view.queryByText(/Audio waiting/)).not.toBeInTheDocument();
	noteWhisperProgress({ origin: 'system', pendingMs: 30000, finalizing: true, reachedMs: 0 });
	await view.rerender({ backlog: true });
	expect(view.getByText(/Finishing the transcript.*30 s/)).toBeInTheDocument();
	view.unmount();
});

// One of two sources has ended — its device was unplugged, say — with audio left, and the other
// captions on. Discarding ends the run, the other source with it.
it('offers no Discard while another source runs on, and says what is finishing has left', async () => {
	applyStatus({ state: 'running', origin: 'microphone' });
	applyStatus({ state: 'running', origin: 'system' });
	const view = render(WhisperActivity);
	const discard = () => view.queryByRole('button', { name: 'Discard remaining audio' });
	noteWhisperProgress({ origin: 'microphone', pendingMs: 8000, finalizing: true, reachedMs: 0 });
	noteWhisperProgress({ origin: 'system', pendingMs: 12000, finalizing: false, reachedMs: 0 });
	await waitFor(() => expect(view.getByText(/Finishing the transcript.* 8 s/)).toBeInTheDocument());
	expect(discard()).not.toBeInTheDocument();

	// Stop: the other source finishes as well.
	noteWhisperProgress({ origin: 'system', pendingMs: 12000, finalizing: true, reachedMs: 0 });
	await waitFor(() => expect(discard()).toBeInTheDocument());
	expect(view.getByText(/Finishing the transcript.* 12 s/)).toBeInTheDocument();
	// The one that finishes first leaves the question about the other standing.
	await fireEvent.click(discard()!);
	applyStatus({ state: 'idle', origin: 'microphone' });
	await tick();
	expect(view.getByRole('alert')).toBeInTheDocument();
	noteWhisperProgress({ origin: 'microphone', pendingMs: 0, finalizing: false, reachedMs: 0 });
	await tick();
	expect(view.getByRole('alert')).toBeInTheDocument();
	view.unmount();
});

it('takes the finishing strip away once the source that ended has been transcribed', async () => {
	applyStatus({ state: 'running', origin: 'microphone' });
	applyStatus({ state: 'running', origin: 'system' });
	const view = render(WhisperActivity);
	noteWhisperProgress({ origin: 'system', pendingMs: 12000, finalizing: false, reachedMs: 0 });
	noteWhisperProgress({ origin: 'microphone', pendingMs: 8000, finalizing: true, reachedMs: 0 });
	await waitFor(() => expect(view.getByText(/Finishing the transcript.* 8 s/)).toBeInTheDocument());
	noteWhisperProgress({ origin: 'microphone', pendingMs: 0, finalizing: false, reachedMs: 0 });
	applyStatus({ state: 'error', origin: 'microphone' });
	await waitFor(() => expect(view.queryByText(/Finishing the transcript/)).not.toBeInTheDocument());
	expect(view.queryByRole('button')).not.toBeInTheDocument();
	view.unmount();
});

it('waits for a cloud source before it offers Discard, and takes the question back', async () => {
	applyStatus({ state: 'running', origin: 'microphone' });
	applyStatus({ state: 'running', origin: 'system' });
	const view = render(WhisperActivity);
	noteWhisperProgress({ origin: 'system', pendingMs: 30000, finalizing: true, reachedMs: 0 });
	await waitFor(() => expect(view.getByText(/Finishing the transcript.*30 s/)).toBeInTheDocument());
	expect(view.queryByRole('button')).not.toBeInTheDocument();
	applyStatus({ state: 'idle', origin: 'microphone' });
	await waitFor(() => expect(view.getByRole('button')).toBeInTheDocument());
	await fireEvent.click(view.getByRole('button', { name: 'Discard remaining audio' }));
	expect(view.getByRole('alert')).toBeInTheDocument();
	// The operator continues the microphone with another engine meanwhile.
	applyStatus({ state: 'connecting', origin: 'microphone' });
	await waitFor(() => expect(view.queryByRole('alert')).not.toBeInTheDocument());
	expect(view.queryByRole('button')).not.toBeInTheDocument();
	expect(mocks.discard).not.toHaveBeenCalled();
	view.unmount();
});

/** Counts what Narrator would hear: a live region is announced when its content changes. */
function watchLiveRegion(region: HTMLElement) {
	const observer = new MutationObserver(() => {});
	observer.observe(region, { childList: true, characterData: true, subtree: true });
	return () => {
		const changes = observer.takeRecords().length;
		observer.disconnect();
		return changes;
	};
}

// Review U2: the download is polled every 500 ms and its status said the percentage, so
// Narrator read "Downloading 41%", "42%"… for the whole download.
it('announces the download starting and the model ready, and never the percentage', async () => {
	const view = render(WhisperModels, { locked: false, browserMode: false });
	const status = view.getByRole('status');
	await waitFor(() => expect(status).toHaveTextContent('Download a model'));
	whisperModels.set([{ ...base, downloading: true, downloadedBytes: base.bytes / 4 }]);
	await waitFor(() => expect(status).toHaveTextContent(/^Downloading model…$/));

	const changes = watchLiveRegion(status);
	whisperModels.set([{ ...base, downloading: true, downloadedBytes: base.bytes / 2 }]);
	await tick();
	expect(changes()).toBe(0);

	whisperModels.set([{ ...base, installed: true }]);
	await waitFor(() => expect(status).toHaveTextContent('Model ready for offline transcription.'));
});

// Review U2: progress arrives about once a second and the backlog includes the window still
// being filled, so a status around the seconds spoke all session. The strip now appears only
// once Whisper is behind, and nothing on it is live.
it('shows the backlog only once Whisper falls behind, without announcing the count', async () => {
	applyStatus({ state: 'running', origin: 'system' });
	const view = render(WhisperActivity);
	const status = view.getByRole('status');
	const changes = watchLiveRegion(status);

	// A window filling while the one before it is transcribed: a session keeping up.
	noteWhisperProgress({ origin: 'system', pendingMs: 20000, finalizing: false, reachedMs: 0 });
	await waitFor(() => expect(get(whisperPendingSeconds)).toBe(20));
	expect(view.queryByText(/Audio waiting to be processed/)).not.toBeInTheDocument();

	noteWhisperProgress({ origin: 'system', pendingMs: 30000, finalizing: false, reachedMs: 0 });
	await waitFor(() =>
		expect(view.getByText('Audio waiting to be processed · 30 s')).toBeInTheDocument()
	);
	noteWhisperProgress({ origin: 'system', pendingMs: 31000, finalizing: false, reachedMs: 0 });
	await waitFor(() =>
		expect(view.getByText('Audio waiting to be processed · 31 s')).toBeInTheDocument()
	);
	expect(view.getByText(/Audio waiting/).closest('[role]')).toBeNull();
	expect(status.textContent).toBe('');
	expect(changes()).toBe(0);

	// Once shown it holds until the backlog is down to one window, rather than showing and
	// hiding, and moving the stage, as it hovers around the threshold.
	noteWhisperProgress({ origin: 'system', pendingMs: 20000, finalizing: false, reachedMs: 0 });
	await waitFor(() =>
		expect(view.getByText('Audio waiting to be processed · 20 s')).toBeInTheDocument()
	);
	noteWhisperProgress({ origin: 'system', pendingMs: 11000, finalizing: false, reachedMs: 0 });
	await waitFor(() =>
		expect(view.queryByText(/Audio waiting to be processed/)).not.toBeInTheDocument()
	);
	view.unmount();
});

it('announces finishing once and a confirmed discard once, not the seconds counting down', async () => {
	options.update((setup) => ({ ...setup, source: 'system' }));
	applyStatus({ state: 'running', origin: 'system' });
	const view = render(WhisperActivity);
	const status = view.getByRole('status');

	// Finishing is shown whatever the backlog, because Stop is waiting on it.
	noteWhisperProgress({ origin: 'system', pendingMs: 8000, finalizing: true, reachedMs: 0 });
	await waitFor(() => expect(status).toHaveTextContent('Finishing the transcript…'));
	expect(view.getByText('Finishing the transcript… · 8 s')).toBeInTheDocument();
	const changes = watchLiveRegion(status);
	for (const pendingMs of [7000, 6000, 5000]) {
		noteWhisperProgress({ origin: 'system', pendingMs, finalizing: true, reachedMs: 0 });
		await waitFor(() =>
			expect(view.getByText(`Finishing the transcript… · ${pendingMs / 1000} s`)).toBeTruthy()
		);
	}
	expect(changes()).toBe(0);
	expect(status).toHaveTextContent(/^Finishing the transcript…$/);

	await fireEvent.click(view.getByRole('button', { name: 'Discard remaining audio' }));
	await fireEvent.click(view.getAllByRole('button', { name: 'Discard remaining audio' })[1]);
	expect(mocks.discard).toHaveBeenCalledOnce();
	await waitFor(() => expect(status).toHaveTextContent('Discarding the remaining audio…'));

	// The session's own status says how it ended; this region falls silent.
	applyStatus({ state: 'idle', origin: 'system' });
	await waitFor(() => expect(status.textContent).toBe(''));
	view.unmount();
});

it.each(['base', 'cohere-nano'] as const)(
	'shows words as they are spoken with %s, unless told not to',
	async (whisperModel) => {
		options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', whisperModel });
		const view = render(WhisperModels, { locked: false, browserMode: false });
		const shown = view.getByRole('checkbox', { name: 'Show words as they are spoken' });
		expect(shown).toBeChecked();
		await fireEvent.click(shown);
		expect(get(options).whisperPreviews).toBe(false);
		expect(shown).not.toBeChecked();
	}
);

it('says where the latest session decoded, and why not on the graphics processor', async () => {
	const view = render(WhisperModels, { locked: false, browserMode: false });
	await waitFor(() => expect(mocks.models).toHaveBeenCalled());
	expect(view.queryByText(/Latest session/)).toBeNull();
	whisperEngine.set({ backend: 'vulkan', device: 'NVIDIA GeForce RTX 4060' });
	await waitFor(() =>
		expect(
			view.getByText('Latest session: graphics processor (NVIDIA GeForce RTX 4060).')
		).toBeTruthy()
	);
	whisperEngine.set({ backend: 'npu', device: 'Qualcomm Hexagon NPU' });
	await waitFor(() =>
		expect(view.getByText('Latest session: NPU (Qualcomm Hexagon NPU).')).toBeTruthy()
	);
	whisperEngine.set({
		backend: 'cpu',
		gpuFailure: 'ggml_vulkan: error ErrorDeviceLost at ggml-vulkan.cpp:2209'
	});
	await waitFor(() => expect(view.getByText('Latest session: processor.')).toBeTruthy());
	expect(view.getByText(/ErrorDeviceLost/)).toBeTruthy();
});

it('offers to download missing NPU files for an already-installed model on Snapdragon', async () => {
	mocks.models.mockResolvedValue([{ ...base, installed: true, npuMissingBytes: 180_836_450 }]);
	const view = render(WhisperModels, { locked: false, browserMode: false });
	const button = await view.findByRole('button', { name: 'Download NPU files (173\u00a0MB)' });
	await fireEvent.click(button);
	expect(mocks.download).toHaveBeenCalledWith('base');
});

it('hides the Download NPU files button while a download is already in progress', async () => {
	mocks.models.mockResolvedValue([
		{ ...base, installed: true, downloading: true, npuMissingBytes: 180_836_450 }
	]);
	const view = render(WhisperModels, { locked: false, browserMode: false });
	await waitFor(() => expect(mocks.models).toHaveBeenCalled());
	expect(view.queryByRole('button', { name: /Download NPU files/ })).toBeNull();
});

it('shows a graphics processor failure on the stage while the session runs', async () => {
	applyStatus({ state: 'running', origin: 'microphone' });
	const view = render(WhisperActivity);
	whisperEngine.set({ backend: 'cpu', gpuFailure: 'vk::Queue::submit: ErrorDeviceLost' });
	await waitFor(() => expect(view.getByText('vk::Queue::submit: ErrorDeviceLost')).toBeTruthy());
});

it('says what a Cohere model does, and hides the graphics switch it has no use for', async () => {
	options.set({ ...DEFAULT_START_OPTIONS, provider: 'whisper', whisperModel: 'cohere-nano' });
	mocks.models.mockResolvedValue([{ ...base }, { ...base, id: 'cohere-nano', bytes: 527797280 }]);
	const view = render(WhisperModels, { locked: false, browserMode: false });
	await waitFor(() => expect(mocks.models).toHaveBeenCalled());
	expect(view.getByRole('combobox', { name: 'Model' })).toHaveValue('cohere-nano');
	expect(view.getByText(/Cohere Transcribe 2 knows 14 languages/)).toBeInTheDocument();
	expect(view.queryByRole('checkbox', { name: 'Use the graphics processor' })).toBeNull();
});

it('keeps a Cohere model out of translation, and says why one still chosen cannot start', async () => {
	options.set({
		...DEFAULT_START_OPTIONS,
		provider: 'whisper-translate',
		whisperModel: 'cohere'
	});
	const view = render(WhisperModels, { locked: false, browserMode: false });
	await waitFor(() => expect(mocks.models).toHaveBeenCalled());
	const offered = view.getAllByRole('option').map((o) => o.getAttribute('value'));
	expect(offered).toEqual(['tiny', 'base', 'small', 'cohere']);
	expect(
		view.getByText(
			'Cohere 2B transcribes only and cannot translate. Choose Small for translation into English.'
		)
	).toBeInTheDocument();
});
