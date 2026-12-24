<script lang="ts">
	import LevelMeter from '../LevelMeter.svelte';
	import SystemCapturePicker from '../SystemCapturePicker.svelte';
	import Preference from '../ui/Preference.svelte';
	import ToolButton from '../ui/ToolButton.svelte';
	import Field from '../ui/Field.svelte';
	import Select from '../ui/Select.svelte';
	import { t } from '../i18n';
	import { micLevel, options, systemLevel } from '../stores';
	import { preflightContext } from '../operatorContext';
	import type { RecordingController } from '../recordingController.svelte';
	import type { SetupActions } from '../setupActions';

	/** Step 02: where the audio comes from — the room, the computer's sound, or both — with the
	 *  devices for each and their meters; or a recording, which starts a run of its own. */
	let {
		actions,
		recording,
		locked,
		browserMode,
		usesMic,
		usesSystem
	}: {
		actions: SetupActions;
		recording: RecordingController;
		locked: boolean;
		browserMode: boolean;
		usesMic: boolean;
		usesSystem: boolean;
	} = $props();
	const preflight = preflightContext();
	// Only then are applications listed: see `SystemCapturePicker`.
	const applicationCapture = $derived(usesSystem && $options.systemCapture?.kind === 'application');

	// The button shows itself busy only for the refresh it asked for. Changing mode or engine
	// re-lists devices too, and that quick background pass used to flash its label.
	let refreshAsked = $state(false);
	async function refreshDevices() {
		refreshAsked = true;
		try {
			await Promise.all([
				preflight.refresh(),
				applicationCapture ? preflight.refreshApplications() : undefined
			]);
		} finally {
			refreshAsked = false;
		}
	}
</script>

