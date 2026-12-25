// A transcript as a Word document. This writes the file's text part, `word/document.xml`; the
// core puts it in the package with the styles named here (`src-tauri/src/word.rs`), so that a
// transcript crosses to the core as text in every format.
//
// Two texts of the same speech are set side by side, in a table: a session's two caption
// languages, and the original speech with its translation when it is asked for.

import { captionDirection } from './languages';
import {
	groupTranscript,
	markerTime,
	markerTitle,
	speakerName,
	withMarkers,
	type TranscriptLabels,
	type TranscriptOptions,
	type TranscriptParagraph
} from './transcript';
import type { Origin, TranscriptLine, TranscriptMarker } from './types';

/** What one speaker said: the paragraph in the first caption language, and in the second. */
interface Row {
	id: number;
	origin: Origin;
	played?: TranscriptLine['played'];
	startMs?: number;
	first?: TranscriptParagraph;
	second?: TranscriptParagraph;
}

/** One text of the speech, down the document. */
interface Column {
	heading: string;
	text: (row: Row) => string | undefined;
	language: (row: Row) => string | undefined;
}

// In twentieths of a point, as Word counts: A4, 2 cm of margin, 2.5 cm for who spoke and when.
const PAGE = [11906, 16838] as const;
const MARGIN = 1134;
const SPEAKER = 1418;

/** Speech further apart than the pause that ends a paragraph is not the same speech. */
const NEAR_MS = 5000;

export function wordDocument(
	newestFirst: TranscriptLine[],
	createdAt: Date,
	labels: TranscriptLabels,
	{ original = false, times = false, markers = [], languageOf }: TranscriptOptions = {}
): string {
	const label = (style: string, text: string) => paragraph(style, text, labels.tag);
	const spoken = (p: TranscriptParagraph | undefined) =>
		p && (p.language ?? languageOf?.(p) ?? undefined);

	function columnsOf(rows: Row[]): Column[] {
		const heading = (p: TranscriptParagraph | undefined) =>
			p?.language
				? (labels.language?.(p.language) ?? p.language.toUpperCase())
				: labels.translation;
		const [first, second] = (['first', 'second'] as const).map((side) =>
			rows.find((row) => row[side])
		);
		const columns: Column[] = [];
		// The second language heard the same speech, so the original is the first's.
		if (original && rows.some((row) => row.first?.sourceText))
			columns.push({
				heading: labels.original,
				text: (row) => row.first?.sourceText,
				language: () => undefined
			});
		if (first)
			columns.push({
				heading: heading(first.first),
				text: (row) => row.first?.text,
				language: (row) => spoken(row.first)
			});
		if (second)
			columns.push({
				heading: heading(second.second),
				text: (row) => row.second?.text,
				language: (row) => spoken(row.second)
			});
		return columns;
	}

	function table(rows: Row[], columns: Column[], width: number): string {
		const text = Math.floor((width - SPEAKER) / columns.length);
		const widths = [SPEAKER, ...columns.map(() => text)];
		const line = (cells: string[], properties: string) =>
			`<w:tr><w:trPr><w:cantSplit/>${properties}</w:trPr>${cells
				.map(
					(cell, i) =>
						`<w:tc><w:tcPr><w:tcW w:w="${widths[i]}" w:type="dxa"/></w:tcPr>${cell}</w:tc>`
				)
				.join('')}</w:tr>`;
		return (
			'<w:tbl><w:tblPr><w:tblStyle w:val="Captions"/>' +
			`<w:tblW w:w="${SPEAKER + text * columns.length}" w:type="dxa"/>` +
			'<w:tblLayout w:type="fixed"/><w:tblLook w:val="0020"/></w:tblPr>' +
			`<w:tblGrid>${widths.map((w) => `<w:gridCol w:w="${w}"/>`).join('')}</w:tblGrid>` +
			line(
				['<w:p/>', ...columns.map((column) => label('Columns', column.heading))],
				'<w:tblHeader/>'
			) +
			rows
				.map((row) =>
					line(
						[
							label('Speaker', speakerName(labels.origin, row)) +
								(times && row.startMs !== undefined ? label('Time', markerTime(row.startMs)) : ''),
							...columns.map((column) =>
								paragraph('Caption', column.text(row) ?? '', column.language(row))
							)
						],
						''
					)
				)
				.join('') +
			// Word joins two tables that nothing stands between, and wants a paragraph after the last.
			'</w:tbl><w:p/>'
		);
	}

	function plain(rows: Row[], column: Column): string {
		return rows
			.map((row) => {
				const time = times && row.startMs !== undefined ? markerTime(row.startMs) : '';
				const above = [speakerName(labels.origin, row), time].filter(Boolean).join(' · ');
				return (
					(above && label('SpeakerAbove', above)) +
					paragraph('Caption', column.text(row) ?? '', column.language(row))
				);
			})
			.join('');
	}

	const parts = partsOf(pairLanguages(newestFirst, markers), markers).map((part) => ({
		...part,
		columns: columnsOf(part.rows)
	}));
	// Three texts beside each other need the page's long side.
	const wide = parts.some((part) => part.columns.length > 2);
	const [width, height] = wide ? [PAGE[1], PAGE[0]] : PAGE;
	const body = parts.map(({ marker, number, rows, columns }) => {
		const heading = marker
			? label(
					'Heading1',
					`${markerTitle(marker, number, labels.section)} · ${markerTime(marker.atMs)}`
				)
			: '';
		if (!columns.length) return heading;
		return (
			heading +
			(columns.length > 1 ? table(rows, columns, width - 2 * MARGIN) : plain(rows, columns[0]))
		);
	});
	return (
		'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n' +
		'<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>' +
		label('Title', labels.title) +
		label('Subtitle', createdAt.toLocaleString(labels.tag)) +
		body.join('') +
		`<w:sectPr><w:pgSz w:w="${width}" w:h="${height}"${wide ? ' w:orient="landscape"' : ''}/>` +
		`<w:pgMar w:top="${MARGIN}" w:right="${MARGIN}" w:bottom="${MARGIN}" w:left="${MARGIN}"` +
		' w:header="709" w:footer="709" w:gutter="0"/></w:sectPr></w:body></w:document>'
	);
}

