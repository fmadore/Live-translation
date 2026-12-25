// How the run is going: each source's state and the aggregate shown for them, pause, what the
// run is billed, and the status line. A run starts with `beginSession`, the core's status events
// arrive through `applyStatus`, and it ends with `endRun`. They move the record of the run on
// (`run.ts`) and settle the transcript and the meters, so this module sits above `run.ts`,
// `transcriptLog.ts` and `sourceActivity.ts`, never below them.

import { derived, get, writable } from 'svelte/store';
import {
	addReport,
	billedAt,
	runStreams,
	type BillingChange,
	type ReportedTrackUsage
} from './billing';
import { describeError, isAppError, type AppError } from './errors';
import { sessionHistory } from './history';
import type { Messages } from './i18n/en';
import { options } from './preferences';
import { beginRun, noteNumber, run, runElapsedMs, runSetup } from './run';
import { activityTimes, micLevel, systemLevel } from './sourceActivity';
import {
	beginTranscriptRun,
	currentCaptions,
	detectedLanguages,
	endTranscriptSession,
	trackEngines
} from './transcriptLog';
import { LANES, trackOf, trackOrigin } from './types';
import type {
	CurrentRun,
	Origin,
	RunStatus,
	SessionState,
	StatusUpdate,
	Track,
	UsageUpdate
} from './types';

// ---- Session status --------------------------------------------------------
// Up to four backend tasks (two captures + two clients in "Both" mode) report status
// independently, so state is tracked per origin and aggregated for display: the worst
// state wins, and the session counts as active while any source still is.

// Keyed by track — a source in one caption language — so a session captioning in two languages
// reports each client separately. Lane 0 is the bare origin, so with one language this is the
// per-origin map it always was.
export const originStates = writable<Partial<Record<Track, SessionState>>>({});

/** How one source is doing, across its caption languages: the worst of them. */
export function originState(
	states: Partial<Record<Track, SessionState>>,
	origin: Origin
): SessionState {
	const mine = (Object.keys(states) as Track[])
		.filter((track) => trackOrigin(track) === origin)
		.map((track) => states[track]);
	return DISPLAY_PRIORITY.find((s) => mine.includes(s)) ?? 'idle';
}

const DISPLAY_PRIORITY: SessionState[] = [
	'error',
	'reconnecting',
	'connecting',
	'paused',
	'running'
];

export const sessionState = derived(originStates, (m): SessionState => {
	const states = Object.values(m);
	return DISPLAY_PRIORITY.find((s) => states.includes(s)) ?? 'idle';
});

/** The word for that state, by its key in the catalogues' `state`. "Live" is for what the room
 *  says: a run of another kind says what it is doing instead. */
export const stateWord = derived(
	[sessionState, run, runSetup],
	([state, { kind }, { provider }]): keyof Messages['state'] => {
		if (state !== 'running') return state;
		if (kind === 'dictation') return 'dictating';
		if (kind === 'recording') return 'transcribing';
		return provider === 'ondevice' ? 'demo' : state;
	}
);

// ---- The held run (#248) ----------------------------------------------------

/** The failures that end a source the fallback banner can continue. */
const FALLBACK_FAILURES: readonly string[] = ['error.providerStopped', 'error.providerRejected'];

/** Whether `u` ends a source with a failure the fallback banner can continue. */
export function endsForFallback(u: StatusUpdate): boolean {
	return (
		u.state === 'error' &&
		u.origin !== undefined &&
		isAppError(u.message) &&
		FALLBACK_FAILURES.includes(u.message.id)
	);
}

/** Decline the held run: it ends as one that nothing could continue. */
export function endHeldRun() {
	run.update((current) =>
		current.phase === 'held' ? { ...current, phase: 'ending', startedAt: null } : current
	);
}

/** Whether the operator has paused the run: set when the core accepts the request, so the
 *  button answers at once rather than when each source reports it. Cleared with the run. */
export const pauseRequested = writable(false);

/** What each stream of the run is billed at, as it changed: a stream that ended, or that
 *  another engine continued (`billing.ts`). Empty for a run whose streams all ran on. */
export const billingChanges = writable<BillingChange[]>([]);

/** Real cost reported by cloud providers so far for each track (`usage` events). Cleared when
 *  a new run begins. */
export const reportedUsage = writable<Partial<Record<Track, ReportedTrackUsage>>>({});

/** When each track's current connection opened, in elapsed milliseconds: what a usage report can
 *  account for starts there. Absent for the one this window's record of the run began with. */
let connectedAt: Partial<Record<Track, number>> = {};

/** When that was: as the run began, or further into it for a window reloaded during it. */
let recordedFrom = 0;

/** Note that `track` is on a new connection: back from a pause or an end, reconnected, or moved to
 *  a new one by the provider, which a source reports as Running again without having left it. */
