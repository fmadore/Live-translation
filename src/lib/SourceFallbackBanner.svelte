<script lang="ts">
	import { engineName } from './providers';
	import { languageName } from './languages';
	import { locale, t } from './i18n';
	import ToolButton from './ui/ToolButton.svelte';
	import type { FallbackOffer } from './sourceFallback.svelte';
	import type { Origin, Provider } from './types';

	let {
		offer,
		origins,
		from,
		reconnecting,
		reason,
		switching,
		onContinue,
		onDismiss
	}: {
		/** What continuing would do: Whisper's task, and what it changes for the room. */
		offer: FallbackOffer;
		/** The sources waiting, in the order they are continued. */
		origins: readonly Origin[];
		/** The engine each source was on. */
		from: (origin: Origin) => Provider;
		/** Whether a source is waiting because it is still reconnecting. */
		reconnecting: (origin: Origin) => boolean;
		/** Why it ended, as the status line words it, or empty. */
		reason: (origin: Origin) => string;
		switching: boolean;
		onContinue: () => void;
		/** Not now: leave the sources as they are, ending a run nothing else keeps going. */
		onDismiss: () => void;
	} = $props();

	const noteId = $props.id();
	// The consequence is on the button, before the click: the audience's overlay changes
	// language (decision 4).
	const spoken = $derived(offer.note !== null && offer.note.kind !== 'keepsEnglish');
	const note = $derived.by(() => {
		const n = offer.note;
		if (!n) return '';
		if (n.kind === 'keepsEnglish') return $t.fallback.keepsEnglish;
		if (n.kind === 'modelCannotTranslate')
			return $t.fallback.modelCannotTranslate($t.whisper.names[n.model]);
		return $t.fallback.cannotTranslate(
			engineName($t, offer.to, offer.model),
			languageName(n.language, $locale)
		);
	});
	const anyEnded = $derived(origins.some((origin) => !reconnecting(origin)));

	/** What happened to `origin`, said of `source`: the source itself, or both of them. */
	function sentence(origin: Origin, source: string) {
		const said = reconnecting(origin) ? $t.fallback.reconnecting : $t.fallback.ended;
		const why = reason(origin);
		return said(source, $t.provider.vendor[from(origin)]) + (why ? ` ${why}.` : '');
	}
	// Two sources that stopped alike, as they do when the engine is what failed, are one event.
	const alike = $derived(
		origins.length > 1 && new Set(origins.map((origin) => sentence(origin, ''))).size === 1
	);
	const messages = $derived(
		alike
			? [sentence(origins[0], $t.fallback.both)]
			: origins.map((origin) => sentence(origin, $t.source[origin]))
	);
	const describes = $derived(
		[note, origins.length > 1 && !alike ? $t.fallback.bothSources : ''].filter(Boolean).join(' ')
	);
</script>

<section class={['source-fallback', anyEnded && 'ended']} aria-label={$t.fallback.region}>
	{#each messages as message (message)}
		<p class="message">{message}</p>
	{/each}
	{#if describes}<p class="hint" id={noteId}>{describes}</p>{/if}
	<ToolButton
		variant="primary"
		disabled={switching}
		aria-describedby={describes ? noteId : undefined}
		onclick={onContinue}
	>
		{switching
			? $t.fallback.switching
			: spoken
				? $t.fallback.spoken
				: $t.fallback.whisper(engineName($t, offer.to, offer.model))}
	</ToolButton>
	<ToolButton disabled={switching} onclick={onDismiss}>{$t.fallback.notNow}</ToolButton>
</section>

<style>
	.source-fallback {
		padding: var(--space-3) var(--space-5);
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2);
		background: var(--warn-wash);
		border-bottom: 1px solid var(--warn-border);
	}
	.source-fallback.ended {
		background: var(--danger-wash);
		border-bottom-color: var(--danger-border);
	}
	.source-fallback p {
		flex-basis: 100%;
		margin: 0;
	}
	.message {
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--text-body);
	}
	.source-fallback > :global(.ui-tool) {
		flex: 0 0 auto;
	}
</style>
