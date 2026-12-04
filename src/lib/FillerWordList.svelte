<script lang="ts">
	import { t } from './i18n';
	import { overlayFillerWords } from './stores';
	import {
		addFillerWord,
		DEFAULT_FILLER_WORDS,
		isDefaultFillerWords,
		MAX_FILLER_WORD_LENGTH,
		MAX_FILLER_WORDS,
		removeFillerWord,
		type FillerWordProblem
	} from './cleanSpeech';
	import { overlayContext } from './operatorContext';
	import ChipList from './ChipList.svelte';
	import ToolButton from './ui/ToolButton.svelte';

	/** The words Hide filler words removes: shown, added one at a time, removed, or put back to
	 *  the built-in list. Every change reaches the overlay at once through the controller. */
	const overlay = overlayContext();
	const m = $derived($t.overlayControls.fillerWords);
	let list = $state<ChipList<Exclude<FillerWordProblem, 'blank'>>>();

	function describe(kind: Exclude<FillerWordProblem, 'blank'>, word: string): string {
		const text = m.problem;
		if (kind === 'length') return text.length(MAX_FILLER_WORD_LENGTH);
		if (kind === 'full') return text.full(MAX_FILLER_WORDS);
		if (kind === 'duplicate') return text.duplicate(word);
		return text[kind];
	}

	function reset() {
		overlay.setFillerWords(DEFAULT_FILLER_WORDS);
		// Reset is disabled once the list is the default, so it cannot keep focus.
		list?.replaced(m.restored);
	}
</script>

<!-- Set under the toggle it belongs to, so the list reads as part of that one setting. -->
<div class="fillers">
	<ChipList
		bind:this={list}
		items={$overlayFillerWords}
		labels={m}
		add={(items, input) => {
			const result = addFillerWord(items, input);
			return 'problem' in result ? result : { list: result.list, item: result.word };
		}}
		remove={removeFillerWord}
		save={(words) => overlay.setFillerWords(words)}
		{describe}
	>
		{#snippet notes()}<p class="note">{m.hint}</p>{/snippet}
		{#snippet footer()}
			<div>
				<ToolButton
					variant="ghost"
					disabled={isDefaultFillerWords($overlayFillerWords)}
					onclick={reset}
				>
					{m.reset}
				</ToolButton>
			</div>
		{/snippet}
	</ChipList>
</div>

<style>
	.fillers {
		margin-left: var(--space-3);
		padding-left: var(--space-3);
		border-left: 1px solid var(--line);
		font-size: var(--type-small);
		color: var(--text-secondary);
	}
	.note {
		margin: 0;
		line-height: var(--leading-body);
		color: var(--text-muted);
	}
</style>
