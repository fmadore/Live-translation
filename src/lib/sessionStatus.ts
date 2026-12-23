// How the run is going: each source's state and the aggregate shown for them, pause, the
// run's clock and the status line. A run starts with `beginSession` and the core's status
// events arrive through `applyStatus`; both also settle the transcript and the meters, so
// this module sits above `transcriptLog.ts` and `sourceActivity.ts`, never below them.

import { derived, get, writable } from 'svelte/store';
import { addReport, billedAt, type BillingChange, type ReportedTrackUsage } from './billing';
import { describeError, isAppError, type AppError } from './errors';
import type { Messages } from './i18n/en';
import { options } from './preferences';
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

/** Whether any source of the run is still active. A paused session is still a session. */
export const sourcesActive = derived(originStates, (m) =>
	Object.values(m).some(
		(s) => s === 'running' || s === 'reconnecting' || s === 'connecting' || s === 'paused'
	)
);

// ---- The held run (#248) ----------------------------------------------------
// When the last source ends on a failure another engine can take over from, the run is held
// open while the fallback banner offers that: the clock, the running layout and the history
// record carry on, as the core's session does. Continuing resumes it; declining (Not now, Stop)
// ends it with the record closed at the failure's time, so its duration does not run on.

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

/** When the run's last source ended on such a failure, while the run is held; else null. */
export const heldSince = writable<number | null>(null);

// A paused session is still a session: Stop stays available and the setup stays locked. So is a
// held one, until the operator continues or declines it.
export const isRunning = derived(
	[sourcesActive, heldSince],
	([active, held]) => active || held !== null
);

/** The held run's end, for the history record, or undefined when the run is not held. */
export function heldRunEnd(): Date | undefined {
	const held = get(heldSince);
	return held === null ? undefined : new Date(held);
}

/** Decline the held run: end it as an ended run always ended, at the time it really ended. */
export function endHeldRun() {
	const end = heldRunEnd();
	if (!end) return;
	heldSince.set(null);
	sessionStartedAt.set(null);
	runHadActiveSource = false;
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
	const startedAt = get(sessionStartedAt);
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

/** Record one incremental usage update from the Rust core. One that arrives with no run on, or
 *  before this run's first active status, is the previous run's, still draining: not counted. */
export function applyUsage(u: UsageUpdate) {
	if (!Number.isFinite(u.costUsd) || u.costUsd <= 0) return;
	if (get(sessionStartedAt) === null || staleIdleDue) return;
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

/** Wall-clock start of the current run, or null when idle. Drives the elapsed timer and the
 *  running cost estimate. */
export const sessionStartedAt = writable<number | null>(null);

/** Whether a source of the current run has reported an active state since `beginSession`. */
let runHadActiveSource = false;

/** Whether the core may still hold a session this window started: from `beginSession` until a
 *  whole-session Idle, or the controller's word that the start failed. The core sends that
 *  Idle only when it stops a session, by Stop or by the next start stopping it first. */
export const coreHoldsSession = writable(false);

/** The previous run's whole-session Idle is still due (review B4). A start stops the session
 *  the core still holds before it starts the new one, so that Idle is sent before anything of
 *  the new run, but events and command answers travel separately: it can land after
 *  `start_session` has answered. Exactly one is due, so the first whole-session Idle is taken
 *  for it, as is this run's first active status, which proves it already came. */
let staleIdleDue = false;

/** When each source last came to be running — at the start, on Resume, after a reconnect.
 *  "No captions for 15 seconds" is measured from here rather than from the run's start:
 *  capture keeps metering while a source is paused or reconnecting, so a coffee break longer
 *  than that raised the alert, and Narrator spoke it, the moment the source resumed. */
export const runningSince = writable<Partial<Record<Origin, number>>>({});

/** Apply one status event from the Rust core. `local` marks the window's own conclusion rather
 *  than an event: the session controller's Idle for a start that failed, which the core does not
 *  send, and which is never the previous run's. */
export function applyStatus(u: StatusUpdate, { local = false }: { local?: boolean } = {}) {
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
			// The last source ended on a failure another engine can continue: hold the run
			// while the banner offers it (`sourceFallback.svelte.ts`).
			if (!get(sourcesActive) && runHadActiveSource && endsForFallback(u)) {
				heldSince.set(Date.now());
			} else if (!get(sourcesActive)) {
				heldSince.set(null);
				sessionStartedAt.set(null);
				// Every source of this run has ended by itself — a provider failure, or a
				// capture that died — with no Stop to close the record. Left open, it would be
				// closed by the next Start or quit and claim all the time in between.
				if (runHadActiveSource) {
					runHadActiveSource = false;
					void endTranscriptSession();
				}
			}
		} else {
			runHadActiveSource = true;
			staleIdleDue = false;
			// Continued by another engine: the held run goes on.
			heldSince.set(null);
			// Starting a replacement first drains the old backend session, whose Idle
			// can arrive after beginSession. Its first active status starts the new clock.
			if (get(sessionStartedAt) === null) sessionStartedAt.set(Date.now());
		}
	} else if (u.state === 'idle') {
		// A start first stops whatever the core still holds, and a session whose every source
		// ended by itself is still held — so that session's Idle, with its failure, arrives
		// after `beginSession`. It is the old run's end, not this one's: taken for this run's,
		// it stopped the new clock and put the old failure back on the status line as the new
		// run began. A start that fails sends no Idle of its own; the controller reports it,
		// as `local`, and that leaves the old run's Idle still due.
		if (!local && staleIdleDue) {
			staleIdleDue = false;
			return;
		}
		coreHoldsSession.set(false);
		// Whole-session stop: commit any in-flight caption so it can be saved, and close the
		// run's record. Stop closes it as well, but only once its call to the core has
		// answered, and not at all when that call fails; and the core also ends a session
		// with no Stop behind it, when a preflight test needs the devices. A record left open
		// here is closed by the next Start or quit, and claims all the time in between.
		// Closing is idempotent, so a record Stop or a quit has already closed keeps its end
		// time. A held run the operator stopped ended when its last source did.
		const heldEnd = heldRunEnd();
		heldSince.set(null);
		void endTranscriptSession(heldEnd);
		// Clear per-source state so the meters don't freeze at their last value.
		originStates.set({});
		activityTimes.set({});
		runningSince.set({});
		pauseRequested.set(false);
		runHadActiveSource = false;
		micLevel.set({ source: 'microphone', rms: 0, peak: 0 });
		systemLevel.set({ source: 'system', rms: 0, peak: 0 });
		currentCaptions.set({});
		sessionStartedAt.set(null);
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

/** Prepare the monitor for a new run without discarding already finalized transcript lines. */
export function beginSession(sessionOptions = get(options)) {
	if (sessionOptions.dictate) {
		// Dictation stays separate from the meeting transcript and history.
		trackEngines.set({});
		detectedLanguages.set({});
	} else {
		beginTranscriptRun(sessionOptions);
	}
	runHadActiveSource = false;
	// A session the core may still hold is stopped by this start, with an Idle of its own.
	staleIdleDue ||= get(coreHoldsSession);
	coreHoldsSession.set(true);
	originStates.set({});
	activityTimes.set({});
	runningSince.set({});
	heldSince.set(null);
	billingChanges.set([]);
	reportedUsage.set({});
	connectedAt = {};
	pauseRequested.set(false);
	micLevel.set({ source: 'microphone', rms: 0, peak: 0 });
	systemLevel.set({ source: 'system', rms: 0, peak: 0 });
	currentCaptions.set({});
	sessionStartedAt.set(Date.now());
}
