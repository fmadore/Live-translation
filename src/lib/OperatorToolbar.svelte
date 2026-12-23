<script lang="ts">
	import type { Snippet } from 'svelte';
	import ToolButton from './ui/ToolButton.svelte';
	import { t } from './i18n';
	import { isRunning, options, sessionStartedAt, sessionState } from './stores';
	import type { SessionState, ZoomState } from './types';

	/** The window's one bar: the session's actions on the left, its state and the settings on
	 *  the right. Windows already prints the app's name in the frame above it, so this bar spends
	 *  its width on the controls instead. */
	let {
		elapsed,
		dictating = false,
		settingsOpen,
		onOpenSettings,
		zoomState,
		zoomOpen,
		onOpenZoom,
		actions
	}: {
		/** The running session's clock, already formatted. */
		elapsed: string;
		/** The running session is a quick dictation to clipboard. */
		dictating?: boolean;
		settingsOpen: boolean;
		onOpenSettings: () => void;
		/** Where sharing captions with Zoom stands; see `zoomCaptions.svelte.ts`. */
		zoomState: ZoomState;
		zoomOpen: boolean;
		onOpenZoom: () => void;
		/** Start and Rehearse, or Stop: in the same bar as the status they change. */
		actions: Snippet;
	} = $props();

	// Not from the catalog: these are CSS class names, not words.
	const stateTone: Record<SessionState, string> = {
		idle: 'neutral',
		connecting: 'warn',
		running: 'live',
		reconnecting: 'warn',
		paused: 'warn',
		error: 'bad'
	};
	// The same tones for sharing with Zoom: a refused link is trouble, a meeting that has not
	// started or a dropped connection is something to keep an eye on.
	const zoomTone: Record<ZoomState, string> = {
		off: '',
		sharing: 'live',
		waiting: 'warn',
		unreachable: 'warn',
		refused: 'bad'
	};
	// Starts with the visible label, so speech control finds the button by the words it shows.
	const zoomLabel = $derived(
		zoomState === 'off' ? $t.zoom.button : $t.zoom.buttonLabel($t.zoom.state[zoomState])
	);
</script>

