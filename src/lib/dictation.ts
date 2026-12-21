// Pure helpers for quick dictation to clipboard: building the microphone-only start options
// and joining dictated turns into clean plain prose ready to paste.

import { createFillerFilter } from './cleanSpeech';
import type { StartOptions } from './types';

/** CJK characters and full-width sentence/clause punctuation that do not take an ASCII space
 *  between adjacent turns. */
const CJK_START = /^[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}]/u;
const CJK_END = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}。！？、，；：]$/u;

/** Build per-launch options for a quick dictation run from the operator's saved setup:
 *  microphone only, single caption language, no echo guard, no rehearsal, and flagged as
 *  dictation so the core keeps captions off the overlay and out of Zoom. */
export function buildDictationOptions(setup: StartOptions): StartOptions {
	const { rehearsal: _rehearsal, ...rest } = setup;
	void _rehearsal;
	return {
		...rest,
		source: 'microphone',
		secondTargetLanguage: null,
		dropMicEcho: false,
		dictate: true
	};
}

/** Join non-empty dictated segments into natural prose, preserving CJK spacing rules and
 *  normalising internal runs of whitespace within each turn. */
export function joinDictationSegments(segments: readonly string[]): string {
	let result = '';
	for (const raw of segments) {
		const piece = raw.trim().replace(/\s+/gu, ' ');
		if (!piece) continue;
		if (!result) {
			result = piece;
		} else if (CJK_END.test(result) && CJK_START.test(piece)) {
			result += piece;
		} else {
			result += ` ${piece}`;
		}
	}
	return result;
}

/** Format dictated segments for the clipboard. Honours the operator's Hide filler words
 *  setting when turned on, then joins non-empty turns cleanly. */
export function formatDictationText(
	segments: readonly string[],
	options: { cleanSpeech?: boolean; fillerWords?: readonly string[] } = {}
): string {
	const filter =
		options.cleanSpeech && options.fillerWords?.length
			? createFillerFilter(options.fillerWords)
			: null;
	const cleaned = filter ? segments.map((segment) => filter(segment, true)) : segments;
	return joinDictationSegments(cleaned);
}
