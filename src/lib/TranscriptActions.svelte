<script lang="ts">
	import { get } from 'svelte/store';
	import { isTauri } from './tauri';
	import { recovery, recoveryFailure } from './recovery';
	import { historyEnabled, historyError } from './history';
	import { t } from './i18n';
	import { asStatus, describeError, type AppError } from './errors';
	import {
		clearTranscript as clearTranscriptStore,
		hasInFlightLines,
		inFlightLines,
		recoveryEnabled,
		run,
		savedPath,
		transcriptDirty
	} from './stores';
	import { TRANSCRIPT_WARN_LINES } from './document';
	import { exportFormat, canExportFormat, leavesMarkersOut } from './exportFormat';
	import { saveTranscriptDocument, transcriptDocument } from './saveDocument';
	import {
		hasTranscriptTiming,
		recentLines,
		recentMarkers,
		type TranscriptFormat
	} from './transcript';
	import type { TranscriptLine, TranscriptMarker } from './types';
	import { ariaKeyShortcut } from './shortcuts';
	import ConfirmButton from './ui/ConfirmButton.svelte';
	import Select from './ui/Select.svelte';
	import ToolButton from './ui/ToolButton.svelte';
	import ExportFormatSelect from './ExportFormatSelect.svelte';
	import ExportOptions from './ExportOptions.svelte';
	import AddMarker from './AddMarker.svelte';

	/** The transcript's toolbar and the notes under it: its state, Copy, Save, Clear, and what
	 *  each of them last did. The log itself is `TranscriptLog`. */
	let {
		transcript,
		markers = [],
		live,
		bilingual,
		onError,
		reader = false,
		findOpen = false,
		onFind,
		markerRequest = 0
	}: {
		transcript: TranscriptLine[];
		/** The operator's markers, which Copy takes with the lines they fall among. */
		markers?: readonly TranscriptMarker[];
		/** A session is running, so Copy takes the turns still being spoken with the log, and
		 *  markers can be added. */
		live: boolean;
		/** The stage's transcript reader is showing, which is where Find works. */
		reader?: boolean;
		findOpen?: boolean;
		/** Open the find bar over the log. */
		onFind?: () => void;
		/** Changes each time the window asks for a marker (the shortcut). */
		markerRequest?: number;
		/** The log has original speech to include (`hasOriginalSpeech`), worked out once by the
		 *  panel, which needs it too. The option is offered only then: subtitles have none. */
		bilingual: boolean;
		onError: (message: string | AppError) => void;
	} = $props();

	const desktop = isTauri();
	// While captions run the toolbar keeps to what is used mid-session, a marker and Copy, and
	// folds the rest under Export. Idle, saving is the next thing to do, so it is all in view.
	let exportOpen = $state(false);
	let exportEl = $state<HTMLButtonElement | null>(null);
	const exportId = $props.id();
	function closeOnEscape(event: KeyboardEvent) {
		if (event.key !== 'Escape') return;
		event.preventDefault();
		event.stopPropagation();
		exportOpen = false;
		exportEl?.focus();
	}
	// A session starts with it folded, whatever the last one left.
	$effect(() => {
		if (!live) exportOpen = false;
	});
	let saving = $state(false);
	// The export format is a stored preference (`exportFormat.ts`), not this component's
	// state, so the quit prompt's Save and the history view use the same one.
	// One pass over the log for both the timed export formats and Copy's time window.
	const hasContent = $derived(transcript.length > 0 || markers.length > 0);
	const timed = $derived(hasTranscriptTiming(transcript));
	const missingTiming = $derived(
		!canExportFormat($exportFormat, timed, !transcript.length && markers.length > 0)
	);
	/** What the chosen format cannot do with this transcript: be saved in at all, or keep its
	 *  markers. The second only says what Save would leave out, so it is there when Save is. */
	const formatNote = $derived.by(() => {
		if (missingTiming && hasContent)
			return transcript.length ? $t.transcript.noTiming : $t.transcript.markersNeedFormat;
		const canSave = !live || exportOpen;
		return canSave && leavesMarkersOut($exportFormat, markers.length)
			? $t.transcript.markersLeftOut
			: '';
	});
	// Clear throws away unsaved text, so when there is any it asks once rather than acting on
	// the first click. New captions withdraw the question — the log the operator was about to
	// throw away is no longer the log in front of them — so it is derived from the transcript,
	// and only the click that asks sets it.
	let confirmingClear = $derived.by(() => {
		void transcript.length;
		void markers.length;
		return false;
	});

	// Copy takes the end of the conversation for an assistant or a chat (issue #124), and all of a
	// recording, whose end is no more recent than the rest. A time window needs every line placed
	// on the timeline; a recovered log without timing is copied whole.
	const COPY_WINDOWS = [5, 10, 30, 0] as const;
	const ofRecording = $derived($run.kind === 'recording');
	let copyMinutes = $derived<(typeof COPY_WINDOWS)[number]>(ofRecording ? 0 : 10);
	const copyWindow = $derived(timed ? copyMinutes : 0);
	let copying = $state(false);
	let copyNotice = $state('');
	let noticeTimer: ReturnType<typeof setTimeout> | undefined;
	$effect(() => () => clearTimeout(noticeTimer));

	// What a screen reader hears after a save. Empty while there is nothing new to report, so
	// the region stays silent between saves.
	const saveAnnouncement = $derived(
		$savedPath && !$transcriptDirty ? $t.transcript.savedAnnouncement($savedPath) : ''
	);

	// Background saving that keeps failing says so here for as long as it lasts (review U3):
	// the status line words a spool failure once, and the next status overwrites it, and a
	// history failure was shown only in Settings. Each is the failure as last caught, so the
	// tooltip carries its detail.
	const spoolFailing = $derived($recoveryEnabled && !!$recoveryFailure);
	const historyFailing = $derived($historyEnabled && !!$historyError);

	// Nothing is ever dropped (issue #25), but a log this long is a session worth putting on
	// disk before something else decides for the operator.
	const veryLong = $derived(transcript.length >= TRANSCRIPT_WARN_LINES);

	async function copy() {
		if (copying) return;
		copying = true;
		clearTimeout(noticeTimer);
		copyNotice = '';
		try {
			// Newest first, like the log: the turns still being spoken are the newest text. Read
			// here, once, rather than subscribed to: they change with every caption delta.
			const pending = live ? get(inFlightLines) : [];
			const lines = [...pending].reverse().concat(transcript);
			const excerpt = copyWindow ? recentLines(lines, copyWindow * 60_000) : lines;
			const marks = copyWindow ? recentMarkers(lines, markers, copyWindow * 60_000) : markers;
			await navigator.clipboard.writeText(transcriptDocument(excerpt, marks, 'text', new Date()));
			copyNotice = $t.transcript.copied(copyWindow);
			noticeTimer = setTimeout(() => (copyNotice = ''), 4000);
		} catch (error) {
			onError(asStatus(error));
		} finally {
			copying = false;
		}
	}

	async function save(format: TranscriptFormat) {
		if (!hasContent || saving) return;
		saving = true;
		try {
			await saveTranscriptDocument(format);
		} catch (error) {
			onError(asStatus(error));
		} finally {
			saving = false;
		}
	}

	function clearNow() {
		confirmingClear = false;
		clearTranscriptStore();
		// The spool covered exactly the text just discarded, so it goes with it.
		if (desktop) void recovery.clear().catch(() => {});
	}

	function askOrClear() {
		if ($transcriptDirty) {
			confirmingClear = true;
			return;
		}
		clearNow();
	}
