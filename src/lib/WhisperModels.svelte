<script lang="ts">
	import { onMount } from 'svelte';
	import ComputerTest from './ComputerTest.svelte';
	import { modelTest } from './computerTest';
	import { t } from './i18n';
	import { options, whisperModels } from './stores';
	import { whisperEngine as engine } from './whisperProgress';
	import {
		downloadWhisperModel,
		removeWhisperModel,
		watchWhisperModels,
		whisperDownloading as downloadingStore,
		whisperModelBusy
	} from './whisperDownload';
	import {
		WHISPER_MODELS,
		isCohereModel,
		whisperModelTranslates,
		type WhisperModelId
	} from './types';
	import Field from './ui/Field.svelte';
	import Preference from './ui/Preference.svelte';
	import Select from './ui/Select.svelte';
	import ToolButton from './ui/ToolButton.svelte';

	let { locked, browserMode }: { locked: boolean; browserMode: boolean } = $props();
	// Which model, and removing one. Downloading it is the pre-flight checklist's row, beside
	// this step whenever it shows: a second button here only asked twice.
	const busy = $derived($whisperModelBusy || $modelTest !== null);
	const selected = $derived($options.whisperModel ?? 'base');
	const model = $derived($whisperModels.find((m) => m.id === selected));
	const downloading = $derived($downloadingStore);
	const translating = $derived($options.provider === 'whisper-translate');
	const cohere = $derived(isCohereModel(selected));
	// Turbo and Cohere's models only transcribe, so translation does not offer them; one chosen
	// for subtitles stays chosen, and the note below says why translation cannot start with it.
	const offered = $derived(
		WHISPER_MODELS.filter((id) => !translating || whisperModelTranslates(id) || id === selected)
	);

	function optionText(id: WhisperModelId) {
		const known = $whisperModels.find((m) => m.id === id);
		return known
			? `${$t.whisper[id]} (${$t.whisper.sizeMb(Math.ceil(known.bytes / 1048576))})`
			: $t.whisper[id];
	}
	function remove() {
		if (locked || browserMode) return;
		void removeWhisperModel(selected);
	}
	function downloadNpu() {
		if (locked || browserMode) return;
		void downloadWhisperModel(selected);
	}
	// No native calls in a browser preview.
	onMount(() => (browserMode ? undefined : watchWhisperModels()));
</script>

<div class="models">
	<Field label={$t.whisper.model}>
		<Select
			value={selected}
			disabled={locked || busy || downloading}
			onchange={(e) =>
				($options = { ...$options, whisperModel: e.currentTarget.value as WhisperModelId })}
		>
			{#each offered as id (id)}
				<option value={id}>{optionText(id)}</option>
			{/each}
		</Select>
	</Field>
	<!-- Translation is where the small models fall short, so it is the one place to say so. -->
	<p class="hint">
		{translating
			? whisperModelTranslates(selected)
				? $t.whisper.translateHint
				: $t.whisper.cannotTranslate($t.whisper.names[selected])
			: selected === 'turbo'
				? $t.whisper.turboHint
				: cohere
					? $t.whisper.cohereHint
					: $t.whisper.hint}
	</p>
	<!-- A live region, so it says the model's state and nothing that ticks: the percentage is
	     the progress bar's, in the checklist. That a model is missing is on screen there too, in
	     amber beside its download, so here it is only announced. -->
	<p class={['hint', !model?.installed && !model?.downloading && 'sr-only']} role="status">
		{model?.downloading
			? $t.whisper.downloading
			: model?.installed
				? $t.whisper.ready
				: $t.whisper.missing}
	</p>
	{#if model?.installed}
		<div class="actions">
			<ToolButton
				disabled={locked || browserMode || busy || downloading || model.inUse}
				onclick={remove}
			>
				{$t.whisper.remove}
			</ToolButton>
			{#if model.npuMissingBytes && $options.whisperGpu !== false && !cohere}
				<ToolButton
					disabled={locked || browserMode || busy || downloading || model.inUse}
					onclick={downloadNpu}
				>
					{$t.whisper.downloadNpu(Math.ceil(model.npuMissingBytes / 1048576))}
				</ToolButton>
			{/if}
		</div>
	{/if}
	<Preference
		label={$t.whisper.previews}
		note={$t.whisper.previewsNote}
		checked={$options.whisperPreviews !== false}
		disabled={locked}
		onchange={(on) => ($options = { ...$options, whisperPreviews: on })}
	/>
	<!-- Cohere's helper decodes on the processor only, so the switch is Whisper's alone; it
	     keeps its setting for when a Whisper model is chosen again. -->
	{#if !cohere}
		<Preference
			label={$t.whisper.graphics}
			note={$t.whisper.graphicsNote}
			checked={$options.whisperGpu !== false}
			disabled={locked}
			onchange={(on) => ($options = { ...$options, whisperGpu: on })}
		/>
	{/if}
	{#if $engine}
		<p class="engine">
			{$engine.backend === 'cpu'
				? $t.whisper.engineProcessor
				: $engine.backend === 'npu'
					? $t.whisper.engineNpu($engine.device)
					: $t.whisper.engineGraphics($engine.device)}
		</p>
		{#if $engine.gpuFailure}
			<p class="engine">
				{$t.whisper.engineFallback} <span class="detail">{$engine.gpuFailure}</span>
			</p>
		{/if}
	{/if}
	{#if !browserMode}<ComputerTest {locked} />{/if}
</div>

<style>
	/* The same 8px rhythm as every other block in the rail: the select, the two notes under
	   it and the button each get their own line, rather than stacking flush. */
	.models {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-2);
		margin-top: var(--space-3);
	}
	.models > :global(.ui-field) {
		align-self: stretch;
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.engine {
		margin: 0;
		font-size: var(--type-small);
		color: var(--text-secondary);
	}
	.engine .detail {
		color: var(--text-muted);
		overflow-wrap: anywhere;
	}
</style>
