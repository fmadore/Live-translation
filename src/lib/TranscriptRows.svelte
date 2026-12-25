<script lang="ts" module>
	import type { Lane, Origin, TargetLanguage, TranscriptLine } from './types';

	/** What tells the language a row's text is in. */
	export interface RowSpeech {
		id: number;
		origin: Origin;
		lane?: Lane;
		/** Recorded with the text, for a session in two languages. */
		language?: TargetLanguage;
		played?: TranscriptLine['played'];
	}
</script>

<script lang="ts">
	import { t } from './i18n';
	import { captionDirection } from './languages';
	import { markerTime, markerTitle, speakerName, type TranscriptItem } from './transcript';

	/** The rows of a transcript: when each paragraph began, who spoke and what was said, with
	 *  the operator's markers as headings between them. The transcript on the stage and a saved
	 *  session in History are the same rows. */
	let {
		items,
		pending = [],
		pendingNoteId,
		reader,
		showOriginal,
		languageOf
	}: {
		items: TranscriptItem[];
		/** The turns still being spoken, oldest first, under the rest. */
		pending?: TranscriptLine[];
		/** The element whose text says that a turn is still being spoken. */
		pendingNoteId?: string;
		/** Text to be read, with its times, rather than a record of what has gone by. */
		reader: boolean;
		/** The original speech under each paragraph. */
		showOriginal: boolean;
		/** The language a row's text is in; undefined when it is not known. */
		languageOf: (row: RowSpeech, pending: boolean) => string | undefined;
	} = $props();

	const speaker = (row: RowSpeech) => speakerName($t.transcript.side, row);
	// A recording's transcript names no speaker, and has no column for them.
	const named = $derived(
		pending.some(speaker) || items.some((i) => i.kind === 'paragraph' && speaker(i.paragraph))
	);
</script>

<!-- The caption text carries the language it is in, as the overlay's does (review U12), so
     Narrator reads it with that language's voice and a right-to-left language lays out as
     one. Unknown — a subtitle engine detecting the language, a recovered line — is `lang=""`
     with the direction taken from the text. So is the original speech, whose language is not
     recorded; it is shown once, under the first language, since the second heard the same.
     The times are left out of a selection, which so copies the words alone. -->
{#snippet row(
	speech: RowSpeech & { text: string; sourceText: string; startMs?: number },
	interim: boolean
)}
	{const language = $derived(languageOf(speech, interim))}
	{const original = $derived(showOriginal && (speech.lane ?? 0) === 0 ? speech.sourceText : '')}
	{#if reader}
		<span class="time">{speech.startMs === undefined ? '' : markerTime(speech.startMs)}</span>
	{/if}
	{#if named}
		<span class="side {speech.played ?? speech.origin}">
			{speaker(speech)}{#if speech.language}<span class="language">
					{speech.language}
				</span>{/if}
		</span>
	{/if}
	<span
		class="text"
		lang={language ?? ''}
		dir={captionDirection(language)}
		data-find={interim ? undefined : `p${speech.id}`}
	>
		{speech.text}{#if interim}<span class="caret" aria-hidden="true"></span>{/if}{#if original}<span
				class="original"
				lang=""
				dir="auto"
				data-find={interim ? undefined : `o${speech.id}`}
			>
				{original}
			</span>{/if}
	</span>
{/snippet}

<ul class={['log', reader && 'reader', named && 'named']}>
	{#each items as item (item.kind === 'marker' ? `m${item.marker.id}` : item.paragraph.id)}
		{#if item.kind === 'marker'}
			<!-- A heading, so a screen reader can move from one talk to the next by heading. -->
			<li class="marker">
				<span class="time">{markerTime(item.marker.atMs)}</span>
				<h3 class="marker-title" data-find="m{item.marker.id}">
					{markerTitle(item.marker, item.number, $t.marker.section)}
				</h3>
			</li>
		{:else}
			<li>{@render row(item.paragraph, false)}</li>
		{/if}
	{/each}
	<!-- Keyed by track: a turn keeps its row while it streams, whatever id it has. -->
	{#each pending as line (`${line.origin}-${line.lane ?? 0}`)}
		<li class="pending" aria-describedby={pendingNoteId}>{@render row(line, true)}</li>
	{/each}
</ul>

<style>
	.log {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}
	li {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.named li {
		grid-template-columns: 4.25em minmax(0, 1fr);
	}
	.reader {
		gap: var(--space-3);
	}
	.reader li {
		grid-template-columns: 3.5em minmax(0, 1fr);
	}
	.reader.named li {
		grid-template-columns: 3.5em 4.25em minmax(0, 1fr);
	}
	/* Two pixels down, so the small label sits on the baseline of the first line of the larger
	   text beside it rather than above it. */
	.time,
	.side {
		padding-top: 2px;
		font-size: var(--type-caption);
		font-weight: 500;
		line-height: var(--leading-body);
		color: var(--text-muted);
	}
	.time {
		font-family: var(--font-mono);
		font-variant-numeric: tabular-nums;
		user-select: none;
	}
	.side {
		letter-spacing: var(--tracking-caps);
		text-transform: uppercase;
	}
	/* The same identity as the live turns: blue is the room, and only the room. The remote side
	   is the default speaker, so it stays neutral. */
	.side.microphone {
		color: var(--room-soft);
	}
	/* With two caption languages the paragraphs alternate, so each names its language under
	   the speaker, as a code: the column is too narrow for a name. */
	.language {
		display: block;
		font-family: var(--font-mono);
		color: var(--text-muted);
	}
	/* Lines short enough to find the start of the next one: in a wide window they ran to three
	   hundred characters. */
	.text {
		max-width: 75ch;
		font-size: var(--type-body);
		line-height: var(--leading-body);
		color: var(--text-muted);
		overflow-wrap: anywhere;
		text-wrap: pretty;
	}
	/* The text being read, not a record of what has gone by: body colour, not muted. */
	.reader .text {
		color: var(--text-body);
	}
	/* Smaller, muted and set off by a rule, so it cannot be taken for the next caption. */
	.original {
		display: block;
		margin-top: var(--space-1);
		padding-inline-start: var(--space-2);
		border-inline-start: 2px solid var(--line-strong);
		font-size: var(--type-small);
		color: var(--text-muted);
	}
	/* A marker divides the log: a rule above, its time in the times' column, and its title in the
	   accent, so a talk's start is found by eye in a long log. */
	li.marker {
		align-items: baseline;
		padding-top: var(--space-2);
		border-top: 1px solid var(--line-strong);
	}
	.marker-title {
		margin: 0;
		font-size: var(--type-body);
		font-weight: 600;
		line-height: var(--leading-body);
		color: var(--accent-soft);
		overflow-wrap: anywhere;
	}
	.reader .marker-title {
		grid-column: 2 / -1;
	}
	.caret {
		display: inline-block;
		width: 3px;
		height: 0.9em;
		background: var(--accent);
		margin-inline-start: var(--space-2);
		vertical-align: -2px;
		animation: blink 1.1s steps(1) infinite;
	}
	@media (prefers-reduced-motion: reduce) {
		.caret {
			animation: none;
		}
	}
</style>