<section class="rail-section">
	<div class="step-head">
		<span class="step-no">02</span>
		<h2 class="kicker">{$t.rail.step.whereFrom}</h2>
		<!-- The lists follow the system by themselves; this is for a device that was missed. -->
		{#if $options.provider !== 'ondevice'}
			<ToolButton
				class="icon refresh"
				aria-label={refreshAsked ? $t.devices.refreshing : $t.devices.refresh}
				title={$t.devices.refresh}
				disabled={browserMode || refreshAsked}
				aria-busy={refreshAsked}
				onclick={refreshDevices}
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
					<path d="M20 11a8 8 0 0 0-14.3-4L3.5 9.5M3.5 4.5v5h5" /><path
						d="M4 13a8 8 0 0 0 14.3 4l2.2-2.5M20.5 19.5v-5h-5"
					/>
				</svg>
			</ToolButton>
		{/if}
	</div>
	<div class="tiles">
		<button
			class="tile ui-card"
			disabled={locked}
			aria-pressed={$options.source === 'microphone'}
			onclick={() => actions.setSource('microphone')}
		>
			<svg
				width="1.125rem"
				height="1.125rem"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.75"
				stroke-linecap="round"
				aria-hidden="true"
			>
				<rect x="9" y="2.5" width="6" height="11" rx="3" /><path
					d="M5.5 11.5a6.5 6.5 0 0 0 13 0"
				/><path d="M12 18v3.5" />
			</svg>
			<span>{$options.provider === 'ondevice' ? $t.source.demo : $t.source.microphone}</span>
		</button>
		<button
			class="tile ui-card"
			disabled={locked || $options.provider === 'ondevice'}
			aria-pressed={$options.source === 'system'}
			onclick={() => actions.setSource('system')}
		>
			<svg
				width="1.125rem"
				height="1.125rem"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.75"
				stroke-linecap="round"
				stroke-linejoin="round"
				aria-hidden="true"
			>
				<path d="M4 9.5h3.5L13 5v14L7.5 14.5H4z" /><path d="M16.5 9.2a4.2 4.2 0 0 1 0 5.6" />
			</svg>
			<span>{$t.source.system}</span>
		</button>
		<button
			class="tile ui-card"
			disabled={locked || $options.provider === 'ondevice'}
			aria-pressed={$options.source === 'both'}
			onclick={() => actions.setSource('both')}
		>
			<svg
				width="1.125rem"
				height="1.125rem"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.75"
				stroke-linecap="round"
				aria-hidden="true"
			>
				<path d="M3.5 6.5h4.5L12 12l4 5.5h4.5M3.5 17.5h4.5L12 12" />
			</svg>
			<span>{$t.source.both}</span>
		</button>
	</div>
	{#if usesSystem || $options.provider === 'ondevice'}
		<p class="hint">
			{$options.provider === 'ondevice'
				? $t.rail.demoSourceHint
				: applicationCapture
					? $t.applications.hint
					: $t.rail.sourceHint}
		</p>
	{/if}

	{#if usesMic && $options.provider !== 'ondevice'}
		<Field label={$t.rail.micDevice}>
			<Select
				disabled={locked}
				value={$options.micDeviceId ?? ''}
				onchange={(e) => {
					preflight.invalidateAudioTest();
					$options = {
						...$options,
						micDeviceId: e.currentTarget.value || null,
						micDeviceName: null
					};
				}}
			>
				<!-- With no input at all there is no default to fall back on either: say so here
				     rather than only once Start fails. -->
				<option value="">
					{preflight.devicesLoaded && preflight.microphones.length === 0
						? $t.rail.noMicrophone
						: $t.rail.systemDefault}
				</option>
				{#if $options.micDeviceId && !preflight.microphones.some((d) => d.id === $options.micDeviceId)}
					<!-- Not "missing" before the first list has even arrived: that flashed at launch. -->
					<option value={$options.micDeviceId}>
						{preflight.devicesLoaded ? $t.devices.missing : '…'}
					</option>
				{/if}
				{#each preflight.microphones as dev (dev.id)}
					<option value={dev.id}>
						{dev.isDefault ? $t.rail.isDefault(dev.name) : dev.name}
					</option>
				{/each}
			</Select>
		</Field>
	{/if}

	{#if usesSystem && $options.provider !== 'ondevice'}
		<SystemCapturePicker
			{locked}
			outputs={preflight.outputs}
			devicesLoaded={preflight.devicesLoaded}
			applications={preflight.applications}
			supported={preflight.applicationCaptureSupported}
			refresh={preflight.refreshApplications}
			changed={preflight.invalidateAudioTest}
		/>
	{/if}
	{#if $options.source === 'both' && $options.provider !== 'ondevice'}
		<Preference
			label={$t.rail.dropMicEcho}
			note={$t.rail.dropMicEchoNote}
			checked={$options.dropMicEcho === true}
			disabled={locked}
			onchange={(on) => ($options = { ...$options, dropMicEcho: on })}
		/>
	{/if}
	<div class="meters">
		{#if usesMic}
			<LevelMeter
				level={$micLevel}
				label={$options.provider === 'ondevice' ? $t.source.demo : $t.source.microphone}
			/>
		{/if}
		{#if usesSystem}
			<LevelMeter level={$systemLevel} label={$t.stage.origin.system} />
		{/if}
	</div>
	<ToolButton
		variant="ghost"
		size="sm"
		class="open-recording"
		aria-haspopup="dialog"
		disabled={locked || browserMode}
		aria-busy={recording.choosing}
		onclick={() => void recording.choose()}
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
			<path d="M13.5 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8.5z" />
			<path d="M13.5 3v5.5H19M9 14v2M12 12.5v5M15 14v2" />
		</svg>
		{recording.choosing ? $t.recording.opening : $t.recording.open}
	</ToolButton>
</section>

<style>
	/* Direct children of the rail's scrolling column keep their height rather than
	   compress, so a short window scrolls instead of clipping text. */
	.kicker {
		flex: 0 0 auto;
	}

	/* In the heading's line without making it any taller. */
	.step-head > :global(.refresh) {
		margin: -8px 0 -8px auto;
	}

	/* ---- Selection cards ----------------------------------------------------
	   The border, the fill and the selected wash of the source tiles and the engine rows
	   are the shared .ui-card's; what is set here is their layout and how their text
	   follows the selection. */

	.tiles {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: var(--space-2);
	}
	.tile {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-3) var(--space-1) var(--space-2);
		color: var(--text-muted);
		font-size: var(--type-small);
		font-weight: 500;
		line-height: 1;
	}
	.tile[aria-pressed='true'] {
		color: var(--accent-soft);
		font-weight: 600;
	}

	/* Not a fourth source of the session's: it starts a run of its own. */
	.rail-section > :global(.open-recording) {
		margin-top: var(--space-2);
	}
	.meters {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		margin-top: var(--space-2);
	}
</style>
