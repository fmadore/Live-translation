<script lang="ts">
	import { t } from './i18n';
	import { options } from './stores';
	import {
		addGlossaryTerm,
		decodeListFile,
		glossaryEngineLimit,
		glossaryEntries,
		glossaryText,
		importGlossaryTerms,
		MAX_GLOSSARY_TERM_LENGTH,
		MAX_GLOSSARY_TERMS,
		removeGlossaryTerm,
		type GlossaryProblem
	} from './glossary';
	import { engineName, isLocalWhisper } from './providers';
	import { api } from './tauri';
	import { isCohereModel } from './types';
	import ChipList from './ChipList.svelte';
	import ConfirmButton from './ui/ConfirmButton.svelte';
	import ToolButton from './ui/ToolButton.svelte';

	/** The engine's names and terms: shown, added one at a time or many at once (pasted lines or
	 *  a text or CSV file), exported, cleared and removed. Part of the setup, so saved with it
	 *  and in profiles, and sent once at Start: nothing changes mid-session. */
	let { locked }: { locked: boolean } = $props();
	const m = $derived($t.rail.glossary);
	const glossary = $derived($options.glossary ?? []);
	const engine = $derived(engineName($t, $options.provider, $options.whisperModel));
	// Cohere takes no prompt: the list stays in the setup, for the engines that read it.
	const ignored = $derived(
		isLocalWhisper($options.provider) && isCohereModel($options.whisperModel ?? 'base')
	);
	// Voxtral, OpenAI and Qwen are sent the first 100 entries; said once the list is longer.
	const limit = $derived(glossaryEngineLimit($options.provider));
	const cut = $derived(limit !== null && glossary.length > limit);

	/** A list of a thousand short terms is a few tens of kilobytes; anything far larger is not
	 *  a list of names. */
	const MAX_FILE_BYTES = 1024 * 1024;

	let list = $state<ChipList<Exclude<GlossaryProblem, 'blank'>>>();
	let picker = $state<HTMLInputElement>();
	let confirmingClear = $state(false);
	let failure = $state('');

	function describe(kind: Exclude<GlossaryProblem, 'blank'>, term: string): string {
		const text = m.problem;
		if (kind === 'length') return text.length(MAX_GLOSSARY_TERM_LENGTH);
		if (kind === 'full') return text.full(MAX_GLOSSARY_TERMS);
		return text.duplicate(term);
	}

	function save(terms: string[]) {
		$options = { ...$options, glossary: terms };
	}

	/** Add every entry of `entries` and say what came of it. */
	function addAll(entries: string[]) {
		const result = importGlossaryTerms(glossary, entries);
		save(result.list);
		failure = '';
		list?.replaced(m.imported(result.added, result.duplicate, result.length, result.full));
	}

	async function importFile(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		// The same file chosen again is a new choice.
		input.value = '';
		if (!file || locked) return;
		try {
			if (file.size > MAX_FILE_BYTES) throw new Error('too large');
			// Excel saves in the system's legacy code page unless told otherwise.
			const text = decodeListFile(new Uint8Array(await file.arrayBuffer()));
			addAll(glossaryEntries(text, /\.csv$/i.test(file.name)));
		} catch {
			failure = m.importFailed;
		}
	}

	async function exportList() {
		failure = '';
		try {
			const path = await api.saveTranscript(glossaryText(glossary), m.exportName);
			if (path) list?.replaced(m.exported(path));
		} catch {
			failure = m.exportFailed;
		}
	}

	function clear() {
		confirmingClear = false;
		save([]);
		failure = '';
		list?.replaced(m.cleared);
	}
</script>

<div class="glossary">
	<ChipList
		bind:this={list}
		items={glossary}
		labels={m}
		add={(items, input) => {
			const result = addGlossaryTerm(items, input);
			return 'problem' in result ? result : { list: result.list, item: result.term };
		}}
		remove={removeGlossaryTerm}
		{save}
		{describe}
		{locked}
		search={{ from: 30, label: m.search, noMatch: m.noMatch }}
		paste={(text) => addAll(glossaryEntries(text))}
	>
		{#snippet notes()}
			{#if ignored}
				<p class="note">{m.cohereIgnores}</p>
			{:else}
				<p class="note">{m.hint(engine)}</p>
				<!-- Whisper reads the list as a prompt of about 220 tokens, so a long list is cut. -->
				{#if isLocalWhisper($options.provider)}<p class="note">{m.whisperLimit}</p>{/if}
				{#if cut && limit !== null}<p class="note">{m.engineLimit(engine, limit)}</p>{/if}
			{/if}
			{#if glossary.length}<p class="note">{m.count(glossary.length, MAX_GLOSSARY_TERMS)}</p>{/if}
		{/snippet}
		{#snippet footer()}
			<p class="note">{m.importHint}</p>
			<div class="actions">
				<input
					bind:this={picker}
					class="sr-only"
					type="file"
					accept=".txt,.csv,text/plain,text/csv"
					tabindex="-1"
					aria-hidden="true"
					disabled={locked}
					onchange={(event) => void importFile(event)}
				/>
				<ToolButton variant="ghost" disabled={locked} onclick={() => picker?.click()}>
					{m.importFile}
				</ToolButton>
				<ToolButton variant="ghost" disabled={!glossary.length} onclick={() => void exportList()}>
					{m.exportFile}
				</ToolButton>
				<ConfirmButton
					variant="danger"
					confirming={confirmingClear}
					label={m.clear}
					confirmLabel={m.clearConfirm(glossary.length)}
					cancelLabel={m.cancel}
					disabled={locked || !glossary.length}
					onask={() => (confirmingClear = true)}
					onconfirm={clear}
					oncancel={() => (confirmingClear = false)}
				/>
			</div>
			{#if failure}<p class="problem" role="alert">{failure}</p>{/if}
		{/snippet}
	</ChipList>
</div>

<style>
	.glossary {
		min-width: 0;
		margin-top: var(--space-2);
		font-size: var(--type-small);
		color: var(--text-secondary);
	}
	.note {
		margin: 0;
		line-height: var(--leading-body);
		color: var(--text-muted);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.problem {
		margin: 0;
		line-height: var(--leading-body);
		color: var(--danger-soft);
	}
</style>