function noteConnection(track: Track, before: SessionState | undefined, now: SessionState) {
	const wasStopped = before === 'paused' || before === 'error' || before === 'idle';
	const isStopped = now === 'paused' || now === 'error' || now === 'idle';
	const resumed = wasStopped && !isStopped;
	const connected = now === 'running' && (before === 'reconnecting' || before === 'running');
	if (resumed || connected) connectedAt[track] = runElapsedMs();
}

/** Record one incremental usage update of the current run. Nothing is counted once its sources
 *  have ended. */
export function applyUsage(u: UsageUpdate) {
	if (!Number.isFinite(u.costUsd) || u.costUsd <= 0) return;
	if (get(run).startedAt === null) return;
	const track = trackOf(u.origin, u.lane);
	const atMs = runElapsedMs();
	reportedUsage.update((current) => ({
		...current,
		[track]: addReport(current[track], u.costUsd, connectedAt[track] ?? recordedFrom, atMs)
	}));
}

/** Note what `tracks` are billed at now that they report `state`: nothing while no audio is sent. */
function noteBilling(tracks: Track[], state: SessionState) {
	const setup = get(runSetup).provider;
	const engines = get(trackEngines);
	const atMs = runElapsedMs();
	const inactive =
		state === 'error' || state === 'idle' || state === 'paused' || state === 'reconnecting';
	billingChanges.update((changes) => {
		let next = changes;
		for (const track of tracks) {
			const provider = inactive ? null : (engines[track] ?? setup);
			if (billedAt(track, setup, next) !== provider) next = [...next, { track, provider, atMs }];
		}
		return next;
	});
}

/** A message the window makes itself, worded from the catalog where it is shown — and so
 *  again when the interface language changes — rather than stored as a finished sentence in
 *  whichever language was active when it was set. */
export type WordedMessage = (m: Messages, locale: string) => string;

// Plain text, the core's structured error, or a message the window words itself. Structured
// or worded, because the sentence belongs to the interface language and is chosen where it is
// rendered — see `describeStatus`.
export const statusMessage = writable<string | AppError | WordedMessage>('');

/** The status id the core sends while a provider socket is reconnecting. */
const RECONNECTING_MESSAGE_ID = 'error.providerReconnecting';

/** Whether `message` is a reconnect notice that only belongs on screen while a track is
 *  reconnecting. */
function isReconnectingMessage(message: string | AppError | WordedMessage): boolean {
	return isAppError(message) && message.id === RECONNECTING_MESSAGE_ID;
}

/** The status line as the operator reads it, in the interface language of the moment. */
export function describeStatus(
	message: string | AppError | WordedMessage,
	m: Messages,
	locale: string
): string {
	return typeof message === 'function' ? message(m, locale) : describeError(message, m);
}

/** When each source last came to be running — at the start, on Resume, after a reconnect.
 *  "No captions for 15 seconds" is measured from here rather than from the run's start:
 *  capture keeps metering while a source is paused or reconnecting, so a coffee break longer
 *  than that raised the alert, and Narrator spoke it, the moment the source resumed. */
export const runningSince = writable<Partial<Record<Origin, number>>>({});

const isActive = (state: SessionState) => state !== 'idle' && state !== 'error';

/** Apply one status of the current run (`inThisRun`). Every one of the core's says how long the
 *  run has lasted, which sets the window's clock by the core's. */
export function applyStatus(u: StatusUpdate & Partial<Pick<RunStatus, 'elapsedMs'>>) {
	// The run's end, the one thing the core says of a session as a whole. Why its sources ended by
	// themselves stays on the status line: the core repeats it here for Whisper, and has nothing to
	// say of a lost device.
	if (!u.origin && u.state === 'idle') {
		const explained = get(run).phase === 'ending' && get(statusMessage);
		endRun();
		if (!explained) statusMessage.set(u.message ?? '');
		return;
	}
	if (u.origin) {
		const origin = u.origin;
		if (u.engine) {
			const engine = u.engine;
			trackEngines.update((engines) => ({ ...engines, [trackOf(origin, u.lane)]: engine }));
		}
		// A status with no lane is about the source itself — a capture failure — and so about
		// every language it was feeding.
		const known = get(originStates);
		const tracks =
			u.lane !== undefined
				? [trackOf(origin, u.lane)]
				: LANES.map((lane) => trackOf(origin, lane)).filter(
						(track, lane) => lane === 0 || track in known
					);
		originStates.update((m) => {
			const next = { ...m };
			for (const track of tracks) next[track] = u.state;
			return next;
		});
		// The first active source starts the run, and one continued by another engine resumes a
		// held run.
		if (isActive(u.state)) runs(u.elapsedMs);
		for (const track of tracks) noteConnection(track, known[track], u.state);
		noteBilling(tracks, u.state);
		// Per source, as the activity row reads it: a second caption language back from a
		// reconnect brings the source back to running, though the first never left.
		const nowRunning = originState(get(originStates), origin) === 'running';
		if (nowRunning && originState(known, origin) !== 'running')
			runningSince.update((m) => ({ ...m, [origin]: Date.now() }));
		if (u.state === 'error' || u.state === 'idle') {
			const level = { source: origin, rms: 0, peak: 0 };
			(origin === 'microphone' ? micLevel : systemLevel).set(level);
			currentCaptions.update((m) => {
				const next = { ...m };
				for (const track of tracks) delete next[track];
				return next;
			});
			if (everySourceEnded()) sourcesEnded(u);
		}
	}
	if (u.message) {
		statusMessage.set(u.message);
	} else if (
		u.origin &&
		!Object.values(get(originStates)).includes('reconnecting') &&
		isReconnectingMessage(get(statusMessage))
	) {
		statusMessage.set('');
	}
}

