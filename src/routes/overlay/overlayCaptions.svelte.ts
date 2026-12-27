// What the overlay shows: one current turn per track — a source in one caption language — the
// finished turn before it, and that track's reading context, plus when each of them expires. Kept apart from the window so it
// can be exercised without fonts, a ResizeObserver or a Tauri window.

import {
	appendCaptionHistory,
	CAPTION_TAIL_CHARS,
	stableTurnTail,
	tail,
	type CaptionLayout
} from '#lib/captionLayout.js';
import { createFillerFilter } from '#lib/cleanSpeech.js';
import { isLocalWhisper } from '#lib/providers.js';
import {
	createCaptionPresenter,
	holdSeconds,
	LOCAL_HOLD_SECONDS,
	type CaptionPace
} from '#lib/reading.js';
import { captionBudget, clampOverlayWidth } from '#lib/appearance.js';
import { TRACK_ORDER, trackLane, trackOf, trackOrigin } from '#lib/types.js';
import type { Caption, Lane, Origin, StatusUpdate, Track } from '#lib/types.js';

/** An in-progress line that stalls (no turn-complete arriving) clears after this. A local model's
 *  does not stall: its window of speech goes on, or the computer is too slow to read it again
 *  before its end, so the line stays as long as a finished one. */
const INTERIM_HOLD_MS = 3000;

/** A speaker's previous turn and current turn are usually one continuous sentence, so in
 *  Compact they render as one block: the tail of the finished turn (dimmed) flowing into the
 *  live one, sharing one character budget. Only the room left by the current turn goes to the
 *  lead-in, and only when it is worth reading: a readable fragment of a previous sentence is
 *  the same amount of text in a narrow region as in a wide one. */
const MIN_LEAD_CHARS = 40;

export interface CaptionLine {
	/** The source and caption language this row is. */
	track: Track;
	origin: Origin;
	lane: Lane;
	/** Earlier context, drawn dimmed ahead of the turn. */
	lead: string;
	text: string;
	interim: boolean;
	/** The turn's original speech, shown smaller under a translation. Empty when the option
	 *  is off, in Stable reading, and for subtitles, which have no separate original. */
	original: string;
	/** BCP 47 language code reported by the provider for this turn, when any. */
	detectedLanguage?: string;
}

export interface ReadingSettings {
	layout: CaptionLayout;
	hideFillers: boolean;
	/** What Hide filler words removes; see `createFillerFilter`. */
	fillerWords: readonly string[];
	/** Seconds a finished Fit/Compact caption stays up. */
	hold: number;
	pace: CaptionPace;
	/** Compact line measure, in `ch`. */
	width: number;
	/** Show the original speech under each translated caption. */
	showOriginal: boolean;
}

