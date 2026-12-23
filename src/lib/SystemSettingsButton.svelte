<script lang="ts">
	import { describeError } from './errors';
	import { t } from './i18n';
	import { createPageLink } from './pages.svelte';
	import { hasSettingsPages } from './platform';
	import { isTauri } from './tauri';
	import type { SettingsPage } from './types';
	import ToolButton from './ui/ToolButton.svelte';

	/** Opens the system's settings where a failed capture is put right, on a system whose
	 *  settings have an address. The sentence beside it says what to look for there. */
	let { page, size }: { page: SettingsPage; size?: 'sm' } = $props();

	const link = createPageLink(() => ({ systemSettings: page }));
</script>

{#if hasSettingsPages && isTauri()}
	<ToolButton {size} onclick={link.open}>{$t.devices.systemSettings}</ToolButton>
	{#if link.error}<span class="failed" role="alert">{describeError(link.error, $t)}</span>{/if}
{/if}

<style>
	.failed {
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--warn);
	}
</style>
