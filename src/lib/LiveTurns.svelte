<script lang="ts">
	import { CAPTION_TAIL_CHARS, tail } from './captionLayout';
	import { locale, t } from './i18n';
	import { captionDirection, displayLanguageName } from './languages';
	import { currentCaptions, runSetup, trackEngines, trackLanguage } from './stores';
	import {
		laneCount,
		trackLane,
		trackOrigin,
		type Caption,
		type Origin,
		type Track
	} from './types';

	/** One caption on screen: a speaker's, in one of the session's languages. */
	interface Line {
		track: Track;
		caption: Caption;
		text: string;
		/** The caption language, or undefined while a subtitle engine detects it. */
		language: string | undefined;
	}
	interface Turn {
		origin: Origin;
		/** What was said, before translation. One text: both languages heard the same speech. */
		source: string;
		/** In the order of the session's languages. */
		lines: Line[];
	}

	// The speakers currently on screen, least-recently-updated first (newest at the bottom), and
	// each once: captioned in two languages, a speaker has two captions under one name.
	// A turn streams until it completes, which in continuous speech can be many minutes, and it
	// is laid out again at display size on every interim. Only its newest part is shown, to the
	// same bound the overlay keeps; the transcript below holds every word.
	const turns = $derived.by(() => {
		const bySpeaker = new Map<Origin, Turn>();
		for (const track of Object.keys($currentCaptions) as Track[]) {
			const caption = $currentCaptions[track];
			if (!caption) continue;
			const origin = trackOrigin(track);
			const turn = bySpeaker.get(origin) ?? { origin, source: '', lines: [] };
			const line = {
				track,
				caption,
				text: tail(caption.text, CAPTION_TAIL_CHARS),
				language: trackLanguage($runSetup, track, $trackEngines) ?? caption.detectedLanguage
			};
			if (trackLane(track) === 0) {
				turn.source = tail(caption.sourceText, CAPTION_TAIL_CHARS);
				turn.lines.unshift(line);
			} else turn.lines.push(line);
			// Taken out and put back, so the speaker stands where the later caption does.
			bySpeaker.delete(origin);
			bySpeaker.set(origin, turn);
		}
		return [...bySpeaker.values()];
	});
	const demo = $derived($runSetup.provider === 'ondevice');
	// With two caption languages, each caption says which it is.
	const dual = $derived(laneCount($runSetup) === 2);
</script>

<div class="stage-head">
	<h2 class="kicker">{$t.stage.onScreen}</h2>
	<span class="stretch"></span>
	<span class="stage-note">
		{turns.length > 1 ? $t.stage.twoSpeakers : $t.stage.newestLast}
	</span>
</div>

{#if turns.length}
	<div class="turns">
		{#each turns as turn (turn.origin)}
			<article class="turn">
				<div class="turn-who">
					<span class="origin-chip {turn.origin}">
						{demo ? $t.stage.origin.demo : $t.stage.origin[turn.origin]}
					</span>
					<span class="origin-sub">
						{demo ? $t.stage.originSub.demo : $t.stage.originSub[turn.origin]}
					</span>
				</div>
				<!-- Each caption carries its language, as the overlay's does (review U12): Narrator reads
			     it with that language's voice, and a right-to-left language lays out as one.
			     Unknown is `lang=""` with the direction taken from the text; so is the original
			     speech, which is in a language this window is not told. -->
				<div class="turn-text">
					{#if turn.source}
						<p class="turn-source" lang="" dir="auto">{turn.source}</p>
					{/if}
					{#each turn.lines as line (line.track)}
						{#if dual && line.language}
							<span class="turn-language">{displayLanguageName(line.language, $locale)}</span>
						{/if}
						<p
							class="turn-caption"
							class:live={!line.caption.final}
							lang={line.language ?? ''}
							dir={captionDirection(line.language)}
						>
							{line.text}{#if !line.caption.final}<span class="caret"></span>{/if}
						</p>
					{/each}
				</div>
			</article>
		{/each}
	</div>
{:else}
	<p class="hint stage-hint">
		{$runSetup.mode === 'translate'
			? $t.stage.waitingTranslation
			: demo
				? $t.stage.waitingDemo
				: $t.stage.waitingSubtitles}
	</p>
{/if}

<style>
	/* Direct children of the stage's scrolling column: they keep their height rather than
	   compress, so a short window scrolls instead of clipping text. */
	.stage-head,
	.turns,
	.stage-hint,
	.kicker {
		flex: 0 0 auto;
	}
	.stage-head {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}
	.stretch {
		flex: 1;
		height: 1px;
		background: var(--line);
	}
	.stage-note {
		font-size: var(--type-small);
		line-height: 1;
		color: var(--text-muted);
	}
	.stage-hint {
		margin-top: var(--space-5);
		font-size: var(--type-body);
	}
	.turns {
		display: flex;
		flex-direction: column;
		margin-top: var(--space-2);
	}
	.turn {
		display: grid;
		/* 96px at 100%; in `em` so the origin chip and its timestamp keep their gutter
		   instead of wrapping into the caption when the text grows. */
		grid-template-columns: 6em minmax(0, 1fr);
		gap: var(--space-4);
		padding: var(--space-5) 0;
		border-bottom: 1px solid var(--line);
	}
	.turn-who {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		padding-top: var(--space-1);
	}
	.origin-chip {
		align-self: flex-start;
		font-size: var(--type-caption);
		font-weight: 600;
		line-height: 1;
		letter-spacing: var(--tracking-caps);
		text-transform: uppercase;
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-control);
	}
	/* Neutral, so mint keeps one meaning in this window — live, primary, on — and the room
	   keeps its blue. Two speakers still read as two: one tinted, one plain. */
	.origin-chip.system {
		color: var(--text-secondary);
		background: var(--surface-2);
	}
	.origin-chip.microphone {
		color: var(--room-soft);
		background: var(--room-chip);
	}
	.origin-sub {
		font-family: var(--font-mono);
		font-size: var(--type-caption);
		line-height: 1;
		color: var(--text-muted);
	}
	.turn-text {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}
	.turn-language {
		font-size: var(--type-caption);
		line-height: 1;
		color: var(--text-muted);
	}
	.turn-caption + .turn-language {
		margin-top: var(--space-2);
	}
	/* Lines short enough to find the start of the next one, each text by its own letters. */
	.turn-source {
		max-width: 80ch;
		margin: 0;
		font-size: var(--type-body);
		line-height: var(--leading-body);
		color: var(--text-muted);
		text-wrap: pretty;
	}
	.turn-caption {
		max-width: 60ch;
		margin: 0;
		font-size: var(--type-display);
		font-weight: 600;
		line-height: 1.3;
		letter-spacing: -0.015em;
		color: var(--text-secondary);
		text-wrap: pretty;
	}
	.turn-caption.live {
		color: var(--text-bright);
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
