// The window's record of a run: a session, a rehearsal, a dictation or a recording, from the moment
// Start is asked for until the core has ended it. There is one at a time. The last one stays here
// once it is over, and before the first there is an empty one.
//
// The core numbers each run (`src-tauri/src/session/run.rs`). Its events carry the number and its
// answers to Start and Stop give it, because the two keep no order between them: it is the
// number, never the moment something arrives, that says which run it is about.
//
// `sessionStatus.ts` moves the record on from what the core reports.

import { derived, get, writable } from 'svelte/store';
import { options } from './preferences';
import type { OfRun, StartOptions } from './types';

/** What a run is for: captions from the room, the bundled sample recording instead of live
 *  audio, a quick dictation to the clipboard, or the captions of a recording. */
export type RunKind = 'live' | 'rehearsal' | 'dictation' | 'recording';

/** Whether a run is for this window alone: its captions reach neither the overlay nor Zoom, and
 *  nobody in the room is listening. */
export const isPrivate = (kind: RunKind) => kind === 'dictation' || kind === 'recording';

type RunPhase =
	/** Asked for; no source has reported yet. */
	| 'starting'
	/** At least one source is active: connecting, running, reconnecting or paused. */
	| 'running'
	/** The last source ended on a failure another engine can continue from, and the run is kept
	 *  open while the fallback banner offers that (#248): the clock, the running layout and the
	 *  history record carry on, as the core's session does. */
	| 'held'
	/** Every source has ended by itself; the core holds the session until it is stopped, and what
	 *  they still had to say is on its way. */
	| 'ending'
	/** The core has ended it, or never started it. */
	| 'over';

export interface Run {
	kind: RunKind;
	/** What it was started with. Null before the first. */
	setup: StartOptions | null;
	phase: RunPhase;
	/** Null until the core has given it. */
	number: number | null;
	/** Its start by this computer's clock, as its statuses give it: what the window times agrees
	 *  with the times the captions carry. Null until the first source is active, which a local
	 *  model's load puts off, and once they have all ended. */
	startedAt: number | null;
	/** When its last source ended, which is when the run did, however long it is held or takes to
	 *  be over. Null while a source is active. */
	endedAt: number | null;
	/** Its last source ended on a failure, or it never started. The status line says why, until
	 *  something else has to be said there. */
	failed: boolean;
}

const NO_RUN: Run = {
	kind: 'live',
	setup: null,
	phase: 'over',
	number: null,
	startedAt: null,
	endedAt: null,
	failed: false
};

export const run = writable<Run>(NO_RUN);

/** Record a run about to be asked of the core with `setup`. */
export function beginRun(setup: StartOptions) {
	const kind = setup.dictate
		? 'dictation'
		: setup.recording
			? 'recording'
			: setup.rehearsal
				? 'rehearsal'
				: 'live';
	run.set({ ...NO_RUN, kind, setup, phase: 'starting' });
}

/** What the current run was started with, or the last: the saved setup, but for a recording, which
 *  has an engine and a language of its own. */
export const runSetup = derived([run, options], ([{ setup }, saved]) => setup ?? saved);

/** The highest number the core has given a run so far. */
let newest = 0;

/** Note a number the core gave: the current run takes the first one above every earlier run's. */
export function noteNumber(number: number) {
	if (number > newest) {
		newest = number;
		run.update((current) => ({ ...current, number }));
	}
}

/** What the runs have sent since `holdEvents` began to hold it; null while it holds nothing. */
let held: (() => void)[] | null = null;

/** `handler`, called for the current run's events alone, until it is over: an earlier run's can
 *  still be on their way, as can those of a capture thread the core gave up on. */
export function inThisRun<T>(handler: (event: T) => void) {
	const hear = (event: T & OfRun) => {
		if (held) {
			held.push(() => hear(event));
			return;
		}
		noteNumber(event.run);
		const { number, phase } = get(run);
		if (number === event.run && phase !== 'over') handler(event);
	};
	return hear;
}

/** Hold what the runs send until `asked` is done, and hear it then, in its order: a window that
 *  was reloaded during a run has to be told of the run before it can tell whose events these are. */
export async function holdEvents(asked: () => Promise<void>): Promise<void> {
	const waiting: (() => void)[] = [];
	held = waiting;
	try {
		await asked();
	} finally {
		held = null;
		for (const hear of waiting) hear();
	}
}

/** Wait until the run the core says it has stopped is over in this window too. The core sends the
 *  Idle that ends it, and the last captions before that, ahead of its answer. */
export async function runOver(number: number): Promise<void> {
	noteNumber(number);
	let unsubscribe = () => {};
	await new Promise<void>((resolve) => {
		unsubscribe = run.subscribe((current) => {
			if (current.number !== number || current.phase === 'over') resolve();
		});
	});
	unsubscribe();
}

/** Whether a source of the run is active. A paused session is still a session. */
export const sourcesActive = derived(run, ({ phase }) => phase === 'running');

/** Whether the run is on, so that Stop is there and the setup stays locked: a held run too, until
 *  the operator continues or declines it. */
export const isRunning = derived(run, ({ phase }) => phase === 'running' || phase === 'held');

/** Whether the run can still bring captions: until it is over, when it ended by itself too. */
export const mayBringCaptions = derived(
	run,
	({ phase }) => phase !== 'starting' && phase !== 'over'
);

export const sessionStartedAt = derived(run, ({ startedAt }) => startedAt);

/** How far into the run it is now, in ms, on the clock its captions are timed by. */
export function runElapsedMs(): number {
	const { startedAt } = get(run);
	return startedAt === null ? 0 : Math.max(0, Date.now() - startedAt);
}
