<script lang="ts">
	import { onMount, tick } from 'svelte';
	import ModalPrompt from './ModalPrompt.svelte';
	import SpokenLanguageSelect from './SpokenLanguageSelect.svelte';
	import Field from './ui/Field.svelte';
	import Preference from './ui/Preference.svelte';
	import Select from './ui/Select.svelte';
	import ToolButton from './ui/ToolButton.svelte';
	import { asStatus, describeError, type AppError } from './errors';
	import { exportFormat, leavesMarkersOut, savableFormat } from './exportFormat';
	import { t } from './i18n';
	import { proposedChoice, type RecordingChoice } from './recording';
	import type { RecordingController } from './recordingController.svelte';
	import { saveTranscriptDocument } from './saveDocument';
	import { formatElapsed } from './sessionClock.svelte';
	import { markers, options, transcript, transcriptDirty, whisperModels } from './stores';
	import { WHISPER_MODELS, whisperModelTranslates, type WhisperModelId } from './types';
	import {
		cancelWhisperDownload,
		downloadWhisperModel,
		watchWhisperModels,
		whisperDownloading,
		whisperModelBusy
	} from './whisperDownload';

	/** The file the operator chose, and how to transcribe it: which model, the language spoken in it
	 *  and whether to translate it. A model that is not here yet can be downloaded from here, so an
	 *  operator who captions through a cloud engine need not touch the setup. */
	let {
		recording,
		cpuUnsupported = ''
	}: {
		recording: RecordingController;
		/** Why no local model runs on this processor, or empty. */
		cpuUnsupported?: string;
	} = $props();

	const asked = $derived(recording.asked);
	const problem = $derived(asked && 'problem' in asked ? asked.problem : null);
	let choice = $state<RecordingChoice>(proposedChoice($options, $whisperModels));

	const model = $derived($whisperModels.find((m) => m.id === choice.model));
	const canTranslate = $derived(whisperModelTranslates(choice.model));
	const downloading = $derived($whisperDownloading || $whisperModelBusy);
	const onScreen = $derived($transcript.length > 0 || $markers.length > 0);
	/** What Save it first writes the transcript on screen in. */
	const saveFormat = $derived(savableFormat($exportFormat, $transcript, $markers.length));

	function modelText(id: WhisperModelId) {
		const known = $whisperModels.find((m) => m.id === id);
		return known && !known.installed
			? `${$t.whisper[id]} (${$t.whisper.sizeMb(Math.ceil(known.bytes / 1048576))})`
			: $t.whisper[id];
	}

	/** Why the save or the download that was asked for here failed. */
	let failure = $state<string | AppError>('');
	let saving = $state(false);
	async function save() {
		saving = true;
		failure = '';
		try {
			await saveTranscriptDocument(saveFormat);
		} catch (error) {
			failure = asStatus(error);
		} finally {
			saving = false;
		}
	}
	async function download(id: WhisperModelId) {
		failure = '';
		await downloadWhisperModel(id, (error) => (failure = error));
	}

	// One button for whichever step is next, so that focus stays on it from one to the other: as
	// the dialog opens, before the models are known, and through a download.
	let main = $state<HTMLButtonElement | null>(null);
	const missing = $derived(model && !model.installed ? model : null);
	const next = $derived.by(() => {
		if (problem) return $t.recording.another;
		if (missing && downloading) return $t.whisper.downloading;
		if (missing) {
			const megabytes = Math.ceil(missing.bytes / 1048576);
			return $t.whisper.downloadSized($t.whisper.names[missing.id], megabytes);
		}
		return $transcriptDirty ? $t.recording.startUnsaved : $t.recording.start;
	});
	const waiting = $derived(!problem && (!model || saving || (missing !== null && downloading)));
	function proceed() {
		if (waiting) return;
		if (problem) void chooseAnother();
		else if (missing) void download(missing.id);
		else void recording.start($state.snapshot(choice));
	}
	async function chooseAnother() {
		failure = '';
		await recording.choose();
		await tick();
		// The button in the file's box goes with it when the next one cannot be read.
		if (document.activeElement === document.body) main?.focus();
	}

	onMount(() => watchWhisperModels());
