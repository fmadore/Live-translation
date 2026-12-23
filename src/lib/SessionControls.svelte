<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { t } from './i18n';
	import ToolButton from './ui/ToolButton.svelte';
	import { ariaKeyShortcut, keyLabel } from './shortcuts';
	import { isRunning, options, run } from './stores';

	let {
		busy,
		startDisabled,
		startReason = '',
		rehearseDisabled,
		dictateDisabled = false,
		paused,
		onStart,
		onRehearse,
		onDictate,
		onStop,
		onCancelDictate,
		onPause
	}: {
		/** A start or stop is in flight. */
		busy: boolean;
		startDisabled: boolean;
		/** What Start is waiting for, in a few words, or empty. */
		startReason?: string;
		rehearseDisabled: boolean;
		dictateDisabled?: boolean;
		/** The running session is paused. */
		paused: boolean;
		onStart: () => void;
		onRehearse: () => void;
		onDictate?: () => void;
		onStop: () => void;
		onCancelDictate?: () => void;
		onPause: () => void;
	} = $props();

	// The same key starts and stops, so both buttons carry it. Printed inside the button rather
	// than beside it, where it read as a third button; announced through `aria-keyshortcuts`,
	// so the printed copy stays out of the accessible name.
	const keys = $derived(keyLabel('toggleSession', $t.keys));
	const ariaKeys = ariaKeyShortcut('toggleSession');
	const dictateKeys = $derived(keyLabel('toggleDictate', $t.keys));
	const ariaDictateKeys = ariaKeyShortcut('toggleDictate');
	const pauseKeys = $derived(keyLabel('togglePause', $t.keys));

	const dictating = $derived($run.kind === 'dictation');

	const reasonId = $props.id();

	let startEl = $state<HTMLButtonElement | null>(null);
	let rehearseEl = $state<HTMLButtonElement | null>(null);
	let dictateEl = $state<HTMLButtonElement | null>(null);
	let stopEl = $state<HTMLButtonElement | null>(null);
	let pauseEl = $state<HTMLButtonElement | null>(null);
	let cancelDictateEl = $state<HTMLButtonElement | null>(null);

	// Which of Start, Rehearse and Dictate was pressed, so that only that one says it is
	// starting. Forgotten once nothing is in flight: the shortcut starts without a press.
	let pressed = $state<'start' | 'rehearse' | 'dictate'>('start');
	$effect.pre(() => {
		if (!busy) pressed = 'start';
	});
	const starting = $derived(busy && pressed === 'start');
	const rehearsing = $derived(busy && pressed === 'rehearse');
	const startingDictate = $derived(busy && pressed === 'dictate');

	// Start, Rehearse and Dictate make way for Stop and Pause (or Cancel) as a run begins, and
	// the other way round as it ends, so the button the keyboard was on is removed and focus
	// falls to the page. Noted before the swap reaches the DOM, and handed to the counterpart
	// once it is there: Stop after a start, Start after a stop, Stop & copy after a dictation's
	// Resume. Only when focus was on one of these, so a run ending by itself never pulls the
	// keyboard out of the setup or a transcript.
	$effect.pre(() => {
		const running = $isRunning;
		void paused;
		const held = untrack(() => [startEl, rehearseEl, dictateEl, stopEl, pauseEl, cancelDictateEl]);
		const focused = held.find((button) => button !== null && button === document.activeElement);
		if (!focused) return;
		void tick().then(() => {
			if (!focused.isConnected) (running ? stopEl : startEl)?.focus();
		});
	});
</script>

