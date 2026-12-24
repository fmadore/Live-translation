<script lang="ts">
	import type { CaptionLayout } from './captionLayout';
	import { t } from './i18n';

	/** The caption layouts, each beside a drawing of how it sets lines in the overlay. */
	let { value, onchange }: { value: CaptionLayout; onchange: (layout: CaptionLayout) => void } =
		$props();

	// Each line as where it starts, how far down and how wide, in a 72 by 32 overlay.
	const LAYOUTS: { id: CaptionLayout; lines: [x: number, y: number, width: number][] }[] = [
		{
			id: 'fit',
			lines: [
				[6, 13, 60],
				[14, 22, 44]
			]
		},
		{
			id: 'stable',
			lines: [
				[6, 6, 58],
				[6, 14, 52],
				[6, 22, 26]
			]
		},
		{
			id: 'compact',
			lines: [
				[22, 13, 28],
				[26, 22, 20]
			]
		}
	];
</script>

<div class="layouts" role="group" aria-label={$t.overlayControls.captionLayout}>
	{#each LAYOUTS as { id, lines } (id)}
		<button class="layout ui-card" aria-pressed={value === id} onclick={() => onchange(id)}>
			<svg viewBox="0 0 72 32" aria-hidden="true">
				<rect class="strip" x="0.5" y="0.5" width="71" height="31" rx="3" />
				{#each lines as [x, y, width] (y)}
					<rect {x} {y} {width} height="4" rx="1" fill="currentColor" />
				{/each}
			</svg>
			<span class="name">{$t.overlayControls.layouts[id].name}</span>
			<span class="hint">{$t.overlayControls.layouts[id].note}</span>
		</button>
	{/each}
</div>

<style>
	.layouts {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(13em, 1fr));
		gap: var(--space-2);
	}
	.layout {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: var(--space-2);
		padding: var(--space-3);
		color: var(--text-muted);
	}
	.layout[aria-pressed='true'] {
		color: var(--accent-soft);
	}
	svg {
		width: 6.75rem;
		height: 3rem;
	}
	.strip {
		fill: var(--surface-0);
		stroke: var(--line-strong);
	}
	.name {
		font-size: var(--type-label);
		font-weight: 600;
		line-height: var(--leading-tight);
		color: var(--text-secondary);
	}
	.layout[aria-pressed='true'] .name {
		color: var(--text-body);
	}
</style>
