// How the run is going: each source's state and the aggregate shown for them, pause, what the
// run is billed, and the status line. A run starts with `beginSession`, the core's status events
// arrive through `applyStatus`, and it ends with `endRun`. They move the record of the run on
// (`run.ts`) and settle the transcript and the meters, so this module sits above `run.ts`,
// `transcriptLog.ts` and `sourceActivity.ts`, never below them.

import { derived, get, writable } from 'svelte/store';
import { addReport, billedAt, type BillingChange, type ReportedTrackUsage } from './billing';
import { describeError, isAppError, type AppError } from './errors';
import type { Messages } from './i18n/en';
import { options } from './preferences';
import { beginRun, isRunning, run } from './run';
import { activityTimes, micLevel, systemLevel } from './sourceActivity';
import {
	beginTranscriptRun,
	currentCaptions,
	detectedLanguages,
	endTranscriptSession,
	trackEngines
} from './transcriptLog';
import { LANES, trackOf, trackOrigin } from './types';
import type { Origin, SessionState, StatusUpdate, Track, UsageUpdate } from './types';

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

// ---- The held run (#248) ----------------------------------------------------
// Continuing a held run resumes it; declining (Not now, Stop) ends it with the history record
// closed at the failure's time, so its duration does not run on.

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

/** The held run's end, for the history record, or undefined when the run is not held. */
function heldRunEnd(): Date | undefined {
	const { heldSince } = get(run);
	return heldSince === null ? undefined : new Date(heldSince);
}

/** Decline the held run: end it as an ended run always ended, at the time it really ended. */
export function endHeldRun() {
	const end = heldRunEnd();
	if (!end) return;
	run.update((current) => ({ ...current, phase: 'ending', startedAt: null, heldSince: null }));
	void endTranscriptSession(end);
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
 *  account for starts there. Absent for the run's first connection, which started with it. */
let connectedAt: Partial<Record<Track, number>> = {};

/** How far into the run it is now. */
function elapsedMs(): number {
	const { startedAt } = get(run);
	return startedAt === null ? 0 : Math.max(0, Date.now() - startedAt);
}

/** Note that `track` is on a new connection: back from a pause or an end, reconnected, or moved to
 *  a new one by the provider, which a source reports as Running again without having left it. */
function noteConnection(track: Track, before: SessionState | undefined, now: SessionState) {
	const wasStopped = before === 'paused' || before === 'error' || before === 'idle';
	const isStopped = now === 'paused' || now === 'error' || now === 'idle';
	const resumed = wasStopped && !isStopped;
	const connected = now === 'running' && (before === 'reconnecting' || before === 'running');
	if (resumed || connected) connectedAt[track] = elapsedMs();
}

/** Record one incremental usage update of the current run. Nothing is counted once its sources
 *  have ended. */
export function applyUsage(u: UsageUpdate) {
	if (!Number.isFinite(u.costUsd) || u.costUsd <= 0) return;
	if (get(run).startedAt === null) return;
	const track = trackOf(u.origin, u.lane);
	const atMs = elapsedMs();
	reportedUsage.update((current) => ({
		...current,
		[track]: addReport(current[track], u.costUsd, connectedAt[track] ?? 0, atMs)
	}));
}

/** Note what `tracks` are billed at now that they report `state`: nothing while no audio is sent. */
function noteBilling(tracks: Track[], state: SessionState) {
	const setup = get(options).provider;
	const engines = get(trackEngines);
	const atMs = elapsedMs();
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

/** Apply one status of the current run (`inThisRun`). */
export function applyStatus(u: StatusUpdate) {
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
			if (!Object.values(get(originStates)).some(isActive)) sourcesEnded(u);
		} else {
			// The first of them starts the run, and one continued by another engine resumes a
			// held run.
			run.update((current) => ({
				...current,
				phase: 'running',
				startedAt: current.startedAt ?? Date.now(),
				heldSince: null
			}));
		}
	} else if (u.state === 'idle') {
		endRun();
	}
	if (u.message) {
		statusMessage.set(u.message);
	} else if (!u.origin && u.state === 'idle') {
		statusMessage.set('');
	} else if (
		u.origin &&
		!Object.values(get(originStates)).includes('reconnecting') &&
		isReconnectingMessage(get(statusMessage))
	) {
		statusMessage.set('');
	}
}

/** No source of the run is active any more; the last ended with `u`. */
function sourcesEnded(u: StatusUpdate) {
	if (get(run).phase === 'over') return;
	const wasRunning = get(isRunning);
	// On a failure another engine can continue, the run is held while the banner offers it
	// (`sourceFallback.svelte.ts`).
	if (wasRunning && endsForFallback(u)) {
		run.update((current) => ({ ...current, phase: 'held', heldSince: Date.now() }));
		return;
	}
	run.update((current) => ({ ...current, phase: 'ending', startedAt: null, heldSince: null }));
	// They ended by themselves, through a provider failure or a capture that died, so no Stop
	// closes the record. Left open, it would be closed by the next Start or quit and claim all
	// the time in between.
	if (wasRunning) void endTranscriptSession();
}

/** The run is over: the core has sent the Idle that ends it, never started it, or holds none. */
export function endRun() {
	// Commit any in-flight caption so it can be saved, and close the run's record. Stop closes it
	// as well, but only once its call to the core has answered, and not at all when that call
	// fails; and the core also ends a session with no Stop behind it, when a preflight test needs
	// the devices. A record left open here is closed by the next Start or quit, and claims all the
	// time in between. Closing is idempotent, so a record Stop or a quit has already closed keeps
	// its end time. A held run the operator stopped ended when its last source did.
	void endTranscriptSession(heldRunEnd());
	run.update((current) => ({ ...current, phase: 'over', startedAt: null, heldSince: null }));
	clearSources();
}

/** Clear what each source last reported, so the meters don't freeze at their last value. */
function clearSources() {
	originStates.set({});
	activityTimes.set({});
	runningSince.set({});
	pauseRequested.set(false);
	micLevel.set({ source: 'microphone', rms: 0, peak: 0 });
	systemLevel.set({ source: 'system', rms: 0, peak: 0 });
	currentCaptions.set({});
}

/** Prepare the monitor for a new run without discarding already finalized transcript lines. */
export function beginSession(sessionOptions = get(options)) {
	if (sessionOptions.dictate) {
		// Dictation stays separate from the meeting transcript and history.
		trackEngines.set({});
		detectedLanguages.set({});
	} else {
		beginTranscriptRun(sessionOptions);
	}
	clearSources();
	billingChanges.set([]);
	reportedUsage.set({});
	connectedAt = {};
	beginRun(sessionOptions);
}
