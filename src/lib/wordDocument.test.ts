// @vitest-environment jsdom
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DEFAULT_LABELS, type TranscriptOptions } from './transcript';
import type { TranscriptLine } from './types';
import { wordDocument } from './wordDocument';

const at = new Date('2026-09-24T10:00:00Z');
const labels = {
	...DEFAULT_LABELS,
	language: (code: string) => ({ fr: 'French', de: 'German', ar: 'Arabic' })[code] ?? code
};

/** One line as the log holds it, from `startMs` for a second. */
function line(id: number, text: string, more: Partial<TranscriptLine> = {}): TranscriptLine {
	const startMs = more.startMs ?? id * 1000;
	return {
		id,
		text,
		sourceText: '',
		origin: 'microphone',
		endMs: startMs + 1000,
		...more,
		startMs
	};
}

function parse(xml: string): Document {
	const document = new DOMParser().parseFromString(xml, 'application/xml');
	expect(document.querySelector('parsererror')?.textContent).toBeUndefined();
	return document;
}

const all = (parent: Element | Document, tag: string) => [...parent.getElementsByTagName(tag)];
const texts = (parent: Element) =>
	all(parent, 'w:p').map((p) =>
		all(p, 'w:t')
			.map((t) => t.textContent)
			.join('⏎')
	);

/** The body under the title and the date: a paragraph as its text, a table as its rows, each a
 *  list of its cells' text. Empty paragraphs are left out. `lines` are given oldest first. */
function body(lines: TranscriptLine[], options: TranscriptOptions = {}) {
	const document = parse(wordDocument([...lines].reverse(), at, labels, options));
	const blocks = [...all(document, 'w:body')[0].children]
		.filter((el) => el.tagName !== 'w:sectPr')
		.map((el) =>
			el.tagName === 'w:tbl'
				? all(el, 'w:tr').map((row) => all(row, 'w:tc').map((cell) => texts(cell).join(' / ')))
				: all(el, 'w:t')
						.map((t) => t.textContent)
						.join('⏎')
		)
		.filter((block) => block !== '');
	expect(blocks[0]).toBe(DEFAULT_LABELS.title);
	expect(blocks[1]).toBe(at.toLocaleString(DEFAULT_LABELS.tag));
	return blocks.slice(2);
}

describe('a transcript in one language', () => {
	const lines = [
		line(1, 'Hello'),
		line(2, 'everyone.'),
		line(3, 'Merci.', { origin: 'system', startMs: 2_530_000 })
	];

	it('is who spoke, then what was said', () => {
		expect(body(lines)).toEqual(['Room', 'Hello everyone.', 'Remote', 'Merci.']);
	});

	it('has the times only when they are asked for', () => {
		expect(body(lines, { times: true })).toEqual([
			'Room · 0:00:01',
			'Hello everyone.',
			'Remote · 0:42:10',
			'Merci.'
		]);
	});

	it('has the original speech beside its translation when it is asked for', () => {
		const translated = lines.map((l) => ({ ...l, sourceText: `(${l.text})` }));
		expect(body(translated)).toEqual(body(lines));
		expect(body(translated, { original: true, times: true })).toEqual([
			[
				['', 'Original', 'Translation'],
				['Room / 0:00:01', '(Hello) (everyone.)', 'Hello everyone.'],
				['Remote / 0:42:10', '(Merci.)', 'Merci.']
			]
		]);
	});
});

it('names the demonstration, and nobody in a recording', () => {
	expect(
		body([line(1, 'Welcome.', { played: 'demo' }), line(2, 'Good morning.')], { times: true })
	).toEqual(['Demo · 0:00:01', 'Welcome.', 'Room · 0:00:02', 'Good morning.']);
	const recording = [line(1, 'Thank you.', { origin: 'system', played: 'recording' })];
	expect(body(recording)).toEqual(['Thank you.']);
	expect(body(recording, { times: true })).toEqual(['0:00:01', 'Thank you.']);
});

