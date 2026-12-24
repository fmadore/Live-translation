// The running cost estimate as a ledger: each stream is billed at its own engine's rate for the
// time it streamed. A run starts with every stream on the setup's engine; a stream that ends
// stops adding to the estimate, and one continued by offline Whisper costs nothing from then on
// (#248). Times are elapsed session milliseconds. Each paused track closes its own billed interval.

import { PROVIDER_META, isLocalWhisper } from './providers';
import type { RunKind } from './run';
import { LANES, ORIGINS, laneCount, trackOf } from './types';
import type { Provider, StartOptions, Track } from './types';

/** A stream changing what it is billed at, `atMs` into the run: another engine from
 *  then on, or `null` when it stopped streaming. */
export interface BillingChange {
	track: Track;
	provider: Provider | null;
	atMs: number;
}

/** Elapsed session milliseconds. */
interface Interval {
	from: number;
	to: number;
}

/** Provider-reported cost accumulated for one track so far, and the time it accounts for:
 *  `ledgerCost` uses `costUsd` for `covered`, and the time-based estimate for everything else
 *  the track streamed. A connection that ended without a report stays estimated. */
export interface ReportedTrackUsage {
	costUsd: number;
	/** In order, none touching the next. */
	covered: Interval[];
}

/** `previous` with a report of `costUsd` that arrived at `atMs`, on a connection open since
 *  `connectedMs`. It accounts for that connection's time since its last report, never for an
 *  earlier connection's. */
export function addReport(
	previous: ReportedTrackUsage | undefined,
	costUsd: number,
	connectedMs: number,
	atMs: number
): ReportedTrackUsage {
	const covered = previous?.covered ?? [];
	const last = covered.at(-1);
	const joined =
		last && connectedMs <= last.to
			? [...covered.slice(0, -1), { from: last.from, to: Math.max(last.to, atMs) }]
			: [...covered, { from: connectedMs, to: Math.max(connectedMs, atMs) }];
	return { costUsd: (previous?.costUsd ?? 0) + costUsd, covered: joined };
}

/** What `track` is billed at once every change so far has applied, starting from `initial`. */
export function billedAt(
	track: Track,
	initial: Provider,
	changes: readonly BillingChange[]
): Provider | null {
	let current: Provider | null = initial;
	for (const change of changes) if (change.track === track) current = change.provider;
	return current;
}

/** The estimate for `tracks` after `nowMs` elapsed, in US dollars: each stream's time at each
 *  engine it ran on, at that engine's hourly figure. When a track has provider-reported usage
 *  (`reported`), that real sum stands for the time it covers, and the estimate for the rest. */
export function ledgerCost(
	tracks: readonly Track[],
	initial: Provider,
	changes: readonly BillingChange[],
	nowMs: number,
	reported?: Partial<Record<Track, ReportedTrackUsage>>
): number {
	let usd = 0;
	for (const track of tracks) {
		const rep = reported?.[track];
		const covered = rep?.covered ?? [];
		if (rep) usd += rep.costUsd;
		let provider: Provider | null = initial;
		let from = 0;
		const close = (to: number) => {
			if (!provider) return;
			const metered = covered.reduce(
				(sum, span) => sum + Math.max(0, Math.min(to, span.to) - Math.max(from, span.from)),
				0
			);
			usd += (PROVIDER_META[provider].hourlyEstimate * (to - from - metered)) / 3_600_000;
		};
		for (const change of changes) {
			if (change.track !== track) continue;
			const at = Math.min(Math.max(change.atMs, from), nowMs);
			close(at);
			provider = change.provider;
			from = at;
		}
		close(nowMs);
	}
	return usd;
}

/** What a run streams. */
export interface RunStreams {
	usesMic: boolean;
	usesSystem: boolean;
	/** Every source once per caption language: each is a provider session of its own, and billed. */
	tracks: Track[];
	/** The multipliers worth printing beside a per-stream rate: a second source only where it is
	 *  billed (not the demo's one virtual source, nor local Whisper), a second language wherever
	 *  it is a second stream. */
	tags: ('twoSources' | 'twoLanguages')[];
}

/** What a run of `kind` started from `setup` streams, which is not always what the setup says: a
 *  rehearsal and a recording are one System-origin stream whatever source is saved, and a dictation
 *  is the microphone alone, in one language. The meters, the running cost and its tags, the spending
 *  guard and the pre-flight row all take it from here, so no two of them can disagree. */
export function runStreams(kind: RunKind, setup: StartOptions): RunStreams {
	const uses = {
		microphone: kind === 'dictation' || (kind === 'live' && setup.source !== 'system'),
		system:
			kind === 'rehearsal' ||
			kind === 'recording' ||
			(kind === 'live' && setup.source !== 'microphone')
	};
	const origins = ORIGINS.filter((origin) => uses[origin]);
	const lanes = LANES.slice(0, kind === 'dictation' ? 1 : laneCount(setup));
	const billed = setup.provider !== 'ondevice';
	const tags: RunStreams['tags'] = [];
	if (billed && origins.length === 2 && !isLocalWhisper(setup.provider)) tags.push('twoSources');
	if (billed && lanes.length === 2) tags.push('twoLanguages');
	return {
		usesMic: uses.microphone,
		usesSystem: uses.system,
		tracks: origins.flatMap((origin) => lanes.map((lane) => trackOf(origin, lane))),
		tags
	};
}
