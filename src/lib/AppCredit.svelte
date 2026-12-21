<script lang="ts">
	import { t } from './i18n';
	import SupportLink from './SupportLink.svelte';
	import { supportShown } from './support';
	import type { TipJar } from './tipJarController.svelte';

	/** The idle stage's last line: who made the app, and the support link (issue #180) or, in
	 *  the Mac App Store build when StoreKit products loaded, a quiet link to the tip jar in
	 *  Settings › App (issue #203). Idle only, at the foot of the stage, so it never sits beside
	 *  a running session. */
	let {
		tipJar,
		onOpenTips
	}: {
		tipJar?: TipJar;
		onOpenTips?: () => void;
	} = $props();

	const AUTHOR = 'Frédérick Madore';
</script>

<footer class="credit">
	<span>{$t.support.madeBy(AUTHOR)}</span>
	{#if $supportShown}
		<span class="sep" aria-hidden="true">·</span>
		<SupportLink variant="inline" />
	{:else if tipJar?.available && onOpenTips}
		<span class="sep" aria-hidden="true">·</span>
		<button type="button" class="inline-tip" onclick={onOpenTips}>
			{$t.tips.creditAction}
		</button>
	{/if}
</footer>

<style>
	/* A direct child of the stage's column. Its automatic top margin takes whatever height is
	   left, so the line sits at the foot of a short stage and after the notes on a long one. */
	.credit {
		flex: 0 0 auto;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		margin-top: auto;
		padding-top: var(--space-6);
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--text-muted);
	}
	.inline-tip {
		padding: 0;
		border: 0;
		background: none;
		font: inherit;
		color: var(--text-secondary);
		cursor: pointer;
	}
	.inline-tip:hover {
		color: var(--text-body);
		text-decoration: underline;
	}
</style>