/**
 * The transcript in rows, the second language beside the first. Each engine ends its turns at
 * its own moments, so a line of the second goes beside the paragraph of the first that it shares
 * the most time with. One that is near none, as when the first language was the one being spoken
 * and had nothing to translate, begins a row of its own.
 */
function pairLanguages(newestFirst: TranscriptLine[], markers: readonly TranscriptMarker[]): Row[] {
	const inLane = (lane: 0 | 1) => newestFirst.filter((line) => (line.lane ?? 0) === lane);
	const rows: Row[] = groupTranscript(inLane(0), markers).map((first) => ({
		id: first.id,
		origin: first.origin,
		played: first.played,
		startMs: first.startMs,
		first
	}));
	const alone: TranscriptLine[] = [];
	for (const line of inLane(1).reverse()) {
		const text = line.text.trim();
		if (!text) continue;
		const row = beside(rows, line, markers);
		if (!row) alone.unshift(line);
		else if (row.second) row.second.text += ` ${text}`;
		else
			row.second = {
				id: line.id,
				origin: line.origin,
				lane: 1,
				language: line.language,
				text,
				sourceText: ''
			};
	}
	for (const second of groupTranscript(alone, markers))
		rows.push({ id: second.id, origin: second.origin, startMs: second.startMs, second });
	return rows.sort((a, b) => a.id - b.id);
}