<header class="toolbar">
	<!-- The app icon's mark (src-tauri/icons/source.svg), cropped to its middle and drawn
	     heavier so it survives 18 px. -->
	<span class="brand" aria-hidden="true">
		<svg
			width="1.125rem"
			height="1.125rem"
			viewBox="128 128 768 768"
			fill="none"
			stroke-width="84"
			stroke-linecap="round"
			stroke-linejoin="round"
		>
			<path
				class="wave"
				d="M184 496 C222 496 232 344 280 344 C330 344 340 648 390 648 C436 648 444 428 486 428 C524 428 530 544 562 544 C586 544 592 496 620 496 L840 496"
			/><path class="line" d="M500 680 L840 680" />
		</svg>
	</span>
	<!-- The window's one h1, which every heading in either column sits under. The frame
	     already shows the name, so it is here for heading navigation only. -->
	<h1 class="sr-only">{$t.app.name}</h1>
	{@render actions()}
	<!-- The state of things and the way to the settings, at the far end as one group, so a bar
	     that wraps moves them together rather than stranding the gear under the Start button. -->
	<div class="end">
		<!-- Sharing with Zoom outlives Stop and Start, so it reports beside the session's state
	     rather than inside it. The dot is the glance; the word beside it is the state, for
	     anyone who cannot tell the colours apart and for a contrast theme, which drops the dot.
	     The mark is a generic captions one: Zoom's logo needs Zoom's written licence. -->
		<ToolButton
			variant="ghost"
			size="sm"
			aria-haspopup="dialog"
			aria-expanded={zoomOpen}
			aria-label={zoomLabel}
			onclick={onOpenZoom}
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
				<rect x="3" y="5" width="18" height="14" rx="2" />
				<path d="M7 11h2M13 11h4M7 15h4M15 15h2" />
			</svg>
			{#if zoomState !== 'off'}<span class="zoom-dot {zoomTone[zoomState]}"></span>{/if}
			{$t.zoom.button}
			{#if zoomState !== 'off'}<span class="zoom-state {zoomTone[zoomState]}">
					{$t.zoom.state[zoomState]}
				</span>{/if}
		</ToolButton>
		<div class="pill {stateTone[$sessionState]}">
			<span class="pill-dot" aria-hidden="true"></span>
			<span class="pill-label">
				{$sessionState === 'running' && dictating
					? $t.state.dictating
					: $sessionState === 'running' && $options.provider === 'ondevice'
						? $t.state.demo
						: $t.state[$sessionState]}
			</span>
			{#if $isRunning && $sessionStartedAt !== null}
				<span class="pill-time">{elapsed}</span>
			{/if}
		</div>
		<!-- Persistent access to caption, reading, history and app preferences: the one control in
	     the bar whose place never depends on what the session is doing. -->
		<ToolButton
			class="icon"
			aria-haspopup="dialog"
			aria-expanded={settingsOpen}
			aria-label={$t.settings.openLabel}
			onclick={onOpenSettings}
		>
			<svg
				width="1rem"
				height="1rem"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.75"
				stroke-linecap="round"
				stroke-linejoin="round"
				aria-hidden="true"
			>
				<circle cx="12" cy="12" r="3" />
				<path
					d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"
				/>
			</svg>
		</ToolButton>
	</div>
</header>

<style>
	/* Sized by its content, not a slot: at 225% the buttons are twice as tall, and when the
	   bar no longer fits on one line it wraps, keeping the status and the gear at the right. */
	.toolbar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-2) var(--space-5);
		background: var(--surface-1);
		/* The pill's state again, across the window. Still, like the pill's dot: the clock and the
		   meters show that time passes, and an endless animation kept a processor busy. */
		border-bottom: 2px solid var(--line);
	}
	.toolbar:has(.pill.live) {
		border-color: var(--accent);
	}
	.toolbar:has(.pill.warn) {
		border-color: var(--warn);
	}
	.toolbar:has(.pill.bad) {
		border-color: var(--danger);
	}
	/* The app icon in miniature, in its own colours whatever the theme, so it rounds by the
	   icon's own proportion (224 of 1024) rather than by a step of the radius scale, and the
	   two read as one shape. */
	.brand {
		width: 1.5rem;
		height: 1.5rem;
		border-radius: 21.875%;
		background: linear-gradient(var(--brand-tile), var(--brand-ground));
		border: 1px solid var(--line-strong);
		display: flex;
		align-items: center;
		justify-content: center;
		flex: 0 0 auto;
	}
	.brand .wave {
		stroke: var(--brand-wave);
	}
	.brand .line {
		stroke: var(--brand-line);
	}
	/* Pushed to the far end, and kept there as one when the bar wraps. */
	.end {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		align-items: center;
		gap: var(--space-3);
		min-width: 0;
		margin-left: auto;
	}
	.zoom-dot {
		width: 7px;
		height: 7px;
		border-radius: 50%;
		flex: none;
	}
	/* Worded like the pill's state, in the colour of the dot beside it. */
	.zoom-state {
		font-size: var(--type-caption);
		font-weight: 600;
		line-height: 1;
		letter-spacing: var(--tracking-caps);
		text-transform: uppercase;
	}
	.zoom-dot.live {
		background: var(--accent);
	}
	.zoom-state.live {
		color: var(--accent-soft);
	}
	.zoom-dot.warn {
		background: var(--warn);
	}
	.zoom-state.warn {
		color: var(--warn-soft);
	}
	.zoom-dot.bad {
		background: var(--danger);
	}
	.zoom-state.bad {
		color: var(--danger-soft);
	}
	.pill {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-1) var(--space-2) var(--space-1) var(--space-2);
		border-radius: var(--radius-pill);
		flex: 0 0 auto;
	}
	.pill-dot {
		width: 7px;
		height: 7px;
		border-radius: 50%;
	}
	/* One weight in every state: a pill that drops to 500 when it is paused or in error reads as
	   less urgent at exactly the moment it is more so. */
	.pill-label {
		font-size: var(--type-caption);
		font-weight: 600;
		line-height: 1;
		letter-spacing: var(--tracking-caps);
		text-transform: uppercase;
	}
	.pill-time {
		font-family: var(--font-mono);
		font-size: var(--type-caption);
		font-weight: 500;
		line-height: 1;
		font-variant-numeric: tabular-nums;
	}
	.pill.neutral {
		background: var(--surface-2);
		border: 1px solid var(--line-strong);
	}
	.pill.neutral .pill-dot {
		background: var(--faint);
	}
	.pill.neutral .pill-label {
		color: var(--text-muted);
	}
	.pill.live {
		background: var(--accent-wash);
		border: 1px solid var(--accent-border);
	}
	.pill.live .pill-dot {
		background: var(--accent);
		box-shadow: var(--accent-glow);
	}
	.pill.live .pill-label,
	.pill.live .pill-time {
		color: var(--accent-soft);
	}
	.pill.live .pill-time {
		font-weight: 600;
	}
	.pill.warn {
		background: var(--warn-wash);
		border: 1px solid var(--warn-border);
	}
	.pill.warn .pill-dot {
		background: var(--warn);
	}
	.pill.warn .pill-label {
		color: var(--warn-soft);
	}
	.pill.bad {
		background: var(--danger-wash);
		border: 1px solid var(--danger-border);
	}
	.pill.bad .pill-dot {
		background: var(--danger);
	}
	.pill.bad .pill-label {
		color: var(--danger-soft);
	}

	/* What goes as the bar narrows, so that its words stay on one line: the printed keys, which
	   are still announced and listed under Settings → App → Keyboard shortcuts, then the
	   drawings. The widths are what the longest bar needs, one whose Start is waiting for
	   something, and French and German need more. In `em`, so a larger text size counts as a
	   narrower window. `toolbar.spec.ts` checks the default and the smallest window. */
	@container window (max-width: 66em) {
		.toolbar :global(.shortcut) {
			display: none;
		}
	}
	@container window (max-width: 78em) {
		.toolbar:is(:lang(fr), :lang(de)) :global(.shortcut) {
			display: none;
		}
	}
	@container window (max-width: 58em) {
		.brand,
		.toolbar :global(.ui-tool:not(.icon) svg) {
			display: none;
		}
	}
	@container window (max-width: 68em) {
		.toolbar:is(:lang(fr), :lang(de)) .brand,
		.toolbar:is(:lang(fr), :lang(de)) :global(.ui-tool:not(.icon) svg) {
			display: none;
		}
	}

	/* Live/idle/error is a dot colour plus a word, and so is sharing with Zoom; only the word
	   survives a contrast theme, so the dots stop pretending to carry state and the pill keeps a
	   visible edge. */
	@media (forced-colors: active) {
		.pill {
			border: 1px solid CanvasText;
		}
		.pill-dot,
		.zoom-dot {
			display: none;
		}
	}
</style>
