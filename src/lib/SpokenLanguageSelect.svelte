<script lang="ts">
	import Select from './ui/Select.svelte';
	import { locale, t } from './i18n';
	import { displayNames } from './languages';
	import { spokenLanguageFor, spokenLanguagesOf } from './providers';
	import type { Provider, WhisperModelId } from './types';
	import whisperLanguages from './whisperLanguages.json';

	/** The language an engine is told to expect, or automatic detection: Whisper's list, or the part
	 *  of it the engine or its model knows. */
	let {
		provider,
		model,
		value,
		disabled = false,
		onchange
	}: {
		provider: Provider;
		model?: WhisperModelId | null;
		value: string | null | undefined;
		disabled?: boolean;
		onchange: (code: string | null) => void;
	} = $props();

	const choices = $derived.by(() => {
		const names = displayNames($locale, 'none');
		const offered = spokenLanguagesOf(provider, model) ?? [];
		return whisperLanguages
			.filter((l) => offered.includes(l.code))
			.map((l) => ({ code: l.code, name: names?.of(l.code) || l.name }))
			.sort((a, b) => a.name.localeCompare(b.name, $locale));
	});
</script>

<Select
	value={spokenLanguageFor(provider, value, model) ?? ''}
	{disabled}
	onchange={(e) => onchange(e.currentTarget.value || null)}
>
	<option value="">{$t.whisper.auto}</option>
	{#each choices as language (language.code)}
		<option value={language.code}>{language.name}</option>
	{/each}
</Select>
