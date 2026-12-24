// The transcript as an explicit document with a saved/unsaved state, plus the on-disk
// recovery snapshot format. Pure logic — no Svelte, no Tauri — so a long session, a
// duplicate save, a discard and a malformed recovery file can all be tested directly.
//
// Issue #25: the log used to be capped at 1,000 lines and silently truncated, and nothing
// on screen distinguished a saved transcript from one that only existed in memory.

import { ORIGINS, type Origin, type TranscriptLine, type TranscriptMarker } from './types';
import { isTargetLanguage } from './languages';
import { plainLine } from './plainText';

/** Id meaning "nothing has been saved yet". Line ids start at 1. */
export const NOTHING_SAVED = 0;

/**
 * When the in-memory log gets this long, the operator is told to save.
 *
 * It is a warning, not a cap: nothing is ever dropped. At roughly ten finalized lines per
 * minute of speech this is around six hours of continuous captioning, so reaching it means
 * an unusually long session rather than a runaway.
 */
export const TRANSCRIPT_WARN_LINES = 4000;

/** Highest line id in a newest-first log; `NOTHING_SAVED` when the log is empty. */
export function newestLineId(newestFirst: TranscriptLine[]): number {
	return newestFirst.length ? newestFirst[0].id : NOTHING_SAVED;
}

/** Highest id among a log's lines and its markers, which share one counter: a marker added
 *  after the last line makes the document newer, and unsaved, as a line does. */
export function newestDocumentId(
	newestFirst: TranscriptLine[],
	markers: readonly TranscriptMarker[] = []
): number {
	return markers.reduce((newest, marker) => Math.max(newest, marker.id), newestLineId(newestFirst));
}

// ---- Markers -----------------------------------------------------------------
// The operator's markers (a talk starting, a speaker's name) are kept beside the lines, in
// the recovery spool and the history log as well as in memory, and are read back as warily as
// a line: from a file that may have been edited or cut short.

/** The longest marker label, in characters: a heading, not a note. */
export const MARKER_LABEL_MAX = 80;

/** A marker label as it is kept: one line, without control characters, at most
 *  `MARKER_LABEL_MAX` characters (code points, so a cut never splits one). */
export function cleanMarkerLabel(value: unknown): string {
	return plainLine(value, MARKER_LABEL_MAX);
}

/** Read one marker out of a stored document, or null if it is not one. */
export function readMarker(value: unknown): TranscriptMarker | null {
	if (typeof value !== 'object' || value === null) return null;
	const marker = value as Record<string, unknown>;
	if (
		typeof marker.id !== 'number' ||
		!Number.isSafeInteger(marker.id) ||
		marker.id < 1 ||
		typeof marker.atMs !== 'number' ||
		!Number.isFinite(marker.atMs) ||
		marker.atMs < 0 ||
		typeof marker.label !== 'string'
	)
		return null;
	return { id: marker.id, atMs: Math.round(marker.atMs), label: cleanMarkerLabel(marker.label) };
}

/** A marker's own fields and nothing else, for writing to disk. */
export function markerRecord(marker: TranscriptMarker): TranscriptMarker {
	return { id: marker.id, atMs: marker.atMs, label: marker.label };
}

/**
 * Whether the document holds finalized text that has not reached disk.
 *
 * Compared by line id rather than by a boolean flag so that saving twice with nothing new
 * in between stays saved, while one new line after a save makes the document unsaved again.
 * Ids are monotonic for the lifetime of the app, so a `Clear` followed by a fresh run cannot
 * make stale text look saved.
 */
export function isDirty(
	newestFirst: TranscriptLine[],
	savedLineId: number,
	markers: readonly TranscriptMarker[] = []
): boolean {
	return newestDocumentId(newestFirst, markers) > savedLineId;
}

// ---- Recovery snapshot ------------------------------------------------------
// Written to the app's own local data directory when the operator opts in, so a crash or a
// power cut does not take the session with it. It holds finalized caption lines and nothing
// else: no API key, no audio, no device name, no provider identity.

export const RECOVERY_VERSION = 1;

export interface RecoverySnapshot {
	version: number;
	/** ISO-8601 UTC, for the "recovered from …" line in the restore offer. */
	savedAt: string;
	/** Same order as the store: newest first. */
	lines: TranscriptLine[];
	/** The operator's markers, newest first. Absent when there are none, and in a spool
	 *  written before markers existed; a build without them ignores the field. */
	markers?: TranscriptMarker[];
}

/** Serialize the log for the recovery file. Only the caption's own fields are written, and
 *  each marker's. */
export function encodeRecovery(
	newestFirst: TranscriptLine[],
	savedAt: Date,
	markers: readonly TranscriptMarker[] = []
): string {
	const snapshot: RecoverySnapshot = {
		version: RECOVERY_VERSION,
		savedAt: savedAt.toISOString(),
		...(markers.length ? { markers: markers.map(markerRecord) } : {}),
		lines: newestFirst.map((line) => ({
			id: line.id,
			text: line.text,
			sourceText: line.sourceText,
			origin: line.origin,
			...(line.lane ? { lane: line.lane } : {}),
			...(line.language ? { language: line.language } : {}),
			...(line.played ? { played: line.played } : {}),
			// Spread rather than assign: a line with no timing must not gain two `undefined`
			// keys, which `JSON.stringify` drops anyway but which would make a round-trip
			// comparison in a test misleadingly pass.
			...timingOf(line)
		}))
	};
	return JSON.stringify(snapshot);
}

