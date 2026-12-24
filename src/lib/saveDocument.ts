// One place where the transcript reaches disk, shared by the Save buttons in the monitor and
// by the Save answer in the quit prompt — so both mark the document saved, and both retire the
// crash spool, in exactly the same way.

import { get } from 'svelte/store';

import { locale, t } from './i18n';
import { languageName } from './languages';
import {
	exportOriginal,
	exportTimes,
	loggedLanguage,
	markers,
	markTranscriptSaved,
	transcript
} from './stores';
import { api } from './tauri';
import { recovery } from './recovery';
import {
	formatTranscript,
	transcriptFilename,
	type TranscriptFormat,
	type TranscriptLabels,
	type TranscriptOptions
} from './transcript';
import type { TranscriptLine, TranscriptMarker } from './types';
import { wordDocument } from './wordDocument';

/** What a document written now calls itself and its speakers, in the interface language. */
function exportLabels(): TranscriptLabels {
	const messages = get(t);
	return {
		title: messages.export.title,
		origin: messages.export.origin,
		original: messages.export.original,
		translation: messages.export.translation,
		language: (code) => languageName(code, get(locale)),
		tag: messages.locale.tag,
		section: messages.marker.section
	};
}

/** A transcript as it is saved and copied: in the interface language, with what the operator
 *  chose to have in it (`ExportOptions.svelte`). `languageOf` is for lines this window did not
 *  log itself, those of a saved session. */
export function transcriptDocument(
	lines: TranscriptLine[],
	marks: readonly TranscriptMarker[],
	format: TranscriptFormat,
	createdAt: Date,
	languageOf: TranscriptOptions['languageOf'] = loggedLanguage
): string {
	const options: TranscriptOptions = {
		original: get(exportOriginal),
		times: get(exportTimes),
		markers: marks,
		languageOf
	};
	return format === 'docx'
		? wordDocument(lines, createdAt, exportLabels(), options)
		: formatTranscript(lines, format, createdAt, exportLabels(), options);
}

/**
 * Write the whole log and record what reached disk. Returns the path, or an empty string when
 * there was nothing to write.
 *
 * The spool is dropped afterwards because it only ever existed to cover text that was not on
 * disk. A failure to delete it is not a failure to save — the transcript is safe either way,
 * and the next successful spool write or answered recovery prompt clears it.
 */
export async function saveTranscriptDocument(
	format: TranscriptFormat,
	now = new Date()
): Promise<string> {
	const lines = get(transcript);
	const marks = get(markers);
	if (!lines.length && (!marks.length || format === 'srt')) return '';
	const path = await api.saveTranscript(
		transcriptDocument(lines, marks, format, now),
		transcriptFilename(now, format)
	);
	if (!path) return '';
	markTranscriptSaved(lines, path, marks);
	try {
		if (get(transcript) === lines && get(markers) === marks) await recovery.clear();
	} catch {
		// Deliberately ignored; see above.
	}
	return path;
}
