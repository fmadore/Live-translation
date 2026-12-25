<script lang="ts">
	import SecondOverlayControls from './SecondOverlayControls.svelte';
	import Field from './ui/Field.svelte';
	import Preference from './ui/Preference.svelte';
	import Select from './ui/Select.svelte';
	import { locale, t } from './i18n';
	import { languageName } from './languages';
	import { overlayContext } from './operatorContext';
	import type { SecondLanguages } from './preferences';
	import { options, secondOverlay, secondOverlayLanguages } from './stores';
	import { secondCaptionLanguageOf } from './types';

	/** Captions on a second display, and which language each of the two shows. */
	let { disabled = false }: { disabled?: boolean } = $props();
	const { second } = overlayContext();

	const languages = $derived.by(() => {
		const other = secondCaptionLanguageOf($options);
		return other && [$options.targetLanguage, other].map((code) => languageName(code, $locale));
	});
</script>

<Preference
	label={$t.secondOverlay.label}
	note={$t.secondOverlay.note}
	checked={$secondOverlay}
	{disabled}
	onchange={(on) => void second.setOn(on)}
/>
{#if $secondOverlay}
	{#if languages}
		{const [one, two] = $derived(languages)}
		<Field label={$t.secondOverlay.languages}>
			<Select
				value={$secondOverlayLanguages}
				{disabled}
				onchange={(e) => second.setLanguages(e.currentTarget.value as SecondLanguages)}
			>
				<option value="both">{$t.secondOverlay.both}</option>
				<option value="each">{$t.secondOverlay.each(one, two)}</option>
				<option value="swapped">{$t.secondOverlay.each(two, one)}</option>
			</Select>
		</Field>
	{/if}
	<SecondOverlayControls {disabled} />
{/if}
