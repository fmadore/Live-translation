import { readStored } from './persisted';
import type { OverlayFit } from './types';

export type CaptionLayout = 'fit' | 'compact' | 'stable';
export const CAPTION_LAYOUT_KEY = 'overlay.captionLayout';
export const DEFAULT_CAPTION_LAYOUT: CaptionLayout = 'fit';

/** The original speech under a translation is set this much smaller than the caption. */
export const ORIGINAL_SCALE = 0.6;
/** Space between a caption and the original under it, in px. */
export const ORIGINAL_GAP = 4;

/** Height of `lines` lines of original speech under a caption set at `fontSize`. */
export function originalHeight(fontSize: number, lines: number): number {
	return lines * Math.ceil(ORIGINAL_SCALE * fontSize * 1.34);
}

/** The space between caption rows, and the tighter space they close up to when the window is
 *  too shallow to give every row a line at the chosen size. */
const ROW_GAP = 18;
export const TIGHT_ROW_GAP = 6;

/** The space inside one speaker's rows, and between one speaker and the next. */
interface RowGaps {
	gap: number;
	speakerGap: number;
}

/** With two speakers on screen, the two rows of one captioned in two languages sit closer to
 *  each other than to the other speaker's, so the pair reads as one person. They take no more
 *  room together than evenly spaced rows would. One speaker alone has nobody to be told apart
 *  from, and keeps the even gap between the languages. */
function rowGaps(rows: number, speakers: number, tight: boolean): RowGaps {
	if (speakers === 1 || speakers >= rows) {
		const gap = tight ? TIGHT_ROW_GAP : ROW_GAP;
		return { gap, speakerGap: gap };
	}
	return tight ? { gap: 3, speakerGap: 9 } : { gap: 10, speakerGap: 26 };
}

/** The height all the gaps take together. */
function gapHeight({ gap, speakerGap }: RowGaps, rows: number, speakers: number): number {
	return gap * (rows - speakers) + speakerGap * (speakers - 1);
}
/** The operator's own floor (`OVERLAY_FONT_MIN`): rows are shrunk to it, closing up and
 *  dropping the original speech before they go any smaller. */
const MIN_ROW_FONT = 20;
/** The hard floor, below the operator's: a row too shallow for a line at 20 px still shows
 *  its caption, smaller, rather than its label alone. Text beats no text. */
export const LEAST_ROW_FONT = 12;

/**
 * The largest size, up to the operator's `fontSize`, at which a row `rowHeight` deep holds one
 * line (with the original shown, one line of each and the gap between). It can come out
 * below any floor, or zero: `fitRows` decides what to do then.
 */
export function rowFontSize(fontSize: number, rowHeight: number, original = false): number {
	const perPixel = 1.34 + (original ? ORIGINAL_SCALE * 1.34 : 0);
	// `originalHeight` rounds up, so a pixel is kept back for it.
	const room = rowHeight - (original ? ORIGINAL_GAP + 1 : 0);
	return Math.max(0, Math.min(fontSize, Math.floor(room / perPixel)));
}

/** How the caption rows share the window; see `fitRows`. */
export interface RowFit {
	/** The size the rows are drawn at. */
	font: number;
	/** The space between one speaker's rows, in px (`rowGaps`). */
	gap: number;
	/** The space between one speaker and the next, in px. */
	speakerGap: number;
	/** Each row's share of the height, in px. */
	rowHeight: number;
	/** Whether the original speech keeps its line under the translation. */
	original: boolean;
	/** False when even `LEAST_ROW_FONT` has no room for a line: the rows are clipped. */
	room: boolean;
}

/**
 * How `rows` caption rows share `height` px at the operator's `fontSize`, with the original
 * speech under them when `original`. `speakers` is how many people the rows belong to: fewer
 * than `rows` when someone is captioned in two languages (`rowGaps`). A strip sized for one source is split when a second
 * source or caption language speaks, and with two of each a 160 px strip gives each row 18 px:
 * a row with no room for a line showed its label and no caption at all. So, in order, until
 * every row holds a line:
 *
 * 1. the chosen size, rows at their full gaps;
 * 2. the rows close up to the tight gaps and shrink, down to 20 px;
 * 3. the original speech gives up its line, so the translation keeps one at 20 px or more;
 * 4. smaller than 20 px, down to `LEAST_ROW_FONT`.
 *
 * The window is never resized for it: where it sits and how tall it is are the operator's,
 * and Snap to bottom gives the chosen size its room back.
 */
