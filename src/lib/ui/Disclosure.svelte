<script lang="ts">
	import type { Snippet } from 'svelte';

	/** A quiet, inline disclosure for secondary controls in the rail: shows its title and a
	 *  one-word summary while folded, and reveals the controls underneath on click or Enter. */
	let {
		title,
		summary = '',
		open = false,
		ontoggle,
		children
	}: {
		title: string;
		/** Current value shown muted on the right while collapsed or open. */
		summary?: string;
		open: boolean;
		ontoggle: (next: boolean) => void;
		children: Snippet;
	} = $props();

	const panelId = $props.id();
</script>

<div class={['ui-disclosure', open && 'open']}>
	<button
		type="button"
		class="ui-disclosure-toggle"
		aria-expanded={open}
		aria-controls={panelId}
		onclick={() => ontoggle(!open)}
	>
		<span class="ui-disclosure-title">{title}</span>
		{#if summary}<span class="ui-disclosure-summary">{summary}</span>{/if}
		<svg
			class="ui-disclosure-chevron"
			width="0.75rem"
			height="0.75rem"
			viewBox="0 0 24 24"
			fill="none"
			stroke="currentColor"
			stroke-width="2"
			stroke-linecap="round"
			stroke-linejoin="round"
			aria-hidden="true"
		>
			<path d="m6 9 6 6 6-6" />
		</svg>
	</button>
	{#if open}
		<div class="ui-disclosure-panel" id={panelId}>
			{@render children()}
		</div>
	{/if}
</div>

<style>
	.ui-disclosure {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		min-width: 0;
	}
	.ui-disclosure-toggle {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		width: 100%;
		min-height: var(--control-sm);
		padding: var(--space-1) var(--space-2);
		border: 1px solid var(--line);
		border-radius: var(--radius-control);
		background: var(--surface-0);
		color: var(--text-secondary);
		font-size: var(--type-small);
		line-height: var(--leading-tight);
		text-align: left;
	}
	.ui-disclosure-toggle:hover {
		border-color: var(--line-hover);
		color: var(--text-body);
	}
	.ui-disclosure.open .ui-disclosure-toggle {
		border-color: var(--line-strong);
		color: var(--text-body);
	}
	.ui-disclosure-title {
		font-weight: 500;
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.ui-disclosure-summary {
		margin-left: auto;
		font-size: var(--type-caption);
		color: var(--text-muted);
		text-align: right;
		overflow-wrap: anywhere;
	}
	.ui-disclosure-chevron {
		flex: 0 0 auto;
		color: var(--text-muted);
		transition: transform 140ms ease;
	}
	.ui-disclosure.open .ui-disclosure-chevron {
		transform: rotate(180deg);
	}
	.ui-disclosure-panel {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		min-width: 0;
		padding-left: var(--space-2);
		border-left: 1px solid var(--line-strong);
	}
	@media (prefers-reduced-motion: reduce) {
		.ui-disclosure-chevron {
			transition: none;
		}
	}
	@media (forced-colors: active) {
		.ui-disclosure-toggle {
			border-color: ButtonText;
		}
	}
</style>