/**
 * A line's interval, or nothing — the shape `encodeRecovery` spreads and `readLine` returns.
 *
 * A usable cue has both ends present, real, non-negative and in order. A cue that ends
 * before it starts is not a rounding error, it is a corrupt file, and it would produce a
 * subtitle track that no two players agree on how to show.
 */
function timingOf(line: {
	startMs?: unknown;
	endMs?: unknown;
}): { startMs: number; endMs: number } | Record<string, never> {
	const { startMs, endMs } = line;
	if (
		typeof startMs !== 'number' ||
		typeof endMs !== 'number' ||
		!Number.isFinite(startMs) ||
		!Number.isFinite(endMs) ||
		startMs < 0 ||
		endMs < startMs
	) {
		return {};
	}
	return { startMs, endMs };
}

/**
 * Read one line out of a snapshot, or null if it is not a caption at all.
 *
 * Timing is treated more leniently than the caption itself, and deliberately: a spool
 * written before timing existed has none, and one that was truncated mid-write may have
 * half an interval. Neither is a reason to throw away words the operator cannot get back —
 * the line returns without timing, and only the timed export is poorer for it.
 */
export function readLine(value: unknown): TranscriptLine | null {
	if (typeof value !== 'object' || value === null) return null;
	const line = value as Record<string, unknown>;
	if (
		typeof line.id !== 'number' ||
		!Number.isFinite(line.id) ||
		typeof line.text !== 'string' ||
		typeof line.sourceText !== 'string' ||
		typeof line.origin !== 'string' ||
		!(ORIGINS as readonly string[]).includes(line.origin)
	) {
		return null;
	}
	return {
		id: line.id,
		text: line.text,
		sourceText: line.sourceText,
		origin: line.origin as Origin,
		// Only the second language is marked; anything else reads as the first.
		...(line.lane === 1 ? { lane: 1 as const } : {}),
		...(isTargetLanguage(line.language) ? { language: line.language } : {}),
		...(line.played === 'demo' || line.played === 'recording' ? { played: line.played } : {}),
		...timingOf(line)
	};
}

/**
 * Read a recovery file back. It is untrusted input — it survived a crash, it may have been
 * truncated mid-write, and it sits in a directory the user can edit — so anything that is
 * not a complete, current-version snapshot with at least one usable line or marker yields null and the
 * app carries on as if there were nothing to recover.
 */
export function decodeRecovery(raw: string): RecoverySnapshot | null {
	let parsed: unknown;
	try {
		parsed = JSON.parse(raw);
	} catch {
		return null;
	}
	if (typeof parsed !== 'object' || parsed === null) return null;
	const snapshot = parsed as Record<string, unknown>;
	if (snapshot.version !== RECOVERY_VERSION) return null;
	if (typeof snapshot.savedAt !== 'string' || Number.isNaN(Date.parse(snapshot.savedAt))) {
		return null;
	}
	if (!Array.isArray(snapshot.lines)) return null;
	const lines = snapshot.lines.map(readLine).filter((line) => line !== null);
	// A damaged marker is left out rather than costing the lines around it.
	const markers = Array.isArray(snapshot.markers)
		? snapshot.markers.map(readMarker).filter((marker) => marker !== null)
		: [];
	if (!lines.length && !markers.length) return null;
	return {
		version: RECOVERY_VERSION,
		savedAt: snapshot.savedAt,
		lines,
		...(markers.length ? { markers } : {})
	};
}

// ---- Quit ------------------------------------------------------------------

/** What the operator chose in the unsaved-transcript prompt. */
export type CloseChoice = 'save' | 'discard' | 'cancel';

/**
 * Whether the Rust core should intercept a window close.
 *
 * A running session counts even with an empty transcript: closing mid-session has to stop
 * capture and let the provider flush its last turn before the document can be finalized,
 * which cannot happen if the window has already gone. So does one that ended by itself, until
 * it is over. When neither holds, close is left alone entirely, so an unresponsive front-end can
 * never make the window unclosable.
 *
 * `atRisk` is caption text that would be lost (`transcriptAtRisk`), and `dictated` is dictated
 * text that is in this window only: it is in no transcript, so nothing else would hold the close
 * for it.
 *
 * The tray preference is guarded separately (`lifecycle::CloseGuard::set_close_to_tray`),
 * because it is a standing setting rather than something the session state decides.
 */
export function shouldGuardClose(atRisk: boolean, running: boolean, dictated = false): boolean {
	return atRisk || running || dictated;
}

// ---- What clicking the X means ----------------------------------------------

/** The three things a close can turn into. `explain-then-hide` is the first hide only: an
 *  app that vanishes from the taskbar and keeps running has to say so once, or it reads as
 *  a crash. */
export type CloseAction = 'quit' | 'hide' | 'explain-then-hide';

export function closeAction(closeToTray: boolean, explained: boolean): CloseAction {
	if (!closeToTray) return 'quit';
	return explained ? 'hide' : 'explain-then-hide';
}