export function createOverlayCaptions(initial: ReadingSettings) {
	// All keyed by track: a source in one caption language. With one language that is the
	// origin itself, so the fixtures and a single-language session read exactly as before.
	let current = $state<Partial<Record<Track, Caption>>>({});
	let previous = $state<Partial<Record<Track, string>>>({});
	let history = $state<Partial<Record<Track, string>>>({});
	let layout = $state(initial.layout);
	let hideFillers = $state(initial.hideFillers);
	let fillerWords = $state.raw(initial.fillerWords);
	let hold = $state(initial.hold);
	let pace = $state(initial.pace);
	let width = $state(initial.width);
	let showOriginal = $state(initial.showOriginal);
	/** The only caption language shown, as its lane, when the other one has its own display. */
	let only = $state<Lane | undefined>(undefined);
	const timers: Partial<Record<Track, ReturnType<typeof setTimeout>>> = {};
	/** When each track's current caption came. */
	const came: Partial<Record<Track, number>> = {};
	/** What each track showed before its current turn, for when that one is taken back. */
	let before: Partial<
		Record<Track, { turn: Caption; came: number; previous?: string; history?: string }>
	> = {};
	/** The sources a model on this computer is captioning, a window of speech at a time. */
	const inWindows = new Set<Origin>();
	/** Runs once a session is over, in Stable reading: its last lines go when it ends. */
	let leaving: ReturnType<typeof setTimeout> | undefined;

	// Compact keeps captions subtitle-sized. A turn streams until it completes, which during
	// continuous speech can run for many sentences, so only the most recent slice of it is
	// shown. The budget follows the measure, so the block stays the same number of lines
	// however wide the operator sets it; see `captionBudget`.
	const maxChars = $derived(captionBudget(width));

	/** Display cleanup as it stands: the operator's words while Hide filler words is on, nothing
	 *  otherwise. Compiled again only when either changes, not per caption. */
	const clean = $derived(createFillerFilter(hideFillers ? fillerWords : []));

	/** Add a finished turn to an origin's reading context. Stable reading cleans the turn once,
	 *  here, so its history is exactly the text on screen: the overlay trims it at rendered
	 *  line starts (`trimStable`), and a later change to the toggle or the word list then
	 *  applies to new turns rather than re-wrapping every line already read. */
	function joinHistory(track: Track, turn: string): string {
		if (layout !== 'stable') return appendCaptionHistory(history[track] ?? '', turn);
		// Shown on another display, it has no line here to trim it, and no line here to move.
		if (only !== undefined && trackLane(track) !== only)
			return appendCaptionHistory(history[track] ?? '', clean(turn));
		return `${history[track] ?? ''} ${clean(turn)}`;
	}

	/** Auto-hide an origin's caption so the overlay never sits on a stale line over the
	 *  slides. Always re-armed: even when a turn ends on an interim update and no
	 *  turn-complete ever arrives, the line has to disappear on its own. `since` is when it
	 *  came, for one that has been up for a while. */
	function scheduleExpiry(c: Caption, since = performance.now()) {
		const track = trackOf(c.origin, c.lane);
		const local = inWindows.has(c.origin);
		const finished = local ? Math.max(hold, LOCAL_HOLD_SECONDS) : hold;
		const stays = c.final || local ? finished * 1000 : INTERIM_HOLD_MS;
		const expire = () => {
			if (layout === 'stable') return;
			delete current[track];
			delete previous[track];
			delete history[track];
			delete before[track];
		};
		came[track] = since;
		clearTimeout(timers[track]);
		const left = since + stays - performance.now();
		if (left > 0) timers[track] = setTimeout(expire, left);
		else expire();
	}

	function rescheduleAll() {
		for (const c of Object.values(current)) if (c) scheduleExpiry(c);
	}

	/** Follow which engine each source runs, from its statuses: only a local one names itself, and
	 *  a cloud one that takes its place begins by connecting. Once the source has ended, no
	 *  window is on its way and what is on screen has the operator's pause left. */
	function followEngine({ engine, state, origin }: StatusUpdate) {
		if (state === 'idle' || state === 'error') {
			const ended = origin ? [origin] : [...inWindows];
			for (const each of ended) {
				if (!inWindows.delete(each)) continue;
				for (const c of Object.values(current)) if (c?.origin === each) scheduleExpiry(c);
			}
		} else if (origin && engine) {
			if (isLocalWhisper(engine)) inWindows.add(origin);
			else inWindows.delete(origin);
		} else if (origin && state === 'connecting') inWindows.delete(origin);
	}

	const presenter = createCaptionPresenter(
		(c) => {
			const track = trackOf(c.origin, c.lane);
			const cur = current[track];
			// A withdrawn turn (a room-microphone line repeating the system audio, `echo.rs`, or
			// what a local model took a noise for, `whisper/pipeline.rs`) leaves the screen and
			// joins nothing. The one it took the place of has the rest of its time.
			if (c.final && !c.text.trim()) {
				if (cur?.turnId !== c.turnId) return;
				const last = before[track];
				delete before[track];
				delete current[track];
				if (!last) return;
				current[track] = last.turn;
				previous[track] = last.previous;
				history[track] = last.history;
				scheduleExpiry(last.turn, last.came);
				return;
			}
			// A caption for a new turn of this track: keep the finished text as the dimmed
			// lead-in to the fresh one. A turn can end without ever being flagged final, so this
			// keys off the turn id changing rather than on `cur.final`.
			if (cur && cur.turnId !== c.turnId && cur.text.trim()) {
				before[track] = {
					turn: { ...cur, final: true },
					came: came[track] ?? 0,
					previous: previous[track],
					history: history[track]
				};
				previous[track] = cur.text;
				history[track] = joinHistory(track, cur.text);
			}
			current[track] = c;
			scheduleExpiry(c);
		},
		() => pace
	);

	/** One track's row, derived on its own: a caption for one track lays out that track's row
	 *  again and leaves the others as they were, rather than cleaning and cutting every track's
	 *  text on every delta. */
	function trackLine(track: Track) {
		const lane = trackLane(track);
		// The context before the current turn, derived apart from the row so it is cleaned when a
		// turn joins it rather than on every caption. Stable reading's history is stored already
		// cleaned — see `joinHistory` — and is shown as it is.
		const context = $derived(
			layout === 'fit' ? clean(history[track] ?? '') : (history[track] ?? '')
		);
		const line = $derived.by<CaptionLine | undefined>(() => {
			const caption = current[track];
			if (!caption) return undefined;
			// Every layout lays out a bounded turn. Stable reading cuts a long one in steps, far
			// above the lines on screen, and then has no room for the context before it.
			const stableText = layout === 'stable' ? stableTurnTail(caption.text) : '';
			const text =
				layout === 'stable'
					? stableText
					: layout === 'fit'
						? caption.text.slice(-CAPTION_TAIL_CHARS)
						: tail(caption.text, maxChars);
			const room = maxChars - text.length;
			const lead =
				layout === 'stable'
					? stableText.length < caption.text.length
						? ''
						: context
					: layout === 'fit'
						? context
						: room >= MIN_LEAD_CHARS
							? tail(previous[track] ?? '', room)
							: '';
			// Stable reading is one flowing paragraph of context; a second, separately
			// scrolling language under it would be two things to read at once. A second caption
			// language heard the same speech, so the original goes under the first one shown. It
			// streams as long as the caption does, so it is bounded as the caption is: to the
			// Compact budget, or in Fit to the tail the fitting search is handed.
			const source =
				showOriginal && layout !== 'stable' && lane === (only ?? 0)
					? tail(caption.sourceText, layout === 'compact' ? maxChars : CAPTION_TAIL_CHARS)
					: '';
			return {
				track,
				origin: trackOrigin(track),
				lane,
				lead: layout === 'compact' ? clean(lead) : lead,
				text: clean(text, caption.final),
				interim: !caption.final,
				original: clean(source, caption.final),
				detectedLanguage: caption.detectedLanguage
			};
		});
		return () => line;
	}
	const trackLines = TRACK_ORDER.map(trackLine);

	const lines = $derived<CaptionLine[]>(
		trackLines
			.flatMap((line) => line() ?? [])
			.filter((line) => only === undefined || line.lane === only)
			// A turn with nothing to read yet, or only words that are hidden, takes no room: the
			// window paints its scrim behind any row.
			.filter((line) => line.lead || line.text || line.original)
	);

	function clearAll() {
		current = {};
		previous = {};
		history = {};
		before = {};
		for (const timer of Object.values(timers)) clearTimeout(timer);
		clearTimeout(leaving);
		leaving = undefined;
	}

	return {
		get lines() {
			return lines;
		},
		get layout() {
			return layout;
		},
		get width() {
			return width;
		},
		/** A caption event from the core, paced by the reading preference. */
		push(caption: Caption) {
			presenter.push(caption);
		},
		/** A session or source ending: commit or drop what is buffered. Stable reading's text goes
		 *  with the session, once there has been time to read its last words, which come just before
		 *  the end; or at once when another session begins. */
		status(status: StatusUpdate) {
			if (leaving && status.origin) clearAll();
			if (status.state === 'idle' || status.state === 'error') {
				if (!status.origin) presenter.flush();
				presenter.clear(status.origin, status.lane);
			}
			followEngine(status);
			if (layout === 'stable' && status.state === 'idle' && !status.origin) {
				clearTimeout(leaving);
				leaving = setTimeout(clearAll, hold * 1000);
			}
		},
		setHold(seconds: number) {
			hold = holdSeconds(seconds);
			rescheduleAll();
		},
		setPace(next: CaptionPace) {
			pace = next;
			presenter.flush();
		},
		setHideFillers(hide: boolean) {
			hideFillers = hide;
		},
		setFillerWords(words: readonly string[]) {
			fillerWords = words;
		},
		setShowOriginal(show: boolean) {
			showOriginal = show;
		},
		get only() {
			return only;
		},
		/** Show one caption language only, by its lane, or all of them. The other's captions are
		 *  still followed, so a change of mind shows what is being said now. */
		setOnly(lane: Lane | undefined) {
			only = lane;
		},
		setLayout(next: CaptionLayout) {
			if (next === layout) return;
			layout = next;
			if (layout !== 'stable') rescheduleAll();
			// Stable reading keeps its history cleaned; context carried over from another layout is
			// cleaned once, on the way in.
			const adapt = (text: string) =>
				layout === 'stable' ? clean(text) : appendCaptionHistory('', text);
			for (const track of TRACK_ORDER) {
				if (history[track]) history[track] = adapt(history[track]);
				const last = before[track];
				if (last?.history) last.history = adapt(last.history);
			}
		},
		setWidth(ch: number) {
			width = clampOverlayWidth(ch);
		},
		/** Drop the first `chars` characters of Stable reading's context, as measured at a
		 *  rendered line start by the caption line. */
		trimStable(track: Track, chars: number) {
			history[track] = (history[track] ?? '').slice(chars);
		},
		/** Show fixed content, for a browser preview with no core behind it. */
		show(content: {
			current: Partial<Record<Origin, Caption>>;
			previous?: Partial<Record<Origin, string>>;
			history?: Partial<Record<Origin, string>>;
		}) {
			current = content.current;
			previous = content.previous ?? {};
			history = content.history ?? {};
		},
		dispose() {
			presenter.clear();
			for (const timer of Object.values(timers)) clearTimeout(timer);
			clearTimeout(leaving);
		}
	};
}
