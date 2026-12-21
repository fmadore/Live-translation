<script lang="ts">
	import { describeError } from './errors';
	import { t } from './i18n';
	import type { TipJar } from './tipJarController.svelte';

	/** Optional Mac App Store tip jar (issue #203). Rendered in Settings › App only on the Mac
	 *  App Store build when StoreKit returned products and no session is running. Consumable
	 *  tips unlock nothing and change nothing in the app. */
	let { tipJar }: { tipJar: TipJar } = $props();

	const headingId = $props.id();
</script>

{#if tipJar.available}
	<div class="divider"></div>
	<div class="rail-section" id="settings-tips">
		<h2 class="kicker" id={headingId}>{$t.support.heading}</h2>
		<p class="hint">{$t.support.note}</p>
		<p class="hint">{$t.tips.billingNote}</p>
		<div class="tip-cards" role="group" aria-labelledby={headingId}>
			<!-- `aria-disabled` while the App Store sheet is up: `disabled` would drop the focus the
			     pressed card holds. -->
			{#each tipJar.products as product (product.tier)}
				<button
					type="button"
					class="tip-card ui-card"
					aria-disabled={tipJar.busyTier !== null || undefined}
					aria-busy={tipJar.busyTier === product.tier}
					onclick={() => {
						if (tipJar.busyTier === null) void tipJar.purchase(product.tier);
					}}
				>
					<span class="tip-name">{$t.tips.tier[product.tier]}</span>
					<span class="tip-price">
						{tipJar.busyTier === product.tier ? $t.tips.opening : product.displayPrice}
					</span>
				</button>
			{/each}
		</div>
		<!-- Always mounted so VoiceOver and screen readers announce the status change when a tip
		     completes or stays pending for Ask to Buy. -->
		<div class="live-slot" role="status" aria-live="polite">
			{#if tipJar.status === 'thanks'}
				<p class="tip-feedback thanks">{$t.tips.thanks}</p>
			{:else if tipJar.status === 'pending'}
				<p class="tip-feedback pending">{$t.tips.pending}</p>
			{/if}
		</div>
		{#if tipJar.error}
			<p class="tip-feedback failed" role="alert">{describeError(tipJar.error, $t)}</p>
		{/if}
	</div>
{/if}

<style>
	.tip-cards {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(8.5rem, 1fr));
		gap: var(--space-2);
	}
	.tip-card {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-1);
		padding: var(--space-3);
		text-align: left;
		color: var(--text-body);
	}
	.tip-card[aria-disabled] {
		opacity: 0.6;
		cursor: default;
	}
	.tip-name {
		font-size: var(--type-body);
		font-weight: 500;
		line-height: var(--leading-snug);
		color: var(--text-body);
	}
	.tip-price {
		font-family: var(--font-mono);
		font-size: var(--type-small);
		line-height: 1;
		color: var(--text-secondary);
		font-variant-numeric: tabular-nums;
	}
	.tip-feedback {
		margin: 0;
		font-size: var(--type-small);
		line-height: var(--leading-body);
	}
	.thanks {
		color: var(--accent-soft);
	}
	.pending {
		color: var(--text-secondary);
	}
	.failed {
		color: var(--warn);
	}
</style>