</script>

{#snippet exportTools()}
	<ExportOptions {bilingual} {timed} disabled={saving} />
	<div class="save">
		<ExportFormatSelect compact disabled={saving} />
		<ToolButton
			variant="ghost"
			size="sm"
			disabled={!desktop || !hasContent || saving || missingTiming}
			aria-busy={saving}
			onclick={() => save($exportFormat)}
		>
			{$t.transcript.saveAs}
		</ToolButton>
	</div>
	<ConfirmButton
		variant="danger"
		idleVariant="ghost"
		size="sm"
		confirming={confirmingClear}
		label={$t.transcript.clear}
		confirmLabel={$t.transcript.confirmClear}
		cancelLabel={$t.history.cancel}
		disabled={!hasContent || saving}
		cancelDisabled={saving}
		onask={askOrClear}
		onconfirm={clearNow}
		oncancel={() => (confirmingClear = false)}
	/>
{/snippet}

<div class="head">
	<div class="title">
		<h2 class="kicker">{$t.transcript.heading}</h2>
		<span class="count">{$t.transcript.lines(transcript.length)}</span>
		<!-- The whole point of the badge: on screen, a transcript that exists only in memory
	     looks exactly like one that is on disk. -->
		{#if hasContent}
			<span class={['state', $transcriptDirty && 'unsaved']} data-testid="save-state">
				{$transcriptDirty ? $t.transcript.unsaved : $t.transcript.saved}
			</span>
		{/if}
		{#if spoolFailing}<span class="state failing" title={describeError($recoveryFailure, $t)}>
				{$t.transcript.recoveryFailing}
			</span>{/if}
		{#if historyFailing}<span class="state failing" title={describeError($historyError, $t)}>
				{$t.transcript.historyFailing}
			</span>{/if}
	</div>
	<!-- Two groups, so that a window too narrow for one line moves each under the heading whole,
	     rather than leaving a button or two behind. -->
	<div class="tools">
		<!-- A marker notes the moment something is said, and a recording is read faster than that. -->
		{#if live && $run.kind !== 'recording'}
			<AddMarker request={markerRequest} count={markers.length} />
		{/if}
		{#if reader && onFind}
			<ToolButton
				variant="ghost"
				size="sm"
				aria-expanded={findOpen}
				aria-keyshortcuts={ariaKeyShortcut('find')}
				onclick={onFind}
			>
				{$t.transcript.find.open}
			</ToolButton>
		{/if}
	</div>
	<div class="tools">
		<div class="copy">
			<!-- Shows the window Copy will actually use: the whole log when it has no timing. -->
			<Select
				compact
				aria-label={$t.transcript.copyRange}
				value={String(copyWindow)}
				disabled={copying || !timed}
				onchange={(e) => (copyMinutes = Number(e.currentTarget.value) as typeof copyMinutes)}
			>
				{#each COPY_WINDOWS as minutes (minutes)}
					<option value={String(minutes)}>{$t.transcript.copyWindow(minutes)}</option>
				{/each}
			</Select>
			<ToolButton
				variant="ghost"
				size="sm"
				disabled={(!hasContent && !(live && $hasInFlightLines)) || copying}
				aria-busy={copying}
				onclick={copy}
			>
				{$t.transcript.copy}
			</ToolButton>
			<!-- Floats under Copy for its few seconds rather than taking a row above the log, which
			     pushed the log down and pulled it back up. -->
			{#if copyNotice}<p class="copied" aria-hidden="true">{copyNotice}</p>{/if}
		</div>
		{#if live}
			<ToolButton
				variant="ghost"
				size="sm"
				bind:element={exportEl}
				aria-expanded={exportOpen}
				aria-controls={exportOpen ? exportId : undefined}
				onclick={() => (exportOpen = !exportOpen)}
			>
				{$t.transcript.exportMenu}
				<svg
					class={['chevron', exportOpen && 'open']}
					width="0.75rem"
					height="0.75rem"
					viewBox="0 0 24 24"
					fill="none"
					stroke="currentColor"
					stroke-width="2"
					stroke-linecap="round"
					stroke-linejoin="round"
					aria-hidden="true"
				>
					<path d="m6 9 6 6 6-6" />
				</svg>
			</ToolButton>
		{:else}
			{@render exportTools()}
		{/if}
	</div>
	{#if live && exportOpen}
		<!-- A row of its own under the toolbar, as the marker's field is. -->
		<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape puts the row away.) -->
		<div
			class="export-row"
			id={exportId}
			role="group"
			aria-label={$t.transcript.exportMenu}
			onkeydown={closeOnEscape}
		>
			{@render exportTools()}
		</div>
	{/if}
</div>
<!-- The two notes below are statuses that stay in the DOM and change only their text — a live
     region inserted together with its text is often missed. Empty, they take no room. -->
<p class="hint live-slot" role="status">
	{formatNote}
</p>

<!-- The announcement lives in its own always-present region — a live region created at the
     same moment as its text is routinely missed, and this one is out of flow, so it costs
     the layout nothing between saves. The visible lines below repeat it for the eye. -->
<p class="sr-only" role="status">{saveAnnouncement}</p>
<!-- The same arrangement for Copy, which a screen reader otherwise does not hear at all. -->
<p class="sr-only" role="status">{copyNotice}</p>
<!-- History saving that starts failing, said once. A failing recovery copy needs no region of
     its own: its first failure reaches the window's status line, which is one already. -->
<p class="sr-only" role="status">{historyFailing ? $t.transcript.historyFailing : ''}</p>
{#if $savedPath && !$transcriptDirty}
	<p class="saved" aria-hidden="true">{$t.transcript.savedTo} <code>{$savedPath}</code></p>
{:else if $savedPath}
	<p class="hint" aria-hidden="true">
		{$t.transcript.staleBefore} <code>{$savedPath}</code>
		{$t.transcript.staleAfter}
	</p>
{/if}

<p class="warn live-slot" role="status">
	{#if veryLong && $transcriptDirty}{$t.transcript.longSession(TRANSCRIPT_WARN_LINES)}{/if}
</p>

<style>
	/* Wraps rather than squeezing its buttons below their labels at a large text size. */
	.head {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: var(--space-3);
	}
	/* Takes the slack, so the tools sit together at the right, on this line or the next. */
	.title {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
		margin-right: auto;
	}
	.count {
		font-family: var(--font-mono);
		font-size: var(--type-caption);
		line-height: 1;
		color: var(--text-muted);
		font-variant-numeric: tabular-nums;
	}
	.state {
		font-size: var(--type-caption);
		font-weight: 600;
		line-height: 1;
		letter-spacing: var(--tracking-caps);
		text-transform: uppercase;
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-control);
		color: var(--accent-soft);
		background: var(--accent-chip);
	}
	.state.unsaved,
	.state.failing {
		color: var(--warn-soft);
		background: var(--warn-chip);
	}
	.saved {
		margin: 0;
		font-size: var(--type-small);
		color: var(--accent-soft);
		word-break: break-all;
	}

	.saved code,
	.hint code {
		font-family: var(--font-mono);
		font-size: var(--type-caption);
	}
	.hint {
		margin: 0;
		font-size: var(--type-body);
		line-height: var(--leading-body);
		color: var(--text-muted);
		word-break: break-word;
	}
	.warn {
		margin: 0;
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-control);
		border: 1px solid var(--warn-border);
		background: var(--warn-wash);
		color: var(--warn-soft);
		font-size: var(--type-small);
		line-height: var(--leading-body);
		text-wrap: pretty;
	}

	.tools {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: var(--space-2) var(--space-3);
	}
	.chevron {
		color: var(--text-muted);
		transition: transform 140ms ease;
	}
	.chevron.open {
		transform: rotate(180deg);
	}
	@media (prefers-reduced-motion: reduce) {
		.chevron {
			transition: none;
		}
	}
	.export-row {
		flex-basis: 100%;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: var(--space-2) var(--space-3);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-1);
	}
	.save {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}
	.copy {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}
	.copied {
		position: absolute;
		top: calc(100% + var(--space-1));
		right: 0;
		z-index: 1;
		margin: 0;
		padding: var(--space-1) var(--space-2);
		white-space: nowrap;
		font-size: var(--type-small);
		color: var(--accent-soft);
		background: var(--surface-2);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-flyout);
		pointer-events: none;
	}
</style>
