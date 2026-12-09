<script lang="ts">
	import { t } from './i18n';
	import { options } from './stores';
	import {
		addGlossaryTerm,
		MAX_GLOSSARY_TERM_LENGTH,
		MAX_GLOSSARY_TERMS,
		removeGlossaryTerm,
		type GlossaryProblem
	} from './glossary';
	import { engineName, isLocalWhisper } from './providers';
	import { isCohereModel } from './types';
	import ChipList from './ChipList.svelte';

	/** The engine's names and terms: shown, added one at a time and removed. Part of the setup,
	 *  so saved with it and in profiles, and sent once at Start: nothing changes mid-session. */
	let { locked }: { locked: boolean } = $props();
	const m = $derived($t.rail.glossary);
	const glossary = $derived($options.glossary ?? []);
	const engine = $derived(engineName($t, $options.provider, $options.whisperModel));
	// Cohere takes no prompt: the list stays in the setup, for the engines that read it.
	const ignored = $derived(
		isLocalWhisper($options.provider) && isCohereModel($options.whisperModel ?? 'base')
	);

	function describe(kind: Exclude<GlossaryProblem, 'blank'>, term: string): string {
		const text = m.problem;
		if (kind === 'length') return text.length(MAX_GLOSSARY_TERM_LENGTH);
		if (kind === 'full') return text.full(MAX_GLOSSARY_TERMS);
		return text.duplicate(term);
	}
</script>

<div class="glossary">
	<ChipList
		items={glossary}
		labels={m}
		add={(items, input) => {
			const result = addGlossaryTerm(items, input);
			return 'problem' in result ? result : { list: result.list, item: result.term };
		}}
		remove={removeGlossaryTerm}
		save={(list) => ($options = { ...$options, glossary: list })}
		{describe}
		{locked}
	>
		{#snippet notes()}
			{#if ignored}
				<p class="note">{m.cohereIgnores}</p>
			{:else}
				<p class="note">{m.hint(engine)}</p>
				<!-- Whisper reads the list as a prompt of about 220 tokens, so a long list is cut. -->
				{#if isLocalWhisper($options.provider)}<p class="note">{m.whisperLimit}</p>{/if}
			{/if}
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
</style>