describe('a transcript in two languages', () => {
	const fr = (id: number, text: string, startMs: number, more: Partial<TranscriptLine> = {}) =>
		line(id, text, { language: 'fr', startMs, ...more });
	const de = (id: number, text: string, startMs: number, more: Partial<TranscriptLine> = {}) =>
		line(id, text, { language: 'de', lane: 1, startMs, ...more });

	it('sets them side by side, each line of the second by what it was said with', () => {
		expect(
			body([
				fr(1, 'Bonjour.', 0),
				de(2, 'Guten Tag.', 400),
				fr(3, 'Voici le programme.', 9000),
				// The two engines end their turns at different moments, and in another order.
				de(4, 'Hier ist', 9200),
				de(5, 'das Programm.', 10_100)
			])
		).toEqual([
			[
				['', 'French', 'German'],
				['Room', 'Bonjour.', 'Guten Tag.'],
				['Room', 'Voici le programme.', 'Hier ist das Programm.']
			]
		]);
	});

	it('gives a line that nothing in the first language goes with a row of its own', () => {
		expect(
			body([
				// Spoken in French, so there was nothing to translate into it.
				de(1, 'Willkommen.', 0),
				fr(2, 'Merci beaucoup.', 20_000),
				de(3, 'Vielen Dank.', 20_100),
				// The other side of the room, at the same moment.
				de(4, 'Hallo.', 20_200, { origin: 'system' })
			])
		).toEqual([
			[
				['', 'French', 'German'],
				['Room', '', 'Willkommen.'],
				['Room', 'Merci beaucoup.', 'Vielen Dank.'],
				['Remote', '', 'Hallo.']
			]
		]);
	});

	it('adds the original once, on a page turned on its side', () => {
		const lines = [
			fr(1, 'Bonjour.', 0, { sourceText: 'Hello.' }),
			de(2, 'Guten Tag.', 100, { sourceText: 'Hello.' })
		];
		const options = { original: true };
		expect(body(lines, options)).toEqual([
			[
				['', 'Original', 'French', 'German'],
				['Room', 'Hello.', 'Bonjour.', 'Guten Tag.']
			]
		]);
		const page = (o: TranscriptOptions) =>
			all(parse(wordDocument([...lines].reverse(), at, labels, o)), 'w:pgSz')[0];
		expect(page(options).getAttribute('w:orient')).toBe('landscape');
		expect(Number(page(options).getAttribute('w:w'))).toBeGreaterThan(
			Number(page(options).getAttribute('w:h'))
		);
		expect(page({}).getAttribute('w:orient')).toBeNull();
	});

	// Beside the last paragraph before the marker, the opening of a talk stood in the one before.
	it('leaves a line in the talk it was said in', () => {
		const markers = [{ id: 3, atMs: 5000, label: 'Part 2' }];
		const lines = [
			fr(1, 'Fin.', 0, { endMs: 4500 }),
			// Said with it, though the engine only ended the turn once the marker was there.
			de(4, 'Ende.', 100, { endMs: 5200 }),
			// Spoken in French, so there was nothing to translate into it.
			de(5, 'Willkommen.', 6000)
		];
		expect(body(lines, { markers })).toEqual([
			[
				['', 'French', 'German'],
				['Room', 'Fin.', 'Ende.']
			],
			'Part 2 · 0:00:05',
			'Room',
			'Willkommen.'
		]);
	});

	// A session's time goes on from the one before it, without a gap.
	it('keeps a session apart from the one before it', () => {
		const next = [
			de(2, 'Willkommen.', 2500),
			fr(3, 'Merci beaucoup.', 20_000),
			de(4, 'Vielen Dank.', 20_100)
		];
		const table = [
			['', 'French', 'German'],
			['Room', '', 'Willkommen.'],
			['Room', 'Merci beaucoup.', 'Vielen Dank.']
		];
		// In one language, which its lines do not name.
		expect(body([line(1, 'Goodbye.'), ...next])).toEqual(['Room', 'Goodbye.', table]);
		// In the same two, the other way round.
		const before = line(1, 'Auf Wiedersehen.', { language: 'de' });
		expect(body([before, ...next])).toEqual(['Room', 'Auf Wiedersehen.', table]);
	});

	it('has a table for each talk, under its marker, and for each pair of languages', () => {
		const lines = [
			fr(1, 'Un.', 0),
			de(2, 'Eins.', 100),
			fr(4, 'Deux.', 20_000),
			de(5, 'Zwei.', 20_100),
			fr(6, 'Trois.', 40_000),
			de(7, 'ثلاثة', 40_100, { language: 'ar' }),
			line(8, 'Four.', { startMs: 60_000 })
		];
		const markers = [{ id: 3, atMs: 12_000, label: '' }];
		expect(body(lines, { markers })).toEqual([
			[
				['', 'French', 'German'],
				['Room', 'Un.', 'Eins.']
			],
			'Section 1 · 0:00:12',
			[
				['', 'French', 'German'],
				['Room', 'Deux.', 'Zwei.']
			],
			[
				['', 'French', 'Arabic'],
				['Room', 'Trois.', 'ثلاثة']
			],
			'Room',
			'Four.'
		]);
	});
});

