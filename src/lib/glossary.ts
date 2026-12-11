// The operator's names and terms: speaker names, institutions, acronyms and jargon the speech
// engine is asked to favour for a whole session — Voxtral's `context_bias`, Gemini Transcribe's
// `customVocabulary`, OpenAI's `keywords`, Qwen's phrases and local Whisper's decoder prompt
// (`providerTakesGlossary`; see `docs/mistral-realtime-api.md#glossary`). Part of the session setup, so it is saved with the
// last setup and in meeting profiles, and kept whichever engine is selected. The Rust core
// checks every Start against the same rules and refuses a list that breaks them, so nothing
// here may ever produce one.

import type { Provider } from './types';

/** Bounds on what the list can hold, as the core enforces them (`glossary.rs`; the contract
 *  test holds both sides to the same numbers). A term's length counts code points, as Rust's
 *  `chars()` does, not UTF-16 units. As long as Gemini Transcribe takes. */
export const MAX_GLOSSARY_TERMS = 1000;
export const MAX_GLOSSARY_TERM_LENGTH = 200;
/** How many of the list's first terms Voxtral, OpenAI's transcription and Qwen are sent. */
export const SHORT_LIST_TERMS = 100;

/** How many of the list's first terms `provider` is sent, or `null` for all of them: local
 *  Whisper fits as many as its prompt holds. Mirrors `glossary::engine_limit`. */
export function glossaryEngineLimit(provider: Provider): number | null {
	if (provider === 'gemini-transcribe') return MAX_GLOSSARY_TERMS;
	if (provider === 'mistral' || provider === 'openai-transcribe' || provider === 'qwen')
		return SHORT_LIST_TERMS;
	return null;
}

/** Why an entry was not added. A blank entry is not reported: there is nothing to add. */
export type GlossaryProblem = 'blank' | 'length' | 'duplicate' | 'full';

/** Leading and trailing white space, as JavaScript's `trim` sees it and as Rust's does: Rust
 *  also counts U+0085 (next line), which `trim` keeps. */
const EDGE_SPACE = /^[\s\u0085]+|[\s\u0085]+$/gu;

/** The engine is told each spelling once: `Unesco` and `UNESCO` are one entry. */
const termKey = (term: string) => term.toLowerCase();

/** `list` with `input` added at the end, trimmed and composed, or why it was not added. */
export function addGlossaryTerm(
	list: readonly string[],
	input: string
): { list: string[]; term: string } | { problem: GlossaryProblem } {
	const term = input.normalize('NFC').replace(EDGE_SPACE, '');
	if (!term) return { problem: 'blank' };
	if ([...term].length > MAX_GLOSSARY_TERM_LENGTH) return { problem: 'length' };
	if (list.some((entry) => termKey(entry) === termKey(term))) return { problem: 'duplicate' };
	if (list.length >= MAX_GLOSSARY_TERMS) return { problem: 'full' };
	return { list: [...list, term], term };
}

export function removeGlossaryTerm(list: readonly string[], term: string): string[] {
	return list.filter((entry) => termKey(entry) !== termKey(term));
}

/** A valid list from anything: a stored setup or a meeting profile written by another build.
 *  Each acceptable term once, in order, within the limits; the rest are dropped, not the list. */
export function normalizeGlossary(value: unknown): string[] {
	if (!Array.isArray(value)) return [];
	let list: string[] = [];
	for (const entry of value) {
		if (typeof entry !== 'string') continue;
		const added = addGlossaryTerm(list, entry);
		if ('list' in added) list = added.list;
	}
	return list;
}

/** What an import added and what it left out, by reason. */
export interface GlossaryImport {
	list: string[];
	added: number;
	duplicate: number;
	length: number;
	full: number;
}

/** Each entry of a pasted or imported list: one per line. A line copied from a spreadsheet
 *  keeps its first cell; a `.csv` file (`csv`) gives each record's first field, quotes
 *  understood, so `"Ki-Zerbo, Joseph"` stays one term. A byte-order mark is dropped. */
export function glossaryEntries(text: string, csv = false): string[] {
	const body = text.replace(/^\uFEFF/, '');
	if (csv) return csvFirstFields(body);
	return body.split(/\r\n|\r|\n/).map((line) => line.split('\t')[0]);
}

/** The first field of every CSV record (RFC 4180: a quoted field may hold commas, line
 *  breaks and doubled quotes). */
function csvFirstFields(text: string): string[] {
	const firsts: string[] = [];
	let field = '';
	let column = 0;
	let quoted = false;
	for (let i = 0; i < text.length; i++) {
		const char = text[i];
		if (quoted) {
			if (char !== '"') field += char;
			else if (text[i + 1] === '"') {
				field += '"';
				i++;
			} else quoted = false;
		} else if (char === '"' && field === '') quoted = true;
		else if (char === ',') {
			if (column === 0) firsts.push(field);
			column++;
			field = '';
		} else if (char === '\n' || char === '\r') {
			if (char === '\r' && text[i + 1] === '\n') i++;
			if (column === 0) firsts.push(field);
			column = 0;
			field = '';
		} else field += char;
	}
	if (column === 0 && field !== '') firsts.push(field);
	return firsts;
}

/** `list` with every entry of `entries` added at the end, in order, by the rules of
 *  `addGlossaryTerm`, and a count of what was left out. Blank entries are not counted. */
export function importGlossaryTerms(
	list: readonly string[],
	entries: readonly string[]
): GlossaryImport {
	const result: GlossaryImport = { list: [...list], added: 0, duplicate: 0, length: 0, full: 0 };
	for (const entry of entries) {
		const added = addGlossaryTerm(result.list, entry);
		if ('list' in added) {
			result.list = added.list;
			result.added++;
		} else if (added.problem !== 'blank') result[added.problem]++;
	}
	return result;
}

/** The list as a text file, one term per line: what an import reads back. */
export function glossaryText(list: readonly string[]): string {
	return list.map((term) => `${term}\n`).join('');
}
