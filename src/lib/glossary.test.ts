import { describe, expect, it } from 'vitest';
import {
	addGlossaryTerm,
	decodeListFile,
	glossaryEngineLimit,
	glossaryEntries,
	glossaryText,
	importGlossaryTerms,
	MAX_GLOSSARY_TERM_LENGTH,
	MAX_GLOSSARY_TERMS,
	normalizeGlossary,
	removeGlossaryTerm,
	SHORT_LIST_TERMS
} from './glossary';

/** `count` distinct terms. */
const terms = (count: number) => Array.from({ length: count }, (_, i) => `Term ${i}`);

describe('adding a name or term', () => {
	it('appends it trimmed, spaces inside kept', () => {
		expect(addGlossaryTerm(['UNESCO'], '  Université Joseph Ki-Zerbo ')).toEqual({
			list: ['UNESCO', 'Université Joseph Ki-Zerbo'],
			term: 'Université Joseph Ki-Zerbo'
		});
	});

	it('trims every space the core would, including a next-line character', () => {
		expect(addGlossaryTerm([], ' 　Ouagadougou\u0085\n')).toMatchObject({
			term: 'Ouagadougou'
		});
	});

	it('composes accents, so a decomposed spelling is the same entry as a composed one', () => {
		const added = addGlossaryTerm([], 'Amélie');
		expect(added).toEqual({ list: ['Amélie'], term: 'Amélie' });
		expect(addGlossaryTerm(['Amélie'], 'AMÉLIE')).toEqual({ problem: 'duplicate' });
	});

	it('reports a blank entry, and adds nothing', () => {
		expect(addGlossaryTerm(['UNESCO'], '')).toEqual({ problem: 'blank' });
		expect(addGlossaryTerm(['UNESCO'], ' \t  ')).toEqual({ problem: 'blank' });
	});

	it('counts the length in characters, not UTF-16 units', () => {
		const longest = '𝔸'.repeat(MAX_GLOSSARY_TERM_LENGTH);
		expect(longest.length).toBe(MAX_GLOSSARY_TERM_LENGTH * 2);
		expect(addGlossaryTerm([], longest)).toMatchObject({ term: longest });
		expect(addGlossaryTerm([], `${longest}x`)).toEqual({ problem: 'length' });
		expect(addGlossaryTerm([], ` ${'a'.repeat(MAX_GLOSSARY_TERM_LENGTH)} `)).toMatchObject({
			term: 'a'.repeat(MAX_GLOSSARY_TERM_LENGTH)
		});
	});

	it('refuses a term already listed in any case', () => {
		expect(addGlossaryTerm(['Ki-Zerbo'], ' ki-zerbo ')).toEqual({ problem: 'duplicate' });
		expect(addGlossaryTerm(['Ki-Zerbo'], 'KI-ZERBO')).toEqual({ problem: 'duplicate' });
	});

	it('stops at the limit', () => {
		const full = terms(MAX_GLOSSARY_TERMS);
		expect(addGlossaryTerm(full, 'One more')).toEqual({ problem: 'full' });
		expect(addGlossaryTerm(full.slice(1), 'One more')).toMatchObject({ term: 'One more' });
	});
});

describe('removing a name or term', () => {
	it('removes it whatever its case, and leaves the others in order', () => {
		expect(removeGlossaryTerm(['UNESCO', 'Ki-Zerbo', 'Abidjan'], 'ki-zerbo')).toEqual([
			'UNESCO',
			'Abidjan'
		]);
	});

	it('leaves the list alone when the term is not in it', () => {
		expect(removeGlossaryTerm(['UNESCO'], 'Abidjan')).toEqual(['UNESCO']);
	});
});

describe('reading a stored list', () => {
	it('keeps a valid list as it is', () => {
		expect(normalizeGlossary(['UNESCO', 'Ki-Zerbo'])).toEqual(['UNESCO', 'Ki-Zerbo']);
	});

	it('reads anything that is not a list as no list', () => {
		for (const value of [undefined, null, 'UNESCO', 3, { 0: 'UNESCO' }])
			expect(normalizeGlossary(value)).toEqual([]);
	});

	it('drops what the core would refuse, keeping the first of each spelling', () => {
		expect(
			normalizeGlossary([
				' UNESCO ',
				42,
				null,
				'',
				'   ',
				'x'.repeat(MAX_GLOSSARY_TERM_LENGTH + 1),
				'unesco',
				['nested'],
				'Ki-Zerbo'
			])
		).toEqual(['UNESCO', 'Ki-Zerbo']);
	});

	it('keeps the first terms up to the limit', () => {
		const stored = terms(MAX_GLOSSARY_TERMS + 5);
		expect(normalizeGlossary(stored)).toEqual(stored.slice(0, MAX_GLOSSARY_TERMS));
	});
});

