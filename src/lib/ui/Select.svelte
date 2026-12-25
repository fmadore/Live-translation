<script lang="ts">
	import type { HTMLSelectAttributes } from 'svelte/elements';
	let {
		children,
		value = $bindable(),
		compact = false,
		...props
	}: HTMLSelectAttributes & {
		/** Smaller toolbar height (`--control-sm`) and natural width, beside toolbar buttons. */
		compact?: boolean;
	} = $props();
</script>

<span class={['ui-select', compact && 'compact']}>
	<select bind:value {...props}>{@render children?.()}</select>
	<svg
		width="0.75rem"
		height="0.75rem"
		viewBox="0 0 24 24"
		fill="none"
		stroke="currentColor"
		stroke-width="2"
		aria-hidden="true"
	>
		<path d="m6 9 6 6 6-6" />
	</svg>
</span>
