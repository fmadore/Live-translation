<script lang="ts">
	import {
		advise,
		graphicsTried,
		graphicsVerdict,
		modelSpeeds,
		modelTest,
		paceOf,
		sourcesFollowed,
		stopComputerTest,
		testComputer,
		type Speeds
	} from './computerTest';
	import { asStatus } from './errors';
	import { localeTag, t } from './i18n';
	import { options, statusMessage, whisperModels } from './stores';
	import { WHISPER_MODELS, isCohereModel, type WhisperModelId } from './types';
	import ToolButton from './ui/ToolButton.svelte';
	import { whisperDownloading, whisperModelBusy } from './whisperDownload';

	/** Which of the downloaded models keep up on this computer, found out by trying them. */
	let { locked }: { locked: boolean } = $props();

	const installed = $derived(
		WHISPER_MODELS.filter((id) => $whisperModels.some((m) => m.id === id && m.installed))
	);
	const tested = $derived(installed.filter((id) => $modelSpeeds[id]));
	const untested = $derived(installed.filter((id) => !$modelSpeeds[id]));
	const speeds = $derived<Speeds>(
		Object.fromEntries(tested.map((id) => [id, $modelSpeeds[id]] as const))
	);
	/** What to choose, once every model that could be chosen has been tested. */
	const advice = $derived(
		tested.length > 0 && untested.length === 0 && !$modelTest
			? advise(speeds, $options, $whisperModels)
			: null
	);

	/** How the graphics processor did with each model that was tried on it. */
	const onGraphics = $derived(
		tested.flatMap((id) => {
			const verdict = graphicsVerdict(speeds[id]!);
			return verdict ? [{ id, ...verdict }] : [];
		})
	);
	const failedGpu = $derived(
		onGraphics.filter((it) => it.outcome === 'failed' && !it.npu).map((it) => it.id)
	);
	const failedNpu = $derived(
		onGraphics.filter((it) => it.outcome === 'failed' && it.npu).map((it) => it.id)
	);
	/** What to say of it otherwise: that it computes wrongly, if it ever did, and else how it does with
	 *  the model to use, or with the heaviest that can be compared. */
	const graphics = $derived.by(() => {
		const say = $t.computerTest;
		if (onGraphics.length === 0)
			return $graphicsTried && tested.some((id) => !isCohereModel(id)) ? say.graphicsNone : null;
		const wrong = onGraphics.find((it) => it.outcome === 'wrong');
		if (wrong) return wrong.npu ? say.npuWrong : say.graphicsWrong;
		const compared = onGraphics.filter((it) => it.outcome === 'right' && !Number.isNaN(it.times));
		const found = compared.find((it) => it.id === advice?.live) ?? compared.at(-1);
		if (!found) return null;
		if (!found.on) return found.npu ? say.npuSlower : say.graphicsSlower;
		if (found.npu) {
			return Number.isFinite(found.times) ? say.npuFaster(times(found.times)) : say.npuMuchFaster;
		}
		return Number.isFinite(found.times)
			? say.graphicsFaster(times(found.times))
			: say.graphicsMuchFaster;
	});
	const threads = $derived(tested.map((id) => speeds[id]?.threads).find((n) => n) ?? null);
	const busy = $derived(tested.some((id) => speeds[id]?.busy));

	const name = (id: WhisperModelId) => $t.whisper.names[id];
	const list = $derived(new Intl.ListFormat($localeTag, { type: 'conjunction' }));
	const times = (n: number) =>
		new Intl.NumberFormat($localeTag, { maximumFractionDigits: n < 10 ? 1 : 0 }).format(n);

	/** The time that an hour of recording takes. */
	function hourTakes(id: WhisperModelId): string {
		const minutes = paceOf(speeds[id]!) * 60;
		return minutes > 120
			? $t.computerTest.overTwoHours
			: $t.design.trayElapsed(Math.max(1, Math.round(minutes)));
	}
	function keepsUp(id: WhisperModelId): string {
		const speed = speeds[id]!;
		const { two, one, recordingsOnly, none } = $t.computerTest;
		const followed = sourcesFollowed(speed);
		return followed === 2 ? two : followed === 1 ? one : paceOf(speed) <= 1 ? recordingsOnly : none;
	}

	/** What to change for the setup to use the model as it did best; null when it does. */
	const better = $derived.by(() => {
		const id = advice?.live;
		if (!id) return null;
		const verdict = graphicsVerdict(speeds[id]!);
		const on = $options.whisperGpu !== false;
		const whisperGpu = verdict ? verdict.on : on;
		return id === ($options.whisperModel ?? 'base') && whisperGpu === on
			? null
			: { whisperModel: id, whisperGpu };
	});

	async function stop() {
		try {
			await stopComputerTest();
		} catch (error) {
			statusMessage.set(asStatus(error));
		}
	}
