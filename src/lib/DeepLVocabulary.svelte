<script lang="ts">
	import { onMount } from 'svelte';
	import { asStatus, describeError, type AppError } from './errors';
	import { locale, t } from './i18n';
	import { languageName } from './languages';
	import { options } from './stores';
	import { api, isTauri } from './tauri';
	import { secondCaptionLanguageOf } from './types';
	import type { DeepLVocabulary } from './types';
	import Field from './ui/Field.svelte';
	import Select from './ui/Select.svelte';
	import ToolButton from './ui/ToolButton.svelte';

	/** DeepL's own version of names and terms: a glossary and spoken terms that the operator
	 *  keeps in their DeepL account, chosen by name. A session names them by id, so nothing of
	 *  what is in them comes through the app. Part of the setup, so saved with it and in
	 *  profiles. */
	let {
		locked,
		ask
	}: {
		locked: boolean;
		/** Ask DeepL for the lists at once: the operator has just opened this. */
		ask: boolean;
	} = $props();
	const m = $derived($t.rail.deepl);

	/** What the account holds, once asked. The setup's own choice is offered before that. */
	let found = $state.raw<DeepLVocabulary | null>(null);
	let asking = $state(false);
	let error = $state.raw<string | AppError | null>(null);
	/** Choices that DeepL no longer lists, by name. */
	let gone = $state.raw<string[]>([]);

	const glossary = $derived($options.deeplGlossary ?? null);
	const spokenTerms = $derived($options.deeplSpokenTerms ?? null);
	const glossaries = $derived(found?.glossaries ?? (glossary ? [glossary] : []));
	const termLists = $derived(found?.spokenTerms ?? (spokenTerms ? [spokenTerms] : []));
	const empty = $derived(!!found && !glossaries.length && !termLists.length);
	// A glossary is applied only into the languages it has entries for.
	const without = $derived(
		glossary
			? [$options.targetLanguage, secondCaptionLanguageOf($options)]
					.filter((code) => code !== undefined)
					.filter((code) => !glossary.into.includes(code))
			: []
	);

	async function askDeepL() {
		if (asking || !isTauri()) return;
		asking = true;
		error = null;
		gone = [];
		try {
			const answer = await api.deeplVocabulary();
			found = answer;
			// The saved choice, as it is now: renamed, with other languages, or gone.
			const kept = answer.glossaries.find((g) => g.id === glossary?.id) ?? null;
			const keptTerms = answer.spokenTerms.find((s) => s.id === spokenTerms?.id) ?? null;
			gone = [
				glossary && !kept ? glossary.name : '',
				spokenTerms && !keptTerms ? spokenTerms.name : ''
			].filter(Boolean);
			if (glossary || spokenTerms)
				$options = { ...$options, deeplGlossary: kept, deeplSpokenTerms: keptTerms };
		} catch (e) {
			error = asStatus(e);
		} finally {
			asking = false;
		}
	}

	onMount(() => {
		if (ask && !locked) void askDeepL();
	});
</script>

<Field label={m.glossary}>
	<Select
		value={glossary?.id ?? ''}
		disabled={locked || asking}
		onchange={(e) => {
			const id = e.currentTarget.value;
			$options = { ...$options, deeplGlossary: glossaries.find((g) => g.id === id) ?? null };
		}}
	>
		<option value="">{m.none}</option>
		{#each glossaries as item (item.id)}<option value={item.id}>{item.name}</option>{/each}
	</Select>
</Field>
<Field label={m.spokenTerms}>
	<Select
		value={spokenTerms?.id ?? ''}
		disabled={locked || asking}
		onchange={(e) => {
			const id = e.currentTarget.value;
			$options = { ...$options, deeplSpokenTerms: termLists.find((s) => s.id === id) ?? null };
		}}
	>
		<option value="">{m.none}</option>
		{#each termLists as item (item.id)}<option value={item.id}>{item.name}</option>{/each}
	</Select>
</Field>
{#if glossary && without.length}
	<p class="hint warn">
		{m.notInto(glossary.name, without.map((code) => languageName(code, $locale)).join(', '))}
	</p>
{/if}
<!-- Never disabled while it asks, or the keyboard would lose its place. -->
<ToolButton size="sm" disabled={locked} onclick={askDeepL}>{m.refresh}</ToolButton>
<p class={['hint live-slot', gone.length && 'warn']} role="status">
	{#if asking}{m.asking}{:else if gone.length}{gone
			.map(m.gone)
			.join(' ')}{:else if empty}{m.empty}{/if}
</p>
{#if error}<p class="hint warn" role="alert">{describeError(error, $t)}</p>{/if}
<p class="hint">{m.hint}</p>

<style>
	.warn {
		color: var(--warn);
	}
</style>