it('writes a document of markers alone', () => {
	expect(body([], { markers: [{ id: 1, atMs: 5000, label: 'Q&A' }] })).toEqual(['Q&A · 0:00:05']);
});

it('carries any text as text, without what XML does not allow', () => {
	const [, text] = body([line(1, '<b>Q&A</b>\u0000\u000b "x" 𝒳\ud800\n\nnext')]);
	expect(text).toBe('<b>Q&A</b> "x" 𝒳⏎next');
});

it('says which language each text is in, and lays out a right-to-left one as such', () => {
	const lines = [
		line(1, 'Bonjour', { sourceText: 'שלום' }),
		line(2, 'مرحبا', { startMs: 20_000, sourceText: 'Hello' })
	];
	const languages: Record<number, string> = { 1: 'fr', 2: 'ar' };
	const document = parse(
		wordDocument([...lines].reverse(), at, labels, {
			original: true,
			languageOf: ({ id }) => languages[id]
		})
	);
	const said = (text: string) => {
		const p = all(document, 'w:p').find((el) => all(el, 'w:t')[0]?.textContent === text)!;
		return {
			language: all(p, 'w:lang')[0]?.getAttribute('w:val'),
			unchecked: all(p, 'w:noProof').length > 0,
			rtl: all(p, 'w:bidi').length > 0 && all(p, 'w:rtl').length > 0
		};
	};
	expect(said('Bonjour')).toEqual({ language: 'fr', unchecked: false, rtl: false });
	expect(said('مرحبا')).toEqual({ language: 'ar', unchecked: false, rtl: true });
	// Nothing says what language the original is in: its letters give the direction, and Word is
	// asked not to underline it.
	expect(said('שלום')).toEqual({ language: undefined, unchecked: true, rtl: true });
	expect(said('Hello')).toEqual({ language: undefined, unchecked: true, rtl: false });
	expect(said('Room')).toEqual({ language: 'en-GB', unchecked: false, rtl: false });
});

it('uses only the styles the core puts in the file', () => {
	const styles = new Set(
		all(parse(readFileSync('src-tauri/src/word/styles.xml', 'utf8')), 'w:style').map((style) =>
			style.getAttribute('w:styleId')
		)
	);
	// Paragraphs before a marker, and a table after it.
	const document = parse(
		wordDocument([line(3, 'b', { sourceText: 'c' }), line(1, 'a')], at, labels, {
			original: true,
			times: true,
			markers: [{ id: 2, atMs: 0, label: '' }]
		})
	);
	const used = ['w:pStyle', 'w:tblStyle'].flatMap((tag) =>
		all(document, tag).map((style) => style.getAttribute('w:val'))
	);
	expect([...new Set(used)].sort()).toEqual([
		'Caption',
		'Captions',
		'Columns',
		'Heading1',
		'Speaker',
		'SpeakerAbove',
		'Subtitle',
		'Time',
		'Title'
	]);
	for (const style of used) expect(styles).toContain(style);
});
