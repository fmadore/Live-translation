<script lang="ts">
	import { t } from './i18n';
	import { isRunning, statusMessage } from './stores';
	import { api } from './tauri';
	import { asStatus } from './errors';
	import {
		KEEPING_UP_SECONDS,
		WINDOW_SECONDS,
		whisperEngine as engine,
		whisperFinishingSeconds as finishingSeconds,
		whisperOnlyFinishing as onlyFinishing,
		whisperPendingSeconds as pending,
		whisperProgress
	} from './whisperProgress';
	import ToolButton from './ui/ToolButton.svelte';

	let {
		backlog = true
	}: {
		/** Whether what is left to transcribe is worth a word. Not of a recording, which is always
		 *  read a little ahead and shows how far it has got itself, until Stop waits for that. */
		backlog?: boolean;
	} = $props();

	// Discard ends the run along with the audio, so it is offered only once nothing else is being
	// captioned. It asks a second time, and the question goes as soon as Discard does. `$derived`
	// is writable: the button sets it, and Discard being offered or not resets it.
	const discardable = $derived($isRunning && $onlyFinishing && $pending > 0);
	let confirmDiscard = $derived.by(() => {
		void discardable;
		return false;
	});
	// The strip is for a backlog, not for the windows every session is filling and transcribing;
	// finishing is always shown, because Stop is waiting on it.
	const finishing = $derived($isRunning && $finishingSeconds !== null);
	// Once shown, the strip stays until the backlog is down to the window being filled, so a
	// backlog hovering at the threshold does not show and hide it every second, moving the
	// whole stage each time.
	const CAUGHT_UP_SECONDS = WINDOW_SECONDS + 1;
	let wasBehind = false;
	const behind = $derived.by(() => {
		wasBehind =
			$isRunning && (wasBehind ? $pending > CAUGHT_UP_SECONDS : $pending > KEEPING_UP_SECONDS);
		return wasBehind;
	});
	const shown = $derived(backlog && (finishing || behind));
	// Progress arrives about once a second, so a live region around the seconds would speak for
	// the whole session. Narrator hears the changes of state instead: finishing starting, and a
	// discard being confirmed. `$derived` is writable again: Discard sets it, and finishing
	// starting or ending resets it.
	let discarding = $derived.by(() => {
		void finishing;
		return false;
	});
	const announcement = $derived(
		discarding ? $t.whisper.discarding : finishing ? $t.whisper.processing : ''
	);
	// The backlog is shared with the quit prompt, so a finished run's figure is cleared rather
	// than only hidden — again if a late report lands after the run has ended.
	$effect(() => {
		void $pending;
		if (!$isRunning) whisperProgress.set({});
	});
	async function discard() {
		confirmDiscard = false;
		discarding = true;
		try {
			await api.discardWhisperPending();
		} catch (error) {
			discarding = false;
			statusMessage.set(asStatus(error));
		}
	}
</script>

{#if shown}
	<div class="local-progress">
		<span>
			{finishing ? $t.whisper.processing : $t.whisper.pending} · {$finishingSeconds ?? $pending} s
		</span>
		{#if discardable}
			<ToolButton onclick={() => (confirmDiscard = true)}>{$t.whisper.discard}</ToolButton>
		{/if}
	</div>
{/if}
{#if $isRunning && $engine?.gpuFailure}
	<div class="engine-fallback">
		<p>{$t.whisper.engineFallback}</p>
		<p class="detail">{$engine.gpuFailure}</p>
	</div>
{/if}
<p class="sr-only" role="status">{announcement}</p>
{#if confirmDiscard}
	<div class="discard-confirm" role="alert">
		<p>{$t.whisper.discardConfirm}</p>
		<ToolButton onclick={discard}>{$t.whisper.discard}</ToolButton>
		<ToolButton onclick={() => (confirmDiscard = false)}>{$t.history.cancel}</ToolButton>
	</div>
{/if}

<style>
	.local-progress,
	.discard-confirm,
	.engine-fallback {
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		font-size: var(--type-small);
	}
	.engine-fallback p {
		margin: 0;
	}
	.engine-fallback .detail {
		margin-top: var(--space-1);
		color: var(--text-muted);
		overflow-wrap: anywhere;
	}
	.local-progress {
		display: flex;
		gap: var(--space-3);
		align-items: center;
		justify-content: space-between;
	}
</style>
