<script lang="ts">
	import OverlayMoveButton from './OverlayMoveButton.svelte';
	import { t } from './i18n';
	import { overlayContext } from './operatorContext';

	/** While there is a second overlay, in Settings and in the live rail: the button that moves it,
	 *  or, with no display free for it, why it is not to be seen. */
	let { disabled = false }: { disabled?: boolean } = $props();
	const { second } = overlayContext();
	const waiting = $derived(second.waiting ? $t.secondOverlay.waiting : '');
</script>

<!-- Mounted before it has anything to say: a status inserted together with its text is often
     missed. -->
<p class="sr-only" role="status">{waiting}</p>
{#if waiting}
	<p class="hint">{waiting}</p>
{:else}
	<OverlayMoveButton second wide {disabled} />
{/if}
