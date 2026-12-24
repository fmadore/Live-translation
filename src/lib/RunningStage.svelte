<script lang="ts">
	import LiveTurns from './LiveTurns.svelte';
	import { stageView } from './stores';

	/** The running stage above the transcript: the turns on screen in the live view, and the
	 *  status line in either. The page owns the view tabs and the transcript under this. */
	let {
		statusText
	}: {
		/** The status line, as the page words it for its live region; empty while a banner says it. */
		statusText: string;
	} = $props();
</script>

<!-- The visible copy of the page's status region, surfaced above the turns so errors or
     reconnects are seen without scrolling. -->
{#if statusText}
	<p class="status-msg" aria-hidden="true">{statusText}</p>
{/if}

{#if $stageView === 'live'}
	<LiveTurns />
{/if}

{#if $stageView === 'live'}<span class="grow"></span>{/if}

<style>
	/* A direct child of the stage's scrolling column: it keeps its height rather than
	   compress, so a short window scrolls instead of clipping text. */
	.status-msg {
		flex: 0 0 auto;
		margin: 0 0 var(--space-3);
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--warn-soft);
	}
</style>