</script>

{#if installed.length > 0}
	<div class="test">
		<!-- One button throughout, so that focus stays on it as the test begins and ends. -->
		<ToolButton
			disabled={!$modelTest && (locked || $whisperModelBusy || $whisperDownloading)}
			onclick={$modelTest ? stop : testComputer}
		>
			{$modelTest ? $t.computerTest.stop : $t.computerTest.test}
		</ToolButton>
		{#if tested.length === 0 && !$modelTest}<p class="hint">{$t.computerTest.note}</p>{/if}
		<div class="findings" role="status">
			{#if $modelTest}
				<p class="hint">
					{$modelTest.stopping
						? $t.rail.stopping
						: $t.computerTest.testing(name($modelTest.model), $modelTest.n, $modelTest.of)}
				</p>
			{:else if advice}
				<p class="finding">
					{advice.live ? $t.computerTest.live(name(advice.live)) : $t.computerTest.noneKeepsUp}
					{#if advice.recordings && advice.recordings !== advice.live}
						{$t.computerTest.recordings(name(advice.recordings))}
					{/if}
				</p>
			{/if}
		</div>
		{#if better}
			<ToolButton disabled={locked} onclick={() => ($options = { ...$options, ...better })}>
				{better.whisperModel === ($options.whisperModel ?? 'base')
					? $t.computerTest.graphicsOff
					: $t.computerTest.use(name(better.whisperModel))}
			</ToolButton>
		{/if}
		{#if tested.length > 0}
			<table>
				<caption class="sr-only">{$t.computerTest.table}</caption>
				<thead>
					<tr>
						<th scope="col">{$t.computerTest.model}</th>
						<th scope="col">{$t.computerTest.keepsUp}</th>
						<th scope="col">{$t.computerTest.hour}</th>
					</tr>
				</thead>
				<tbody>
					{#each tested as id (id)}
						<tr>
							<th scope="row">{name(id)}</th>
							<td>{keepsUp(id)}</td>
							<td>{hourTakes(id)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/if}
		{#if tested.length > 0 && !$modelTest}
			{#if untested.length > 0}
				<p class="hint">{$t.computerTest.untested(list.format(untested.map(name)))}</p>
			{/if}
			{#if advice?.worthTrying}
				<p class="hint">
					{$t.computerTest.worthTrying(
						name(advice.worthTrying.id),
						Math.ceil(advice.worthTrying.bytes / 1048576)
					)}
				</p>
			{/if}
			{#if busy}<p class="hint">{$t.computerTest.busy}</p>{/if}
			{#if failedGpu.length > 0}
				<p class="hint">{$t.computerTest.graphicsFailed(list.format(failedGpu.map(name)))}</p>
			{/if}
			{#if failedNpu.length > 0}
				<p class="hint">{$t.computerTest.npuFailed(list.format(failedNpu.map(name)))}</p>
			{/if}
			{#if graphics}<p class="hint">{graphics}</p>{/if}
			{#if threads}<p class="hint">{$t.computerTest.threads(threads)}</p>{/if}
		{/if}
	</div>
{/if}

<style>
	.test {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		align-self: stretch;
		gap: var(--space-2);
		padding-top: var(--space-3);
		border-top: 1px solid var(--line);
	}
	/* The live region is there before it has anything to say, and takes no room until then. */
	.findings:empty {
		display: contents;
	}
	.finding {
		margin: 0;
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--text-body);
	}
	table {
		width: 100%;
		border-collapse: collapse;
		font-size: var(--type-small);
		line-height: var(--leading-snug);
		color: var(--text-secondary);
	}
	th,
	td {
		padding: var(--space-1) var(--space-2) var(--space-1) 0;
		text-align: left;
		vertical-align: top;
		border-bottom: 1px solid var(--line);
	}
	th {
		font-weight: 500;
	}
	thead th {
		color: var(--text-muted);
		font-weight: 400;
	}
	tbody th {
		color: var(--text-body);
	}
	:is(th, td):last-child {
		padding-right: 0;
	}
</style>