export function fitRows(
	fontSize: number,
	height: number,
	rows: number,
	original = false,
	speakers = rows
): RowFit {
	const count = Math.max(1, rows);
	const people = Math.max(1, speakers);
	const attempt = (tight: boolean, withOriginal: boolean) => {
		const gaps = rowGaps(count, people, tight);
		const rowHeight = Math.max(0, (height - gapHeight(gaps, count, people)) / count);
		const font = rowFontSize(fontSize, rowHeight, withOriginal);
		return { font, ...gaps, rowHeight, original: withOriginal, room: true };
	};
	const roomy = attempt(false, original);
	if (roomy.font >= fontSize) return roomy;
	const floor = Math.min(fontSize, MIN_ROW_FONT);
	if (original) {
		const closed = attempt(true, true);
		if (closed.font >= floor) return closed;
	}
	const plain = attempt(true, false);
	if (plain.font >= floor) return plain;
	return {
		...plain,
		font: Math.max(LEAST_ROW_FONT, plain.font),
		room: plain.font >= LEAST_ROW_FONT
	};
}

/**
 * The size a notice on the overlay is set at: the largest whole size from `max` down to
 * `LEAST_ROW_FONT` at which `fits` says the whole notice is inside the strip, or the least of
 * them when none is (the notice is then clipped, as a row with no room is). `fits` is a layout
 * measurement, so this asks it as few times as a binary search needs. A notice is never cut
 * like a caption: it is short, and it is read whole or not at all.
 */
export function fitNoticeFont(max: number, fits: (font: number) => boolean): number {
	const top = Math.floor(max);
	if (fits(top)) return top;
	let low = Math.min(LEAST_ROW_FONT, top);
	let high = top - 1;
	while (low < high) {
		const mid = Math.ceil((low + high) / 2);
		if (fits(mid)) low = mid;
		else high = mid - 1;
	}
	return low;
}

/** Bottom alignment is a subtitle strip; manually resizing still permits more context. With
 *  the original shown, each row also gets one line of it. */
export function bottomCaptionHeight(
	fontSize: number,
	visibleRows: number,
	layout: CaptionLayout,
	original = false,
	speakers = visibleRows
): number {
	// Up to four rows: two sources, each in two caption languages.
	const rows = Math.max(1, Math.min(4, visibleRows));
	const people = Math.max(1, Math.min(rows, speakers));
	const gaps = rowGaps(rows, people, false);
	const originalRow = original ? originalHeight(fontSize, 1) + ORIGINAL_GAP : 0;
	const textHeight = (2 * fontSize * 1.34 + originalRow) * rows + gapHeight(gaps, rows, people);
	return Math.max(160, Math.ceil(layout === 'compact' ? textHeight / 0.85 : textHeight + 32));
}

export function isCaptionLayout(value: unknown): value is CaptionLayout {
	return value === 'fit' || value === 'compact' || value === 'stable';
}

export function loadCaptionLayout(): CaptionLayout {
	const value = readStored(CAPTION_LAYOUT_KEY);
	return isCaptionLayout(value) ? value : DEFAULT_CAPTION_LAYOUT;
}

/** The most of one turn, or of one source's reading context, that any caption view lays out.
 *  Far more than a projector region or the operator's stage can show, and the bound on what
 *  each update costs while a turn streams for minutes of continuous speech. The transcript
 *  keeps every word; this is presentation only. */
export const CAPTION_TAIL_CHARS = 12_000;

/** Bounded reading context, separate from the full session transcript. */
export function appendCaptionHistory(history: string, text: string): string {
	return `${history} ${text}`.replace(/\s+/g, ' ').trim().slice(-CAPTION_TAIL_CHARS);
}

/** How far Stable reading's cut into a long turn moves at a time; see `stableTurnTail`. */
const STABLE_TURN_STEP = 2_000;

/**
 * The part of a turn Stable reading lays out: all of it up to `CAPTION_TAIL_CHARS`, and past
 * that its newest `CAPTION_TAIL_CHARS - STABLE_TURN_STEP` to `CAPTION_TAIL_CHARS` characters,
 * from a word start. The trim at rendered line starts only ever takes context, so a turn that
 * streams for minutes was laid out whole on every update. The cut moves in steps rather than
 * with every word, and lands thousands of characters above anything on screen, so the lines
 * being read keep their wrap. Nothing is cut from a turn that fits; the caller drops the
 * context in front of one that was cut.
 */