function beside(
	rows: Row[],
	line: TranscriptLine,
	markers: readonly TranscriptMarker[]
): Row | undefined {
	if (line.startMs === undefined || line.endMs === undefined) return undefined;
	const section = (id: number) => markers.filter((marker) => marker.id < id).length;
	let best: Row | undefined;
	let most = -NEAR_MS;
	for (const row of rows) {
		const { startMs, endMs, language } = row.first!;
		if (row.origin !== line.origin || startMs === undefined || endMs === undefined) continue;
		if (row.second && row.second.language !== line.language) continue;
		// Another session's, just before this one: in one language, which it does not name, or with
		// the two the other way round.
		if (line.language && (!language || language === line.language)) continue;
		// Negative for a line before or after the paragraph: how far off it is.
		const shared = Math.min(endMs, line.endMs) - Math.max(startMs, line.startMs);
		if (shared <= most) continue;
		// Near it, but in the next talk. What was said during the paragraph belongs to it, even when
		// its engine ended the turn after the marker.
		if (shared <= 0 && section(row.id) !== section(line.id)) continue;
		[best, most] = [row, shared];
	}
	return best;
}

/** The rows in parts that each have the same columns: a marker begins one, and so does a session
 *  that captioned in other languages than the one before. */
function partsOf(rows: Row[], markers: readonly TranscriptMarker[]) {
	type Part = { marker?: TranscriptMarker; number: number; rows: Row[] };
	const parts: Part[] = [{ number: 0, rows: [] }];
	let languages: Partial<Record<'first' | 'second', string>> = {};
	for (const item of withMarkers(rows, markers)) {
		if (item.kind === 'marker') {
			parts.push({ marker: item.marker, number: item.number, rows: [] });
			languages = {};
			continue;
		}
		const { first, second } = item.paragraph;
		const own = {
			...(first && { first: first.language ?? '' }),
			// A session in one language does not name it, and has no second one.
			...((second || !first?.language) && { second: second?.language ?? '' })
		};
		const both = { ...languages, ...own };
		const changed =
			(languages.first ?? both.first) !== both.first ||
			(languages.second ?? both.second) !== both.second ||
			// The same two languages, the other way round.
			(!!both.first && both.first === both.second);
		if (changed) parts.push({ number: 0, rows: [] });
		languages = changed ? own : both;
		parts.at(-1)!.rows.push(item.paragraph);
	}
	return parts;
}

/** A paragraph in one of the package's styles. A right-to-left text is laid out as one. */
function paragraph(style: string, text: string, language: string | undefined): string {
	const rtl = (language ? captionDirection(language) : directionOf(text)) === 'rtl';
	const properties = `<w:pStyle w:val="${style}"/>${rtl ? '<w:bidi/>' : ''}`;
	if (!text.trim()) return `<w:p><w:pPr>${properties}</w:pPr></w:p>`;
	// Word checks the spelling of each text in its own language, and one whose language nobody
	// recorded not at all, rather than underlining all of it.
	const run =
		(language ? '' : '<w:noProof/>') +
		(rtl ? '<w:rtl/>' : '') +
		(language ? `<w:lang w:val="${language}" w:eastAsia="${language}" w:bidi="${language}"/>` : '');
	const lines = text
		.trim()
		.split(/\s*\n\s*/)
		.map((line) => `<w:t xml:space="preserve">${escapeXml(line)}</w:t>`);
	return `<w:p><w:pPr>${properties}</w:pPr><w:r><w:rPr>${run}</w:rPr>${lines.join('<w:br/>')}</w:r></w:p>`;
}

/** The direction of a text in an unknown language, from its first letter. */
function directionOf(text: string): 'rtl' | 'ltr' {
	const letter = text.match(/\p{L}/u)?.[0] ?? '';
	return /[\p{Script=Arabic}\p{Script=Hebrew}\p{Script=Syriac}\p{Script=Thaana}]/u.test(letter)
		? 'rtl'
		: 'ltr';
}

/** Text as XML carries it. Word refuses a file with a character XML does not allow, such as a
 *  control character or half of a surrogate pair, so those are left out. */
function escapeXml(text: string): string {
	return text
		.replace(/[^\t\n\r\u{20}-\u{D7FF}\u{E000}-\u{FFFD}\u{10000}-\u{10FFFF}]/gu, '')
		.replace(/&/g, '&amp;')
		.replace(/</g, '&lt;')
		.replace(/>/g, '&gt;');
}
