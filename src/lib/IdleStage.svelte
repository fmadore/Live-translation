<script lang="ts">
	import { captureSettings } from './deviceFailure.svelte';
	import PreflightChecklist from './PreflightChecklist.svelte';
	import SystemSettingsButton from './SystemSettingsButton.svelte';
	import { t } from './i18n';
	import { statusMessage } from './stores';

	/** The idle stage's head: what to check before the room arrives, and the checklist itself.
	 *  The saved transcript and the launch notes follow it on the page. */
	let {
		browserMode,
		locked,
		usesMic,
		usesSystem,
		ready = true,
		languageError = '',
		statusText = ''
	}: {
		browserMode: boolean;
		/** Setup is locked: a start or a profile load is under way. */
		locked: boolean;
		usesMic: boolean;
		usesSystem: boolean;
		/** Whether Start is currently enabled (no setup or key blocker). */
		ready?: boolean;
		/** Why the chosen caption language cannot start, or empty. */
		languageError?: string;
		/** The status line, as the page words it for its live region. */
		statusText?: string;
	} = $props();
</script>

<!-- The visible copy of the page's status region, surfaced at the top of the stage so a
     failed audio test or start error is immediately visible without scrolling. -->
{#if $statusMessage && statusText}
	{const settings = $derived(captureSettings($statusMessage))}
	<div class="status-msg">
		<p aria-hidden="true">{statusText}</p>
		{#if settings}<SystemSettingsButton page={settings} size="sm" />{/if}
	</div>
{/if}

<span class="kicker">{$t.preflight.kicker}</span>
<h2 class="ready">{ready ? $t.preflight.heading : $t.preflight.headingBlocked}</h2>
<p class="intro">{$t.preflight.intro}</p>

<PreflightChecklist {browserMode} {locked} {usesMic} {usesSystem} {languageError} />

<style>
	/* Direct children of the stage's scrolling column: they keep their height rather than
	   compress, so a short window scrolls instead of clipping text. */
	.status-msg,
	.kicker,
	.ready,
	.intro {
		flex: 0 0 auto;
	}
	.status-msg {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
		margin: 0 0 var(--space-4);
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--warn-soft);
	}
	.status-msg p {
		flex: 1 1 24em;
		margin: 0;
	}
	.ready {
		margin: var(--space-4) 0 0;
		font-size: var(--type-display);
		font-weight: 600;
		line-height: var(--leading-tight);
		letter-spacing: -0.02em;
	}
	.intro {
		margin: var(--space-2) 0 0;
		font-size: var(--type-body);
		line-height: var(--leading-body);
		color: var(--text-muted);
		max-width: 48ch;
		text-wrap: pretty;
	}

	/* Near the window's minimum height, tighten the vertical rhythm so the pre-flight checklist
	   and the Start button still land above the fold. */
	@media (max-height: 740px) {
		.ready {
			margin-top: var(--space-3);
			font-size: var(--type-heading);
		}
	}
</style>
