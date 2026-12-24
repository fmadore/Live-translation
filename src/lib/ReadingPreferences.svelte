<script lang="ts">
	import { t } from './i18n';
	import {
		options,
		overlayHoldSeconds,
		overlayPace,
		overlayCaptionLayout,
		overlayCleanSpeech,
		overlayCaptionWidth,
		overlayShowOriginal
	} from './stores';
	import { overlayContext } from './operatorContext';
	import { isLocalWhisper } from './providers';
	import { HOLD_SECONDS_MAX, HOLD_SECONDS_MIN, LOCAL_HOLD_SECONDS } from './reading';
	import { OVERLAY_WIDTH_MAX, OVERLAY_WIDTH_MIN } from './appearance';
	import CaptionLayoutPicker from './CaptionLayoutPicker.svelte';
	import Field from './ui/Field.svelte';
	import Select from './ui/Select.svelte';
	import Stepper from './ui/Stepper.svelte';
	import Preference from './ui/Preference.svelte';
	import FillerWordList from './FillerWordList.svelte';
	const overlay = overlayContext();
</script>

<div class="reading">
	<div class="layout">
		<h2 class="kicker">{$t.overlayControls.captionLayout}</h2>
		<CaptionLayoutPicker value={$overlayCaptionLayout} onchange={overlay.setCaptionLayout} />
	</div>
	{#if $overlayCaptionLayout === 'compact'}<Stepper
			label={$t.overlayControls.captionWidth}
			value={$overlayCaptionWidth}
			min={OVERLAY_WIDTH_MIN}
			max={OVERLAY_WIDTH_MAX}
			step={2}
			unit="ch"
			decreaseLabel={$t.overlayControls.narrower}
			increaseLabel={$t.overlayControls.wider}
			onchange={overlay.setCaptionWidth}
		/>{/if}
	<Stepper
		label={$t.usability.hold}
		value={$overlayHoldSeconds}
		min={HOLD_SECONDS_MIN}
		max={HOLD_SECONDS_MAX}
		unit="s"
		disabled={$overlayCaptionLayout === 'stable'}
		onchange={overlay.setHoldSeconds}
	/>
	{#if $overlayCaptionLayout === 'stable'}<p class="hint">{$t.usability.holdHint}</p>
	{:else if isLocalWhisper($options.provider)}<p class="hint">
			{$t.usability.holdLocal(LOCAL_HOLD_SECONDS)}
		</p>{/if}
	<Field label={$t.usability.pace}>
		<Select
			value={$overlayPace}
			onchange={(e) => overlay.setPace(e.currentTarget.value === 'steady' ? 'steady' : 'immediate')}
		>
			<option value="immediate">{$t.usability.immediate}</option><option value="steady">
				{$t.usability.steady}
			</option>
		</Select>
	</Field>
	<p class="hint">{$t.usability.paceHint}</p>
	<Preference
		label={$t.overlayControls.cleanSpeech}
		note={$t.overlayControls.cleanSpeechHint}
		checked={$overlayCleanSpeech}
		onchange={overlay.setCleanSpeech}
	/>
	{#if $overlayCleanSpeech}<FillerWordList />{/if}
	<Preference
		label={$t.overlayControls.showOriginal}
		note={$t.overlayControls.showOriginalHint}
		checked={$overlayShowOriginal}
		onchange={overlay.setShowOriginal}
	/>
	{#if $options.provider === 'gemini-transcribe'}<p class="hint">
			{$t.usability.geminiVerbatim}
		</p>{/if}
</div>

<style>
	.reading,
	.layout {
		display: grid;
		gap: var(--space-3);
	}
</style>
