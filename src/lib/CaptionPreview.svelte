<script lang="ts">
	import { t } from './i18n';
	import ToolButton from './ui/ToolButton.svelte';
	import {
		appearance,
		overlayCaptionLayout,
		overlayFontSize,
		overlayPalette,
		overlayCaptionFace
	} from './stores';
	import { captionCssVars } from './captionColour';
	import { matchesPreset, PRESET_IDS, PRESETS } from './appearance';
	import { captionFaceStack } from './captionFont';
	import { overlayContext } from './operatorContext';
	let { part = 'preview' }: { part?: 'presets' | 'preview' } = $props();
	const overlay = overlayContext();
	const vars = $derived(
		Object.entries(captionCssVars($overlayPalette))
			.map(([k, v]) => `${k}:${v}`)
			.join(';')
	);
</script>

{#if part === 'presets'}
	<div class="presets" role="group" aria-label={$t.usability.preset}>
		{#each PRESET_IDS as id (id)}
			<ToolButton
				aria-pressed={matchesPreset($appearance, id)}
				onclick={() => overlay.setAppearance(PRESETS[id])}
			>
				{$t.usability[id]}
			</ToolButton>
		{/each}
	</div>
{:else}
	<div class="preview-section">
		<p class="hint">{$t.usability.previewHint}</p>
		{#each ['bright', 'dark'] as background (background)}
			<div class="slide">
				<p class="hint">{background === 'bright' ? $t.usability.bright : $t.usability.dark}</p>
				<div class={['preview', background === 'bright' && 'bright']} style={vars}>
					<div
						class="sample"
						style:font-family={captionFaceStack($overlayCaptionFace)}
						style:font-size="{$overlayFontSize}px"
						style:text-align={$overlayCaptionLayout === 'stable' ? 'left' : 'center'}
					>
						{$t.usability.sample}
					</div>
				</div>
			</div>
		{/each}
	</div>
{/if}

<style>
	.presets {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.presets > :global(.ui-tool) {
		flex: 1;
	}
	/* Both slides are in view at once in the default window, at the Large room size too: the
	   sample keeps the caption's real size, so its text is short and its frame thin. */
	.preview-section {
		display: grid;
		gap: var(--space-3);
	}
	.slide {
		display: grid;
		gap: var(--space-1);
	}
	.preview {
		padding: var(--space-3);
		background: #111;
		/* An edge, so the slide that matches the window — the dark one in the dark theme, the
		   white one in the light — still reads as a slide rather than as more panel. The
		   hover grey, because the quiet card edge all but vanishes against a white slide. */
		border: 1px solid var(--line-hover);
		overflow: hidden;
		border-radius: var(--radius-control);
	}
	.preview.bright {
		background: #fff;
	}
	.sample {
		color: var(--caption-ink);
		background: var(--caption-scrim);
		padding: var(--space-2) var(--space-3);
		line-height: 1.34;
		font-weight: 600;
		overflow-wrap: anywhere;
		text-shadow:
			0 1px 3px var(--caption-halo-tight),
			0 2px 14px var(--caption-halo-soft);
	}
</style>
