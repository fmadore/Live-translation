<script lang="ts">
	import CaptionAppearance from './CaptionAppearance.svelte';
	import OverlayMoveButton from './OverlayMoveButton.svelte';
	import OverlayNoticeControl from './OverlayNoticeControl.svelte';
	import OverlayPresets from './OverlayPresets.svelte';
	import ToolButton from './ui/ToolButton.svelte';
	import LiveActivity from './LiveActivity.svelte';
	import { displayLanguageName, languageName } from './languages';
	import { locale, localeTag, t } from './i18n';
	import {
		billingChanges,
		detectedLanguages,
		options,
		pauseRequested,
		reportedUsage
	} from './stores';
	import { ledgerCost, runTracks } from './billing';
	import {
		PROVIDER_META,
		engineName,
		formatUsd,
		providerDetectsLanguage,
		spokenLanguageFor
	} from './providers';
	import { secondCaptionLanguageOf, streamCount } from './types';
	import { overlayContext } from './operatorContext';
	import type { SessionClock } from './sessionClock.svelte';

	/** The rail while a session runs: the setup sheet collapses to what it locked in, and what
	 *  can change mid-session — incoming audio, cost, the overlay — takes its place. */
	let {
		clock,
		rehearsing,
		dictating = false,
		usesMic,
		usesSystem
	}: {
		clock: SessionClock;
		/** The run is fed by the bundled sample recording rather than live audio. */
		rehearsing: boolean;
		/** The run is a quick dictation to clipboard (microphone only, no overlay). */
		dictating?: boolean;
		usesMic: boolean;
		usesSystem: boolean;
	} = $props();
	const overlay = overlayContext();

	// The subtitle engines detect the spoken language themselves, so there is nothing to lock.
	// Whisper's, Gemini Transcribe's and OpenAI's subtitles are in the spoken language, when one
	// was chosen; Whisper's translations are in English, the target, like any other translation.
	const second = $derived(dictating ? null : secondCaptionLanguageOf($options));
	const billedOptions = $derived(
		dictating ? { ...$options, secondTargetLanguage: null } : $options
	);
	const spoken = $derived(
		providerDetectsLanguage($options.provider)
			? spokenLanguageFor($options.provider, $options.spokenLanguage, $options.whisperModel)
			: null
	);
	const detectedLabel = $derived.by(() => {
		const codes = [...new Set(Object.values($detectedLanguages).filter((c): c is string => !!c))];
		if (codes.length === 0) return null;
		return codes.map((code) => displayLanguageName(code, $locale)).join(' + ');
	});
	const roomReadsLabel = $derived(
		spoken
			? displayLanguageName(spoken, $locale)
			: providerDetectsLanguage($options.provider)
				? detectedLabel
					? $t.language.detected(detectedLabel)
					: $t.language.auto
				: [$options.targetLanguage, ...(second ? [second] : [])]
						.map((code) => languageName(code, $locale))
						.join(' + ')
	);
	// Every source streams once per caption language, and each stream is billed; shared with
	// the pre-flight checklist's cost row (`streamCount`).
	const billing = $derived(streamCount(usesMic, usesSystem, billedOptions));
	const free = $derived(PROVIDER_META[$options.provider].hourlyRate === null);
</script>

<div class="rail-head">
	<span class="rail-icon" aria-hidden="true">
		<svg
			width="0.875rem"
			height="0.875rem"
			viewBox="0 0 24 24"
			fill="none"
			stroke="currentColor"
			stroke-width="1.75"
			stroke-linecap="round"
		>
			<rect x="4.5" y="10.5" width="15" height="10" rx="2.5" /><path
				d="M8 10.5V8a4 4 0 0 1 8 0v2.5"
			/>
		</svg>
	</span>
	<h2 class="kicker">{$t.rail.locked}</h2>
</div>

<div class="chips">
	<div class="chip">
		<span class="chip-label">{$t.rail.chip.mode}</span>
		<span class="chip-value">{$t.mode[$options.mode]}</span>
	</div>
	<div class="chip">
		<span class="chip-label">{$t.rail.chip.source}</span>
		<span class="chip-value">
			{$options.provider === 'ondevice'
				? $t.source.demo
				: rehearsing
					? $t.source.sample
					: dictating
						? $t.source.microphone
						: $t.source[$options.source]}
		</span>
	</div>
	<div class="chip">
		<!-- Nobody in the room reads a dictation. -->
		<span class="chip-label">
			{!dictating
				? $t.rail.chip.roomReads
				: providerDetectsLanguage($options.provider)
					? $t.rail.step.spokenLanguage
					: $t.usability.language}
		</span>
		<span class="chip-value">{roomReadsLabel}</span>
	</div>
	<div class="chip">
		<span class="chip-label">{$t.rail.chip.engine}</span>
		<span class="chip-value">{engineName($t, $options.provider, $options.whisperModel)}</span>
	</div>
</div>