</script>

<ModalPrompt title={$t.recording.title} onDismiss={recording.cancel} initialFocus=".primary">
	{#if problem}
		<p class="error" role="alert">{describeError(problem, $t)}</p>
	{:else if cpuUnsupported}
		<p class="error" role="alert">{cpuUnsupported}</p>
	{:else if asked && 'recording' in asked}
		<p>{$t.recording.intro}</p>
		<div class="file">
			<p>
				<strong>{asked.recording.name}</strong>
				<span>
					{asked.recording.durationMs
						? formatElapsed(asked.recording.durationMs)
						: $t.recording.lengthUnknown}
				</span>
			</p>
			<ToolButton
				variant="ghost"
				size="sm"
				aria-busy={recording.choosing}
				onclick={() => void chooseAnother()}
			>
				{$t.recording.another}
			</ToolButton>
		</div>
		<Field label={$t.whisper.model}>
			<Select
				value={choice.model}
				disabled={downloading}
				onchange={(e) => {
					choice.model = e.currentTarget.value as WhisperModelId;
					failure = '';
				}}
			>
				{#each WHISPER_MODELS as id (id)}
					<option value={id}>{modelText(id)}</option>
				{/each}
			</Select>
		</Field>
		<p class="hint">{$t.recording.modelHint}</p>
		<Field label={$t.whisper.language}>
			<SpokenLanguageSelect
				provider="whisper"
				model={choice.model}
				value={choice.spokenLanguage}
				onchange={(code) => (choice.spokenLanguage = code)}
			/>
		</Field>
		{#if canTranslate}
			<Preference label={$t.recording.translate} bind:checked={choice.translate} />
		{/if}
		{#if onScreen}
			<p class={['note', $transcriptDirty && 'warn']} role="status">
				{$transcriptDirty ? $t.recording.unsaved : $t.recording.replaces}
			</p>
			{#if $transcriptDirty && leavesMarkersOut(saveFormat, $markers.length)}
				<p class="note">{$t.prompt.markersLeftOut}</p>
			{/if}
		{/if}
		{#if failure}
			<p class="error" role="alert">{describeError(failure, $t)}</p>
		{/if}
		{#if model?.downloading}
			<progress
				value={model.downloadedBytes}
				max={model.bytes}
				aria-label={$t.whisper.downloading}
				aria-valuetext="{Math.floor((model.downloadedBytes / model.bytes) * 100)}%"
			></progress>
		{/if}
	{/if}

	<div class="actions">
		{#if problem || !cpuUnsupported}
			<ToolButton
				bind:element={main}
				variant="primary"
				size="lg"
				aria-disabled={waiting || undefined}
				aria-busy={problem ? recording.choosing : waiting}
				onclick={proceed}
			>
				{next}
			</ToolButton>
		{/if}
		{#if !problem && missing && $whisperDownloading}
			<ToolButton variant="ghost" size="lg" onclick={() => void cancelWhisperDownload()}>
				{$t.whisper.cancel}
			</ToolButton>
		{:else if !problem && !cpuUnsupported && !missing && $transcriptDirty}
			<ToolButton size="lg" disabled={saving} aria-busy={saving} onclick={save}>
				{$t.recording.saveFirst}
			</ToolButton>
		{/if}
		<ToolButton variant="ghost" size="lg" onclick={recording.cancel}>
			{$t.history.cancel}
		</ToolButton>
	</div>
</ModalPrompt>

<style>
	/* The name can be any length, with nothing in it to break at. */
	.file {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-2) var(--space-3);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-2);
	}
	.file p {
		flex: 1 1 12em;
		min-width: 0;
		margin: 0;
	}
	.file strong {
		display: block;
		font-weight: 600;
		color: var(--text-bright);
		overflow-wrap: anywhere;
	}
	.file span {
		font-size: var(--type-small);
		font-variant-numeric: tabular-nums;
		color: var(--text-muted);
	}
	.note.warn {
		color: var(--warn-soft);
	}
	progress {
		width: 100%;
		accent-color: var(--accent);
	}
</style>
