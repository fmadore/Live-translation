<script lang="ts">
	import Select from './ui/Select.svelte';
	import { t } from './i18n';
	import { exportFormat, TRANSCRIPT_FORMATS } from './exportFormat';
	import type { TranscriptFormat } from './transcript';

	/** The transcript's export format: the one remembered preference (`exportFormat.ts`), chosen
	 *  in the same words wherever a transcript is saved. */
	let {
		disabled = false,
		compact = false,
		label = ''
	}: {
		disabled?: boolean;
		/** Its accessible name where another format select can be on screen beside it (the
		 *  History tab's selection); otherwise the format's own. */
		label?: string;
		/** The transcript toolbar's small select, beside its other small controls, rather than
		 *  the form field the history view lays out with its buttons. */
		compact?: boolean;
	} = $props();

	// The formats' own names are not translated; only "plain text" is a description.
	const labels = $derived<Record<TranscriptFormat, string>>({
		markdown: 'Markdown (.md)',
		docx: 'Word (.docx)',
		text: `${$t.transcript.plainText} (.txt)`,
		vtt: 'WebVTT (.vtt)',
		srt: 'SubRip (.srt)'
	});
</script>

<Select {compact} aria-label={label || $t.transcript.format} bind:value={$exportFormat} {disabled}>
	{#each TRANSCRIPT_FORMATS as format (format)}
		<option value={format}>{labels[format]}</option>
	{/each}
</Select>
