<script lang="ts">
	import Preference from './ui/Preference.svelte';
	import { t } from './i18n';
	import { exportOriginal, exportTimes } from './stores';

	/** What a transcript is saved and copied with, wherever that is done. Each choice is offered
	 *  only when the transcript has something for it to write. */
	let {
		bilingual,
		timed,
		disabled
	}: {
		/** There is original speech (`hasOriginalSpeech`); subtitles have none. */
		bilingual: boolean;
		/** Every line has its time (`hasTranscriptTiming`). */
		timed: boolean;
		disabled: boolean;
	} = $props();
</script>

{#if bilingual}<Preference
		label={$t.transcript.includeOriginal}
		checked={$exportOriginal}
		{disabled}
		onchange={(value) => exportOriginal.set(value)}
	/>{/if}
{#if timed}<Preference
		label={$t.transcript.includeTimes}
		checked={$exportTimes}
		{disabled}
		onchange={(value) => exportTimes.set(value)}
	/>{/if}
