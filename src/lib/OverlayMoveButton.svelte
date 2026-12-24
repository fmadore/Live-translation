<script lang="ts">
	import ToolButton from './ui/ToolButton.svelte';
	import { t } from './i18n';
	import { overlayContext } from './operatorContext';

	/** The one button that puts an overlay into move mode and takes it out again, wherever it
	 *  is offered: the running rail, the pre-flight check and the settings panel.
	 *
	 *  Its name changes with the state, so it is not also a pressed toggle (see
	 *  `docs/accessibility-checks.md`); while moving, "Done" is the primary action instead. */
	let {
		idleVariant = 'default',
		size = 'md',
		wide = false,
		icon = true,
		disabled = false,
		second = false
	}: {
		/** How the button is drawn while not moving. */
		idleVariant?: 'default' | 'ghost' | 'warn';
		size?: 'sm' | 'md';
		wide?: boolean;
		icon?: boolean;
		disabled?: boolean;
		/** Move the overlay on the second display instead. */
		second?: boolean;
	} = $props();

	const overlay = overlayContext();
	const moving = $derived(second ? overlay.second.moving : overlay.moveOverlay);
	const labels = $derived(second ? $t.secondOverlay : $t.overlayControls);
</script>

<ToolButton
	{wide}
	{size}
	{disabled}
	variant={moving ? 'primary' : idleVariant}
	aria-label={moving ? labels.doneLabel : undefined}
	onclick={second ? overlay.second.toggleMove : overlay.toggleMoveOverlay}
>
	{#if icon}
		<svg
			width="0.875rem"
			height="0.875rem"
			viewBox="0 0 24 24"
			fill="none"
			stroke="currentColor"
			stroke-width="1.75"
			stroke-linecap="round"
			stroke-linejoin="round"
			aria-hidden="true"
		>
			<path
				d="M12 3.5v17M3.5 12h17M12 3.5l-3 3M12 3.5l3 3M12 20.5l-3-3M12 20.5l3-3M3.5 12l3-3M3.5 12l3 3M20.5 12l-3-3M20.5 12l-3 3"
			/>
		</svg>
	{/if}
	{moving ? $t.overlayControls.done : labels.move}
</ToolButton>
