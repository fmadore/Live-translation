<script lang="ts">
	import ToolButton from './ui/ToolButton.svelte';
	import { handFocus } from './focus';
	import { t } from './i18n';
	import type { RecordingController } from './recordingController.svelte';
	import { formatElapsed } from './sessionClock.svelte';
	import { isRunning, sessionState, statusMessage, transcript } from './stores';

	/** A recording being transcribed: which, how far it has got and what is left. Once it is over,
	 *  how it went, until dismissed. The transcript follows it on the page in both. */
	let { recording }: { recording: RecordingController } = $props();

	const file = $derived(recording.current);
	const at = $derived(formatElapsed(recording.reachedMs));
	const length = $derived(file?.durationMs ? formatElapsed(file.durationMs) : '');
	const minutesLeft = $derived(
		recording.leftMs === null || $sessionState === 'paused'
			? null
			: Math.round(recording.leftMs / 60_000)
	);
	// Whether it came to its end is what ended it, not the time it got to: a file can give its
	// length wrongly.
	const outcome = $derived(
		$isRunning
			? ''
			: recording.stopped
				? $t.recording.stopped(at)
				: $statusMessage
					? $t.recording.broken(at)
					: $transcript.length === 0
						? $t.recording.nothing
						: $t.recording.finished
	);

	let panel = $state<HTMLElement | null>(null);
	function dismiss() {
		// Nothing takes the panel's place, so the keyboard goes on from the stage it was in.
		const stage = panel?.closest('main');
		recording.dismiss();
		handFocus(() => stage);
	}
</script>

<!-- Always in the DOM, so that a screen reader hears how it went. -->
<p class="sr-only" role="status">{outcome}</p>

{#if file}
	<section class="panel" aria-label={$t.source.recording} bind:this={panel}>
		<div class="head">
			<span class="kicker">{$t.source.recording}</span>
			<strong class="name">{file.name}</strong>
			{#if !$isRunning}
				<ToolButton variant="ghost" size="sm" onclick={dismiss}>
					{$t.dictation.dismiss}
				</ToolButton>
			{/if}
		</div>
		{#if $isRunning}
			<!-- Without a value while the model loads, and when the file does not give its length. -->
			<progress
				value={file.durationMs && recording.reachedMs > 0
					? Math.min(recording.reachedMs, file.durationMs)
					: undefined}
				max={file.durationMs ?? 1}
				aria-label={$t.state.transcribing}
				aria-valuetext={length ? $t.recording.reached(at, length) : at}
			></progress>
			<p class="reached">
				{length ? $t.recording.reached(at, length) : at}{#if minutesLeft !== null}
					· {$t.recording.left(minutesLeft)}{/if}
			</p>
		{:else}
			<p class="reached" aria-hidden="true">{outcome}</p>
		{/if}
	</section>
{/if}

<style>
	.panel {
		flex: 0 0 auto;
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		padding: var(--space-4);
		border-radius: var(--radius-card);
		border: 1px solid var(--line-strong);
		background: var(--surface-1);
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-2) var(--space-3);
	}
	.name {
		flex: 1 1 12em;
		min-width: 0;
		font-size: var(--type-body);
		font-weight: 600;
		color: var(--text-bright);
		overflow-wrap: anywhere;
	}
	progress {
		width: 100%;
		accent-color: var(--accent);
	}
	.reached {
		margin: 0;
		font-size: var(--type-small);
		font-variant-numeric: tabular-nums;
		color: var(--text-secondary);
	}
	@media (forced-colors: active) {
		.panel {
			border: 1px solid CanvasText;
		}
	}
</style>
