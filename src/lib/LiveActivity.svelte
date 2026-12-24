<script lang="ts">
	import { t } from './i18n';
	import {
		activityTimes,
		micLevel,
		originState,
		originStates,
		runningSince,
		runSetup,
		systemLevel
	} from './stores';
	import { activity } from './liveActivity';
	import { ORIGINS, type Origin } from './types';
	import LevelMeter from './LevelMeter.svelte';

	/** What each source is doing, in one block per source: its name, its state in words, and
	 *  its level under them. */
	let { now, microphone, system }: { now: number; microphone: boolean; system: boolean } = $props();
	const sources = $derived(ORIGINS.filter((o) => (o === 'microphone' ? microphone : system)));
	const rows = $derived(
		sources.map((origin) => ({
			origin,
			activity: activity(
				originState($originStates, origin),
				now,
				$runningSince[origin] ?? now,
				$activityTimes[origin]?.audio ?? 0,
				$activityTimes[origin]?.caption ?? 0,
				$activityTimes[origin]?.silenced ?? 0
			)
		}))
	);
	const id = $props.id();
	function sourceName(origin: Origin): string {
		return $runSetup.provider === 'ondevice' ? $t.stage.origin.demo : $t.stage.origin[origin];
	}
	// What a screen reader is told: only a source that has gone wrong — an error, audio with
	// no captions for 15 seconds, or sound playing that the system keeps from being recorded. The visible labels flip on every three-second gap in speech,
	// and a live region around them would read the panel out again each time. Empty otherwise,
	// so a source recovering is quiet, and going wrong again is a change that is announced.
	const alerts = $derived(
		rows
			.filter(
				(row) => row.activity === 'error' || row.activity === 'stale' || row.activity === 'silenced'
			)
			.map((row) => `${sourceName(row.origin)} · ${$t.usability[row.activity]}`)
			.join(' ')
	);
	function tone(state: ReturnType<typeof activity>): 'live' | 'warn' | 'bad' | 'neutral' {
		if (state === 'captions' || state === 'audio') return 'live';
		if (state === 'error') return 'bad';
		if (state === 'stale' || state === 'silenced' || state === 'reconnecting' || state === 'paused')
			return 'warn';
		return 'neutral';
	}
</script>

<div class="activity" role="group" aria-label={$t.usability.activity}>
	{#each rows as row (row.origin)}
		<div class="source">
			<p class="row {tone(row.activity)}">
				<span class="dot" aria-hidden="true"></span>
				<span>
					<strong id="{id}-{row.origin}">{sourceName(row.origin)}</strong> · {$t.usability[
						row.activity
					]}
				</span>
			</p>
			<LevelMeter
				level={row.origin === 'microphone' ? $micLevel : $systemLevel}
				labelledby="{id}-{row.origin}"
			/>
		</div>
	{/each}
</div>
<!-- In the DOM from the first render, empty: a live region inserted with its text is often
     missed. -->
<p class="sr-only" role="status">{alerts}</p>

<style>
	.activity {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--text-secondary);
	}
	.source {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}
	.row {
		display: flex;
		align-items: flex-start;
		gap: var(--space-2);
		margin: 0;
	}
	.dot {
		flex: 0 0 auto;
		width: 0.45rem;
		height: 0.45rem;
		margin-top: var(--space-1);
		border-radius: 50%;
		background: var(--faint);
	}
	.row.live .dot {
		background: var(--accent);
	}
	.row.warn {
		color: var(--warn-soft);
	}
	.row.warn .dot {
		background: var(--warn);
	}
	.row.bad {
		color: var(--danger-soft);
	}
	.row.bad .dot {
		background: var(--danger);
	}
	@media (forced-colors: active) {
		.dot {
			background: CanvasText;
		}
		.row.live .dot {
			background: Highlight;
		}
	}
</style>