<p class="rail-note">
	<!-- The target language is fixed at session start (the backend takes it once),
	     so no mid-session F2 promise here — the idle sheet carries the F2 hint. -->
	{#if $pauseRequested}
		<span>{$t.rail.pauseNote}</span>
	{/if}
	{#if $options.provider === 'ondevice'}
		<span>{$t.rail.demoNote}</span>
	{:else if rehearsing}
		<span>{$t.rail.rehearsalNote}</span>
	{:else if dictating}
		<span>{$t.rail.dictationNote}</span>
	{/if}
	{#if !dictating}<span>{$t.rail.lockedNote}</span>{/if}
</p>

<div class="divider"></div>

<div class="rail-section">
	<h2 class="kicker">{$t.rail.arriving}</h2>
	<LiveActivity now={clock.now} microphone={usesMic} system={usesSystem} />
</div>

<!-- A dictation that costs nothing has nothing to say here. -->
{#if !(free && dictating)}
	<div class="cost-card">
		<div class="cost-figures">
			<div class="figure">
				<span class="chip-label">{free ? $t.preflight.cost.title : $t.cost.estimate}</span>
				<span class="figure-value mint">
					{free
						? $t.cost.free
						: formatUsd(
								ledgerCost(
									runTracks(usesMic, usesSystem, billedOptions),
									$options.provider,
									$billingChanges,
									clock.elapsedMs,
									$reportedUsage
								),
								$localeTag
							)}
				</span>
			</div>
			{#if !free}{#each billing.tags as tag (tag)}
					<span class="cost-tag">{$t.cost[tag]}</span>
				{/each}{/if}
		</div>
		<p class="cost-note">{$t.provider.costNote[$options.provider]}</p>
	</div>
{/if}

{#if !dictating}
	<div class="divider"></div>

	<div class="rail-section">
		<CaptionAppearance heading={$t.overlayControls.heading} compact collapsibleStyle>
			{#snippet primaryActions()}
				<div class="overlay-actions">
					<OverlayMoveButton />
					<ToolButton
						variant={overlay.overlayVisible ? 'default' : 'warn'}
						onclick={overlay.toggleOverlayVisible}
					>
						<svg
							width="0.875rem"
							height="0.875rem"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="1.75"
							stroke-linecap="round"
							aria-hidden="true"
						>
							<rect x="2.5" y="4.5" width="19" height="13" rx="2" /><path d="M9 20.5h6" />
							{#if overlay.overlayVisible}<path d="M3.5 20.5l17-17" />{/if}
						</svg>
						{overlay.overlayVisible ? $t.overlayControls.hide : $t.overlayControls.show}
					</ToolButton>
				</div>
				<OverlayPresets />
				<OverlayNoticeControl />
			{/snippet}
		</CaptionAppearance>
	</div>
{/if}

<span class="grow"></span>

<style>
	/* Direct children of the rail's scrolling column keep their height rather than
	   compress, so a short window scrolls instead of clipping text. */
	.kicker,
	.chips,
	.rail-note,
	.cost-card {
		flex: 0 0 auto;
	}

	.chips {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: var(--space-2);
	}
	.chip {
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-card);
		background: var(--surface-0);
		border: 1px solid var(--line);
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
		min-width: 0;
	}
	.chip-label {
		font-size: var(--type-caption);
		font-weight: 500;
		line-height: 1;
		letter-spacing: var(--tracking-caps);
		text-transform: uppercase;
		color: var(--text-muted);
	}
	.chip-value {
		font-size: var(--type-body);
		font-weight: 500;
		line-height: var(--leading-tight);
		color: var(--text-body);
	}
	.rail-note {
		margin: 0;
		font-size: var(--type-small);
		line-height: var(--leading-snug);
		color: var(--text-muted);
	}

	.cost-card {
		padding: var(--space-3) var(--space-4);
		border-radius: var(--radius-card);
		background: var(--surface-0);
		border: 1px solid var(--line);
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}
	.cost-figures {
		display: flex;
		align-items: baseline;
		gap: var(--space-4);
	}
	.figure {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}
	.figure-value {
		font-family: var(--font-mono);
		font-size: var(--type-heading);
		font-weight: 500;
		line-height: 1;
		color: var(--text-body);
		font-variant-numeric: tabular-nums;
	}
	.figure-value.mint {
		color: var(--accent-soft);
	}
	.cost-tag {
		margin-left: auto;
		font-family: var(--font-mono);
		font-size: var(--type-caption);
		font-weight: 500;
		line-height: 1;
		color: var(--text-muted);
	}
	.cost-note {
		margin: 0;
		font-size: var(--type-caption);
		line-height: var(--leading-snug);
		color: var(--text-muted);
		text-wrap: pretty;
	}

	.overlay-actions {
		display: flex;
		gap: var(--space-2);
	}
	.overlay-actions > :global(.ui-tool) {
		flex: 1;
	}
</style>