<!-- Pausing keeps the session, its clock and its transcript: only the caption engine is let go, so
     a coffee break or a video clip is not billed. The label says what a press does, Pause or
     Resume, so it is not also a toggle: Narrator read a pressed "Resume" as "Resume, toggle
     button, pressed". In a dictation Stop & copy keeps the green. -->
{#snippet pauseButton()}
	<ToolButton
		variant={paused && !dictating ? 'primary' : 'ghost'}
		size="lg"
		bind:element={pauseEl}
		disabled={busy}
		aria-keyshortcuts={ariaKeyShortcut('togglePause')}
		onclick={onPause}
	>
		{#if paused}
			<svg
				width="0.875rem"
				height="0.875rem"
				viewBox="0 0 24 24"
				fill="currentColor"
				aria-hidden="true"
			>
				<path d="M8 5.5l11 6.5-11 6.5z" />
			</svg>
		{:else}
			<svg
				width="0.875rem"
				height="0.875rem"
				viewBox="0 0 24 24"
				fill="currentColor"
				aria-hidden="true"
			>
				<rect x="6" y="5" width="4" height="14" rx="1.2" /><rect
					x="14"
					y="5"
					width="4"
					height="14"
					rx="1.2"
				/>
			</svg>
		{/if}
		{paused ? $t.rail.resume : $t.rail.pause}
		<span class="shortcut" aria-hidden="true">{pauseKeys}</span>
	</ToolButton>
{/snippet}

<!-- Start and Stop live in the window's one bar, so they stay in the same place while setup,
     captions and transcripts scroll underneath.

     While a start or stop is under way, Start, Rehearse, Stop and Cancel are `aria-disabled` rather
     than `disabled`: a disabled button drops the focus it holds, and the keyboard would be gone
     before the swap above could hand it on. A press is ignored instead, and the style below
     draws them as disabled. -->
<div class="session-controls">
	{#if $isRunning && dictating}
		<ToolButton
			variant="primary"
			size="lg"
			class="stop"
			bind:element={stopEl}
			aria-disabled={busy || undefined}
			aria-busy={busy}
			aria-keyshortcuts={ariaDictateKeys}
			onclick={() => {
				if (!busy) onStop();
			}}
		>
			<svg
				width="0.875rem"
				height="0.875rem"
				viewBox="0 0 24 24"
				fill="currentColor"
				aria-hidden="true"
			>
				<rect x="6" y="6" width="12" height="12" rx="2" />
			</svg>
			{busy ? $t.rail.stopping : $t.dictation.stopAndCopy}
			<span class="shortcut" aria-hidden="true">{dictateKeys}</span>
		</ToolButton>
		<!-- No Pause in a dictation, which is short; the spending guard or the Pause key may have
		     paused it, though. -->
		{#if paused}{@render pauseButton()}{/if}
		{#if onCancelDictate}
			<ToolButton
				variant="ghost"
				size="lg"
				bind:element={cancelDictateEl}
				aria-disabled={busy || undefined}
				onclick={() => {
					if (!busy) onCancelDictate();
				}}
			>
				{$t.dictation.cancel}
			</ToolButton>
		{/if}
	{:else if $isRunning}
		<ToolButton
			variant="danger"
			size="lg"
			class="stop"
			bind:element={stopEl}
			aria-disabled={busy || undefined}
			aria-busy={busy}
			aria-keyshortcuts={ariaKeys}
			onclick={() => {
				if (!busy) onStop();
			}}
		>
			<svg
				width="0.875rem"
				height="0.875rem"
				viewBox="0 0 24 24"
				fill="currentColor"
				aria-hidden="true"
			>
				<rect x="6" y="6" width="12" height="12" rx="2" />
			</svg>
			{busy ? $t.rail.stopping : $run.kind === 'recording' ? $t.recording.stop : $t.rail.stop}
			<span class="shortcut" aria-hidden="true">{keys}</span>
		</ToolButton>
		{@render pauseButton()}
	{:else}
		<ToolButton
			variant="primary"
			size="lg"
			class="start"
			bind:element={startEl}
			disabled={startDisabled && !busy}
			aria-disabled={busy || undefined}
			aria-busy={starting}
			aria-describedby={startReason ? reasonId : undefined}
			aria-keyshortcuts={ariaKeys}
			onclick={() => {
				if (busy) return;
				pressed = 'start';
				onStart();
			}}
		>
			<svg
				width="0.875rem"
				height="0.875rem"
				viewBox="0 0 24 24"
				fill="currentColor"
				aria-hidden="true"
			>
				<path d="M8 5.5l11 6.5-11 6.5z" />
			</svg>
			{starting
				? $t.preflight.start.starting
				: $options.mode === 'translate'
					? $t.preflight.start.translate
					: $options.provider === 'ondevice'
						? $t.preflight.start.demo
						: $t.preflight.start.subtitles}
			<span class="shortcut" aria-hidden="true">{keys}</span>
		</ToolButton>
		<ToolButton
			variant="ghost"
			size="lg"
			title={$options.provider === 'ondevice'
				? $t.preflight.rehearse.demoHint
				: $t.preflight.rehearse.hint}
			aria-describedby="rehearse-hint"
			bind:element={rehearseEl}
			disabled={rehearseDisabled && !busy}
			aria-disabled={busy || undefined}
			aria-busy={rehearsing}
			onclick={() => {
				if (busy) return;
				pressed = 'rehearse';
				onRehearse();
			}}
		>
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
				<path d="M4 9.5h3.5L13 5v14L7.5 14.5H4z" /><path d="M17 8.5l3.5 3.5-3.5 3.5" />
			</svg>
			{rehearsing ? $t.preflight.start.starting : $t.preflight.rehearse.action}
		</ToolButton>
		{#if onDictate}
			<ToolButton
				variant="ghost"
				size="lg"
				title={$options.provider === 'ondevice' ? $t.dictation.demoHint : $t.dictation.hint}
				bind:element={dictateEl}
				disabled={dictateDisabled && !busy}
				aria-disabled={busy || undefined}
				aria-busy={startingDictate}
				aria-keyshortcuts={ariaDictateKeys}
				onclick={() => {
					if (busy) return;
					pressed = 'dictate';
					onDictate();
				}}
			>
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
					<rect x="9" y="3" width="6" height="11" rx="3" />
					<path d="M5 11a7 7 0 0 0 14 0" />
					<path d="M12 18v3M8.5 21h7" />
				</svg>
				{startingDictate ? $t.preflight.start.starting : $t.dictation.action}
			</ToolButton>
		{/if}
		<!-- After the three buttons it holds back. Not a live region: the row that puts it right
		     reports its own changes. -->
		{#if startReason}<p class="reason" id={reasonId}>{startReason}</p>{/if}
	{/if}
</div>

<style>
	/* The buttons are items of the bar itself, so a narrow bar wraps between them rather than
	   around the pair. */
	.session-controls {
		display: contents;
	}
	.reason {
		margin: 0;
		font-size: var(--type-small);
		line-height: var(--leading-snug);
		color: var(--warn-soft);
	}
	/* A busy session action, kept focusable (see the markup), looks as `app.css` draws a
	   disabled button and takes no pointer: no hover, and a click lands on the bar. */
	.session-controls :global(.ui-tool[aria-disabled='true']) {
		opacity: 0.5;
		pointer-events: none;
	}
	/* The key as secondary text: the button's own colour and face, set off by a hairline of
	   that colour so it reads as a note on the action rather than part of its name. The bar
	   drops it when it runs out of room (`OperatorToolbar.svelte`). */
	.shortcut {
		margin-left: var(--space-1);
		padding-left: var(--space-2);
		border-left: 1px solid color-mix(in srgb, currentColor 35%, transparent);
		font-family: var(--font-mono);
		font-size: var(--type-caption);
		font-weight: 500;
		white-space: nowrap;
	}
	/* A contrast theme greys a `disabled` button by itself, but not an `aria-disabled` one. */
	@media (forced-colors: active) {
		.session-controls :global(.ui-tool[aria-disabled='true']) {
			opacity: 1;
			border-color: GrayText;
			color: GrayText;
		}
	}
</style>