/** The run has a source at work, `elapsedMs` into it when the core said. */
function runs(elapsedMs: number | undefined) {
	const { startedAt } = get(run);
	const start = elapsedMs === undefined ? (startedAt ?? Date.now()) : Date.now() - elapsedMs;
	// The record was opened as Start was pressed.
	if (startedAt === null) sessionHistory.started(new Date(start));
	run.update((current) => ({
		...current,
		phase: 'running',
		startedAt: start,
		endedAt: null,
		failed: false
	}));
}

/** Whether every source of the run has ended. One that has yet to report has not: the other can
 *  fail to open before it says anything. */
function everySourceEnded(): boolean {
	const states = get(originStates);
	const reported = (Object.keys(states) as Track[]).map(trackOrigin);
	const { tracks } = runStreams(get(run).kind, get(runSetup));
	return (
		!Object.values(states).some(isActive) &&
		tracks.every((track) => reported.includes(trackOrigin(track)))
	);
}

/** Every source of the run has ended, the last of them with `u`. The run is over once the core has
 *  stopped it, which the page asks for unless another engine can continue: until then the end of
 *  a sentence can still arrive. */
function sourcesEnded(u: StatusUpdate) {
	run.update((current) => {
		if (current.phase !== 'starting' && current.phase !== 'running') return current;
		const ended = { ...current, endedAt: Date.now(), failed: u.state === 'error' };
		return current.phase === 'running' && endsForFallback(u)
			? { ...ended, phase: 'held' }
			: { ...ended, phase: 'ending', startedAt: null };
	});
}

/** The run is over: the core has sent the Idle that ends it, holds none, or could not start it,
 *  which is `failed`. */
export function endRun(failed = false) {
	const { endedAt } = get(run);
	// Commits what is in flight, so that it can be saved, and closes the run's record at the time
	// its last source ended, or now. One left open would be closed by the next Start or quit, and
	// claim all the time in between.
	void endTranscriptSession(endedAt === null ? undefined : new Date(endedAt));
	run.update((current) => ({
		...current,
		phase: 'over',
		startedAt: null,
		endedAt: null,
		failed: failed || current.failed
	}));
	// Per source, so the meters don't freeze at their last value.
	originStates.set({});
	activityTimes.set({});
	runningSince.set({});
	pauseRequested.set(false);
	micLevel.set({ source: 'microphone', rms: 0, peak: 0 });
	systemLevel.set({ source: 'system', rms: 0, peak: 0 });
	currentCaptions.set({});
}

/** Prepare the monitor for a new run without discarding already finalized transcript lines.
 *  `elapsedMs` is how long it has lasted already: see `resumeRun`. */
export function beginSession(sessionOptions = get(options), elapsedMs = 0) {
	// The one before is over by now, unless the core could not be asked to stop it.
	endRun();
	if (sessionOptions.dictate) {
		// Dictation stays separate from the meeting transcript and history.
		trackEngines.set({});
		detectedLanguages.set({});
	} else {
		beginTranscriptRun(sessionOptions, elapsedMs);
	}
	billingChanges.set([]);
	reportedUsage.set({});
	connectedAt = {};
	recordedFrom = elapsedMs;
	beginRun(sessionOptions);
}

/** Take up the run the core went on with while this window was reloaded. The caller applies its
 *  statuses, which bring each source's state and the clock. Its captions so far, and what its
 *  engine reported of the cost, are gone from here. */
export function resumeRun(current: CurrentRun) {
	beginSession(current.options, current.elapsedMs);
	noteNumber(current.run);
	pauseRequested.set(current.paused);
	// Its sources have been at work, even if they have all ended since: another engine can still
	// continue it then, as it could in the window that saw them end.
	if (current.statuses.length) runs(current.elapsedMs);
}
