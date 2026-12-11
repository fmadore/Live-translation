import { describe, expect, it } from 'vitest';
import {
	addGlossaryTerm,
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

	it('exports what an import reads back', () => {
		const list = ['UNESCO', 'Université Joseph Ki-Zerbo'];
		expect(glossaryText(list)).toBe('UNESCO\nUniversité Joseph Ki-Zerbo\n');
		expect(importGlossaryTerms([], glossaryEntries(glossaryText(list))).list).toEqual(list);
	});
});

describe('what each engine is sent', () => {
	it('sends Gemini the whole list and the other cloud engines its first 100', () => {
		expect(glossaryEngineLimit('gemini-transcribe')).toBe(MAX_GLOSSARY_TERMS);
		for (const provider of ['mistral', 'openai-transcribe', 'qwen'] as const)
			expect(glossaryEngineLimit(provider)).toBe(SHORT_LIST_TERMS);
		// Whisper fits its prompt itself.
		expect(glossaryEngineLimit('whisper')).toBeNull();
	});
});
