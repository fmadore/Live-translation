<script lang="ts">
	import type { DictationController } from './dictationController.svelte';
	import { describeError } from './errors';
	import { handFocus } from './focus';
	import { locale, t } from './i18n';
	import { languageName } from './languages';
	import { options, pauseRequested } from './stores';
	import ToolButton from './ui/ToolButton.svelte';

	/** Live dictation readout while recording, and the compact clipboard confirmation banner
	 *  once stopped. Keeps dictated text selectable and re-copyable without touching the
	 *  meeting transcript. */
	let {
		dictation
	}: {
		dictation: DictationController;
	} = $props();

	const translatingInto = $derived(
		$options.mode === 'translate' ? languageName($options.targetLanguage, $locale) : ''
	);

	const result = $derived(dictation.lastResult);
	const errorDetail = $derived(result?.error ? describeError(result.error, $t) : '');

	let resultEl = $state<HTMLElement | null>(null);
	function dismiss() {
		// Nothing takes the banner's place, so the keyboard goes on from the stage it was in.
		const stage = resultEl?.closest('main');
		dictation.dismiss();
		handFocus(() => stage);
	}

	const outcome = $derived.by(() => {
		if (dictation.active) return '';
		if (!result) return '';
		if (dictation.copiedAgain) return $t.dictation.copiedAgain;
		if (result.copied) return $t.dictation.copied;
		if (result.error) return $t.dictation.copyFailed;
		if (!result.text) return $t.dictation.nothingHeard;
		return '';
	});
	const earlier = $derived(dictation.earlierWaits ? $t.dictation.earlierWaits : '');
	const announcement = $derived(
		outcome && earlier ? `${outcome.replace(/\.$/, '')}. ${earlier}` : outcome
	);
</script>

<!-- Always present in the DOM so screen readers announce clipboard outcomes reliably. -->
<p class="sr-only" role="status">{announcement}</p>

{#if dictation.active}
	<section class="panel live" aria-label={$t.dictation.kicker}>
		<div class="head">
			<span class="kicker">{$t.dictation.kicker}</span>
			{#if translatingInto}
				<span class="badge">{$t.dictation.translatingNote(translatingInto)}</span>
			{/if}
		</div>
		{#if dictation.hasText}
			<p class="text">
				{#each dictation.segments as segment, i (i)}
					<span>
						{segment}
					</span>{#if i < dictation.segments.length - 1 || dictation.interim}{' '}{/if}
				{/each}
				{#if dictation.interim}
					<span class="interim">{dictation.interim}</span>
				{/if}
			</p>
		{:else}
			<p class="placeholder">
				{$pauseRequested ? $t.dictation.paused : $t.dictation.listening}
			</p>
		{/if}
	</section>
{:else if result}
	<section
		bind:this={resultEl}
		class="panel result"
		class:copied={result.copied}
		class:warn={!result.copied}
		aria-label={$t.dictation.kicker}
	>
		<div class="head">
			<span class="kicker">{$t.dictation.kicker}</span>
			<span class="outcome" class:ok={result.copied} class:bad={!result.copied} aria-hidden="true">
				{#if result.copied}
					{$t.dictation.copied}
				{:else if result.error}
					{$t.dictation.copyFailed}
				{:else}
					{$t.dictation.nothingHeard}
				{/if}
			</span>
			<div class="spacer"></div>
			{#if result.text}
				<ToolButton
					variant="ghost"
					size="sm"
					disabled={dictation.copying}
					onclick={dictation.copyAgain}
				>
					{dictation.copiedAgain ? $t.dictation.copiedAgain : $t.dictation.copyAgain}
				</ToolButton>
			{/if}
			<ToolButton variant="ghost" size="sm" onclick={dismiss}>
				{$t.dictation.dismiss}
			</ToolButton>
		</div>
		{#if errorDetail}
			<p class="error-detail">{errorDetail}</p>
		{/if}
		{#if result.text}
			<p class="text">{result.text}</p>
		{/if}
		{#if earlier}
			<p class="earlier">{earlier}</p>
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
	.panel.result {
		margin-bottom: var(--space-4);
	}
	.panel.copied {
		border-color: var(--accent-border);
	}
	.panel.warn {
		border-color: var(--warn-border);
	}
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
	}
	.spacer {
		flex: 1;
	}
	.badge {
		font-size: var(--type-caption);
		font-weight: 500;
		color: var(--text-muted);
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-control);
		background: var(--surface-2);
		border: 1px solid var(--line);
	}
	.outcome {
		font-size: var(--type-small);
		font-weight: 500;
		line-height: var(--leading-snug);
	}
	.outcome.ok {
		color: var(--accent-soft);
	}
	.outcome.bad {
		color: var(--warn-soft);
	}
	.text {
		margin: 0;
		font-size: var(--type-body);
		line-height: var(--leading-body);
		color: var(--text-body);
		white-space: pre-wrap;
		word-break: break-word;
		user-select: text;
	}
	.interim {
		color: var(--text-muted);
		font-style: italic;
	}
	.placeholder {
		margin: 0;
		font-size: var(--type-body);
		line-height: var(--leading-body);
		color: var(--text-muted);
	}
	.error-detail,
	.earlier {
		margin: 0;
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--warn-soft);
		word-break: break-word;
	}
	@media (forced-colors: active) {
		.panel {
			border: 1px solid CanvasText;
		}
	}
</style>