describe('many names and terms at once', () => {
	it('reads one entry per line, whatever the line ending, and a spreadsheet row’s first cell', () => {
		expect(glossaryEntries('\uFEFFIWAC\r\nUNESCO\rKi-Zerbo\nOuaga\tBurkina\n')).toEqual([
			'IWAC',
			'UNESCO',
			'Ki-Zerbo',
			'Ouaga',
			''
		]);
	});

	it('reads a CSV file’s first field, quotes, commas and line breaks inside them included', () => {
		const csv = 'Term,Note\r\n"Ki-Zerbo, Joseph",historian\n"Say ""hi""",x\n"Two\nlines"\nIWAC';
		expect(glossaryEntries(csv, true)).toEqual([
			'Term',
			'Ki-Zerbo, Joseph',
			'Say "hi"',
			'Two\nlines',
			'IWAC'
		]);
		expect(glossaryEntries('\n,only a note\n', true)).toEqual(['', '']);
	});

	it('reads the first column of a CSV file Excel saved with semicolons', () => {
		// Excel on a French or German Windows: `;` between cells, and no quotes around a comma.
		const csv = 'Nom;Rôle\r\nAïssata Cissé;Oratrice\r\nKi-Zerbo, Joseph;Historien\r\n;\r\n';
		expect(glossaryEntries(csv, true)).toEqual(['Nom', 'Aïssata Cissé', 'Ki-Zerbo, Joseph', '']);
		expect(glossaryEntries('"Two; one"\tx\nIWAC\tarchive\n', true)).toEqual(['Two; one', 'IWAC']);
	});

	it('keeps a single-column CSV file’s names whole when a few of them hold a comma', () => {
		expect(glossaryEntries('Ki-Zerbo, Joseph\r\nIWAC\r\nUNESCO\r\n', true)).toEqual([
			'Ki-Zerbo, Joseph',
			'IWAC',
			'UNESCO'
		]);
	});

	it('ignores unquoted mid-cell quotes when detecting CSV separators, and honours Excel sep=', () => {
		const unquoted = 'Name;Note\r\n12" Monitor;hardware\r\nKi-Zerbo;historian\r\nIWAC;archive\r\n';
		expect(glossaryEntries(unquoted, true)).toEqual(['Name', '12" Monitor', 'Ki-Zerbo', 'IWAC']);
		const withSep = 'sep=;\r\nName;Note\r\nKi-Zerbo, Joseph;historian\r\nIWAC;archive\r\n';
		expect(glossaryEntries(withSep, true)).toEqual(['Name', 'Ki-Zerbo, Joseph', 'IWAC']);
	});

	it('reads a file saved as UTF-8, UTF-16 or Excel’s Windows-1252', () => {
		const text = 'Université de Lomé;Aïssata\r\n';
		const utf8 = new TextEncoder().encode(text);
		expect(decodeListFile(utf8)).toBe(text);
		expect(decodeListFile(new Uint8Array([0xef, 0xbb, 0xbf, ...utf8]))).toBe(text);
		// What Excel's "CSV" writes on a Western European Windows: é is 0xE9, ï is 0xEF.
		const ansi = Uint8Array.from(text, (char) => char.charCodeAt(0));
		expect(decodeListFile(ansi)).toBe(text);
		const utf16 = new Uint8Array([0xff, 0xfe, ...[...text].flatMap((c) => [c.charCodeAt(0), 0])]);
		expect(decodeListFile(utf16)).toBe(text);
	});

	it('adds each by the rules of one, and counts what it left out', () => {
		const result = importGlossaryTerms(
			['UNESCO'],
			['IWAC', ' unesco ', '', 'x'.repeat(MAX_GLOSSARY_TERM_LENGTH + 1), 'iwac', 'Ki-Zerbo']
		);
		expect(result).toEqual({
			list: ['UNESCO', 'IWAC', 'Ki-Zerbo'],
			added: 2,
			duplicate: 2,
			length: 1,
			full: 0
		});
	});

	it('stops at the limit and counts the rest', () => {
		const result = importGlossaryTerms(terms(MAX_GLOSSARY_TERMS - 1), ['A', 'B', 'C']);
		expect(result.list).toHaveLength(MAX_GLOSSARY_TERMS);
		expect(result).toMatchObject({ added: 1, full: 2 });
	});

	it('exports what an import reads back, including collapsed multiline CSV entries', () => {
		const list = importGlossaryTerms(
			[],
			glossaryEntries('"Two\nlines",note\nUNESCO,org\n', true)
		).list;
		expect(list).toEqual(['Two lines', 'UNESCO']);
		expect(glossaryText(list)).toBe('Two lines\nUNESCO\n');
		expect(importGlossaryTerms([], glossaryEntries(glossaryText(list))).list).toEqual(list);
	});

	it('imports tens of thousands of entries in linear time without stalling', () => {
		const many = Array.from({ length: 20_000 }, (_, i) => `Entry ${i}`);
		const result = importGlossaryTerms([], many);
		expect(result.added).toBe(MAX_GLOSSARY_TERMS);
		expect(result.full).toBe(20_000 - MAX_GLOSSARY_TERMS);
		expect(result.list).toHaveLength(MAX_GLOSSARY_TERMS);
	});
});

describe('what each engine is sent', () => {
	it('sends Gemini subtitles the whole list and the other cloud engines its first 100', () => {
		expect(glossaryEngineLimit('gemini-transcribe')).toBe(MAX_GLOSSARY_TERMS);
		for (const provider of ['gemini', 'mistral', 'openai-transcribe', 'qwen'] as const)
			expect(glossaryEngineLimit(provider)).toBe(SHORT_LIST_TERMS);
		// Whisper fits its prompt itself.
		expect(glossaryEngineLimit('whisper')).toBeNull();
	});
});