export function stableTurnTail(text: string): string {
	const over = text.length - CAPTION_TAIL_CHARS;
	if (over <= 0) return text;
	let cut = Math.ceil(over / STABLE_TURN_STEP) * STABLE_TURN_STEP;
	const space = text.slice(cut, cut + 64).search(/\s/);
	if (space !== -1) cut += space + 1;
	return text.slice(cut);
}

/** Keep the last `limit` characters, cutting on a word boundary, behind an ellipsis when
 *  anything was cut. */
export function tail(text: string, limit: number): string {
	const t = text.replace(/\s+/g, ' ').trim();
	if (t.length <= limit) return t;
	let cut = t.length - limit;
	// Don't start mid-word: jump to the next space if it's close.
	const sp = t.indexOf(' ', cut);
	if (sp !== -1 && sp - cut < 24) cut = sp + 1;
	return '… ' + t.slice(cut);
}

/**
 * Keep the newest words using the actual rendered height, including the live caret.
 *
 * Every call to `fits` is a synchronous layout, and in Fit window the text carries up to
 * 12,000 characters of context, so the search used to begin by laying out a paragraph far
 * larger than any window. `reach` is the caller's bound on how many characters the region
 * could ever show: the search starts from that tail, and only if even the tail fits — the
 * bound was too tight — does it fall back to the whole text. The result is the same either
 * way; the bound only decides how much is laid out to find it.
 */
export function fitCaptionTail(
	text: string,
	fits: (candidate: string) => boolean,
	reach = Infinity
): string {
	const normalized = text.replace(/\s+/g, ' ').trim();
	if (!normalized) return normalized;
	const cut = normalized.length > reach ? normalized.indexOf(' ', normalized.length - reach) : -1;
	if (cut !== -1) {
		const tail = normalized.slice(cut + 1);
		if (!fits('… ' + tail)) return fitWords(tail.split(' '), fits);
	}
	if (fits(normalized)) return normalized;
	return fitWords(normalized.split(' '), fits);
}

/** The newest words that fit behind an ellipsis, given that all of `words` do not. */
function fitWords(words: string[], fits: (candidate: string) => boolean): string {
	let low = 1;
	let high = words.length;
	while (low < high) {
		const mid = Math.floor((low + high) / 2);
		if (fits('… ' + words.slice(mid).join(' '))) high = mid;
		else low = mid + 1;
	}
	if (low < words.length) return '… ' + words.slice(low).join(' ');
	// A single long token can exceed the region. Keep its newest Unicode code points.
	const chars = Array.from(words.at(-1) ?? '');
	low = 0;
	high = chars.length;
	while (low < high) {
		const mid = Math.floor((low + high) / 2);
		if (fits('… ' + chars.slice(mid).join(''))) high = mid;
		else low = mid + 1;
	}
	const result = '… ' + chars.slice(low).join('');
	return fits(result) ? result : '';
}

/**
 * More characters than a `width` × `height` region could show at `lineHeight`: two rows of
 * slack, and an average glyph a fifth of the line height wide — narrower than any caption
 * face's average, so the figure only ever bounds the search in `fitCaptionTail`.
 */
export function captionReach(width: number, height: number, lineHeight: number): number {
	if (width <= 0 || height <= 0 || lineHeight <= 1) return Infinity;
	return Math.ceil(((Math.floor(height / lineHeight) + 2) * width) / (lineHeight * 0.2));
}

/**
 * The first character offset that sits on rendered line `line` or below, given `lineOf`, the
 * line each character is laid out on (never decreasing along the text). 0 when no character
 * reaches that line. Stable reading cuts its context here: text that starts a line wraps
 * from there exactly as it did before the cut, so no line after it moves.
 */
export function firstOffsetOnLine(
	length: number,
	lineOf: (offset: number) => number,
	line: number
): number {
	if (line <= 0 || length === 0 || lineOf(length - 1) < line) return 0;
	let low = 0;
	let high = length - 1;
	while (low < high) {
		const mid = Math.floor((low + high) / 2);
		if (lineOf(mid) >= line) high = mid;
		else low = mid + 1;
	}
	return low;
}

/** A fit report as the operator window keeps it: null when no rows are drawn, or when the
 *  report is not one (the core checks the shape; this checks the numbers). */
export function readFit(fit: OverlayFit): OverlayFit | null {
	const valid =
		Number.isFinite(fit.fontSize) &&
		fit.fontSize > 0 &&
		Number.isInteger(fit.rows) &&
		typeof fit.squeezed === 'boolean' &&
		typeof fit.originalHidden === 'boolean' &&
		typeof fit.room === 'boolean';
	return valid && fit.rows > 0 ? fit : null;
}
