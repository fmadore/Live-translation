<script lang="ts">
	import { t } from './i18n';
	import ToolButton from './ui/ToolButton.svelte';
	import { options } from './stores';
	import type { Origin } from './types';

	let {
		failed,
		busy,
		onRetry,
		onFallback,
		onReselect
	}: {
		/** The source whose capture device failed. */
		failed: Origin;
		busy: boolean;
		/** Start again on the same device. */
		onRetry: () => void;
		/** Start again on the Windows default device. */
		onFallback: () => void;
		/** Pick the captured application again; its process has gone. */
		onReselect: () => void;
	} = $props();

	const application = $derived(
		failed === 'system' && $options.systemCapture?.kind === 'application'
	);
</script>

<section class="device-recovery" aria-label={$t.devices.retry}>
	<p class="message">
		<svg
			class="alert-icon"
			width="0.95rem"
			height="0.95rem"
			viewBox="0 0 24 24"
			fill="none"
			stroke="currentColor"
			stroke-width="2"
			stroke-linecap="round"
			stroke-linejoin="round"
			aria-hidden="true"
		>
			<path d="M12 9v4M12 17h.01" /><path
				d="M10.3 3.9 1.8 18.5a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z"
			/>
		</svg>
		<span>
			<strong>{failed === 'microphone' ? $t.source.microphone : $t.source.system}</strong>: {application
				? $t.applications.recovery
				: $t.devices.recovery}
		</span>
	</p>
	<ToolButton variant="primary" disabled={busy} onclick={onRetry}>{$t.devices.retry}</ToolButton>
	<ToolButton disabled={busy} onclick={application ? onReselect : onFallback}>
		{application ? $t.applications.reselect : $t.devices.fallback}
	</ToolButton>
</section>

<style>
	.device-recovery {
		padding: var(--space-3) var(--space-5);
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		background: var(--danger-wash);
		border-bottom: 1px solid var(--danger-border);
	}
	.message {
		flex: 1 0 100%;
		display: flex;
		align-items: flex-start;
		gap: var(--space-2);
		margin: 0;
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--text-body);
	}
	.alert-icon {
		flex: 0 0 auto;
		margin-top: 2px;
		color: var(--danger-soft);
	}
	.device-recovery > :global(.ui-tool) {
		flex: 0 0 auto;
	}
</style>
