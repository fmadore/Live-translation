import { describe, expect, it } from 'vitest';
import {
	createItemReuse,
	withMarkers,
	DEFAULT_LABELS,
	formatTranscript,
	groupTranscript,
	hasOriginalSpeech,
	recentLines,
	transcriptFilename
} from './transcript';
import type { TranscriptLine } from './types';

describe('timed exports', () => {
	const mic: TranscriptLine = {
		id: 1,
		origin: 'microphone',
		text: 'Bonjour <room>\n\n& hello',
		sourceText: '',
		startMs: 1000,
		endMs: 3000
	};
	const system: TranscriptLine = {
		...mic,
		id: 2,
		origin: 'system',
		text: 'English',
		startMs: 0,
		endMs: 0
	};
	it('orders overlapping sources by start and gives instant finalizations a positive duration', () => {
		const result = formatTranscript([mic, system], 'srt');
		expect(result).toContain('1\n00:00:00,000 --> 00:00:00,001\n[Remote] English');
		expect(result).toContain('2\n00:00:01,000 --> 00:00:03,000\n[Room] Bonjour <room> & hello');
	});
	it('writes WebVTT voice labels and hours beyond 24', () => {
		const result = formatTranscript([{ ...mic, startMs: 90000000, endMs: 90001000 }], 'vtt');
		expect(result).toContain('WEBVTT\n\n1\n25:00:00.000 --> 25:00:01.000');
		expect(result).toContain('<v Room>');
	});
	// Review B9: SRT has no entities, so "Q&A" stays "Q&A"; WebVTT is markup and keeps its
	// escaping. Neither lets a line of the text end the cue or pass for a timing line.
	it('escapes only what each format needs', () => {
		const tricky = { ...mic, text: 'Q&A --> next\n\n<b>bold</b>', sourceText: 'Q & R -->' };
		const options = { original: true };
		const srt = formatTranscript([tricky], 'srt', undefined, DEFAULT_LABELS, options);
		expect(srt).toBe(
			'1\n00:00:01,000 --> 00:00:03,000\n[Room] Q&A -> next <b>bold</b>\n<i>Q & R -></i>\n'
		);
		const vtt = formatTranscript([tricky], 'vtt', undefined, DEFAULT_LABELS, options);
		expect(vtt).toContain(
			'<v Room>Q&amp;A --&gt; next &lt;b&gt;bold&lt;/b&gt;</v>\n<i>Q &amp; R --&gt;</i>'
		);
		// One timing line per cue, and no blank line inside it.
		expect(srt.match(/-->/g)).toHaveLength(1);
		expect(srt.trimEnd().split('\n\n')).toHaveLength(1);
	});
	it('handles empty exports but refuses missing or invalid timings without losing text', () => {
		expect(formatTranscript([], 'vtt')).toBe('WEBVTT\n\n');
		expect(formatTranscript([], 'srt')).toBe('');
		for (const invalid of [undefined, -1, NaN])
			expect(() => formatTranscript([{ ...mic, startMs: invalid }], 'srt')).toThrow();
	});
});

/** The store keeps the log newest-first, so fixtures are written that way too. */
const lines: TranscriptLine[] = [
	{ id: 4, text: 'problématique.', sourceText: '', origin: 'microphone' },
	{ id: 3, text: 'Les fenêtres, ceci est un peu', sourceText: '', origin: 'microphone' },
	{ id: 2, text: 'Les sous-titres apparaissent sous.', sourceText: '', origin: 'system' },
	{ id: 1, text: 'Ça fonctionne.', sourceText: '', origin: 'microphone' }
];

describe('groupTranscript', () => {
	it('separates same-source speech after a five-second pause', () => {
		expect(
			groupTranscript([
				{ ...lines[0], id: 2, text: 'Next topic.', startMs: 7000, endMs: 8000 },
				{ ...lines[0], id: 1, text: 'First topic.', startMs: 1000, endMs: 2000 }
			]).map((p) => p.text)
		).toEqual(['First topic.', 'Next topic.']);
	});

	it('bounds paragraph aggregation without losing or splitting caption lines', () => {
		const source = Array.from({ length: 100 }, (_, i) => ({
			...lines[0],
			id: 100 - i,
			text: `Sentence ${100 - i}: ${'words '.repeat(20).trim()}.`
		}));
		const paragraphs = groupTranscript(source);
		expect(paragraphs.length).toBeGreaterThan(1);
		expect(paragraphs.every((p) => p.text.length <= 600)).toBe(true);
		expect(paragraphs.map((p) => p.text).join(' ')).toBe(
			[...source]
				.reverse()
				.map((l) => l.text)
				.join(' ')
		);
	});

	it('keeps a single long caption intact', () => {
		const text = 'word '.repeat(200).trim();
		expect(groupTranscript([{ ...lines[0], text }])[0].text).toBe(text);
	});

	it('orders lines chronologically and starts a paragraph on each source change', () => {
		expect(groupTranscript(lines)).toEqual([
			{ id: 1, origin: 'microphone', text: 'Ça fonctionne.', sourceText: '', lane: 0 },
			{
				id: 2,
				origin: 'system',
				text: 'Les sous-titres apparaissent sous.',
				sourceText: '',
				lane: 0
			},
			{
				id: 3,
				origin: 'microphone',
				text: 'Les fenêtres, ceci est un peu problématique.',
				sourceText: '',
				lane: 0
			}
		]);
	});

	it('drops blank lines', () => {
		const withBlank: TranscriptLine[] = [
			{ id: 2, text: '   ', sourceText: '', origin: 'system' },
			{ id: 1, text: 'Bonjour', sourceText: '', origin: 'system' }
		];
		expect(groupTranscript(withBlank)).toEqual([
			{ id: 1, origin: 'system', text: 'Bonjour', sourceText: '', lane: 0 }
		]);
	});
});

describe('formatTranscript', () => {
	it('exports plain text as labelled paragraphs without timestamps', () => {
		expect(formatTranscript(lines, 'text')).toBe(
			'Room\nÇa fonctionne.\n' +
				'\nRemote\nLes sous-titres apparaissent sous.\n' +
				'\nRoom\nLes fenêtres, ceci est un peu problématique.\n'
		);
	});

	it('exports Markdown with a stable heading and bold source labels', () => {
		const result = formatTranscript(lines, 'markdown', new Date('2026-09-21T10:00:00Z'));
		expect(result).toContain('# Live captions transcript');
		expect(result).toContain('**Room**');
		expect(result).toContain('**Remote**');
		expect(result.indexOf('Ça fonctionne.')).toBeLessThan(
			result.indexOf('Les sous-titres apparaissent sous.')
		);
		// The header keeps its export date — the transcript itself carries no clock times.
		// Asserted on the body only, since `toLocaleString` renders the header per locale.
		const body = result.slice(result.indexOf('**Room**'));
		expect(body).not.toMatch(/\d{1,2}[:.h]\d{2}/);
	});

	// Issue #23: the file is the part of this app that leaves the machine, so its headings and
	// its date follow the interface language rather than the formatter's defaults.
	it('writes its headings and its date in the language it is given', () => {
		const result = formatTranscript(lines, 'markdown', new Date('2026-09-21T10:00:00Z'), {
			title: 'Transcription des sous-titres',
			origin: { microphone: 'Microphone', system: 'Audio du système', demo: 'Démo' },
			original: 'Original',
			translation: 'Traduction',
			tag: 'fr-FR'
		});

		expect(result).toContain('# Transcription des sous-titres');
		expect(result).toContain('**Audio du système**');
		expect(result).toMatch(/21\/09\/2026/);
	});

	it('says the same thing in plain text', () => {
		const result = formatTranscript(lines, 'text', new Date(), {
			title: 'Transcription des sous-titres',
			origin: { microphone: 'Micro', system: 'Système', demo: 'Démo' },
			original: 'Original',
			translation: 'Traduction',
			tag: 'fr-FR'
		});

		expect(result).toContain(['Micro', 'Ça fonctionne.'].join('\n'));
		expect(result).toContain(['Système', 'Les sous-titres apparaissent sous.'].join('\n'));
	});
});

describe('times', () => {
	const at = new Date('2026-09-24T10:00:00Z');
	const spoken: TranscriptLine[] = [
		{
			id: 3,
			origin: 'system',
			text: 'Merci.',
			sourceText: '',
			startMs: 2_532_900,
			endMs: 2_534_000
		},
		{ id: 2, origin: 'microphone', text: 'everyone.', sourceText: '', startMs: 6500, endMs: 7000 },
		{ id: 1, origin: 'microphone', text: 'Hello', sourceText: '', startMs: 5000, endMs: 6000 }
	];

	it('are those of each paragraph’s first line', () => {
		expect(groupTranscript(spoken).map((p) => p.startMs)).toEqual([5000, 2_532_900]);
	});

	it('are written beside each speaker, only when asked for', () => {
		const written = (format: 'text' | 'markdown', times: boolean) =>
			formatTranscript(spoken, format, at, DEFAULT_LABELS, { times });
		expect(written('text', true)).toBe(
			'Room · 0:00:05\nHello everyone.\n\nRemote · 0:42:12\nMerci.\n'
		);
		expect(written('markdown', true)).toContain('\n**Remote** · 0:42:12\n\nMerci.\n');
		expect(written('text', false)).toBe('Room\nHello everyone.\n\nRemote\nMerci.\n');
	});

	it('are left out for a line that has none', () => {
		expect(formatTranscript(lines, 'text', at, DEFAULT_LABELS, { times: true })).toBe(
			formatTranscript(lines, 'text')
		);
	});

	it('change nothing in the formats that time every line already', () => {
		for (const format of ['srt', 'vtt'] as const)
			expect(formatTranscript(spoken, format, at, DEFAULT_LABELS, { times: true })).toBe(
				formatTranscript(spoken, format, at)
			);
	});
});

describe('speech that was played', () => {
	const said = (id: number, text: string, more: Partial<TranscriptLine>): TranscriptLine => ({
		id,
		text,
		sourceText: '',
		origin: 'microphone',
		startMs: id * 1000,
		endMs: id * 1000 + 900,
		...more
	});
	const write = (
		lines: TranscriptLine[],
		format: 'text' | 'markdown' | 'srt' | 'vtt',
		times = false
	) => formatTranscript([...lines].reverse(), format, new Date(), undefined, { times });

	it('is the demonstration’s, not the room’s', () => {
		const lines = [
			said(1, 'Welcome.', { played: 'demo' }),
			said(2, 'Good morning.', {}),
			said(3, 'And to you.', {})
		];
		expect(write(lines, 'text')).toBe('Demo\nWelcome.\n\nRoom\nGood morning. And to you.\n');
		expect(write(lines, 'markdown')).toContain('**Demo**\n\nWelcome.\n\n**Room**\n\nGood morning.');
		expect(write(lines, 'srt')).toContain('[Demo] Welcome.');
		expect(write(lines, 'vtt')).toContain('<v Demo>Welcome.</v>');
	});

	it('is nobody’s in a recording', () => {
		const lines = [
			said(1, 'Thank you for coming.', { origin: 'system', played: 'recording' }),
			said(12, 'With pleasure.', { origin: 'system', played: 'recording' })
		];
		expect(write(lines, 'text')).toBe('Thank you for coming.\n\nWith pleasure.\n');
		expect(write(lines, 'text', true)).toBe(
			'0:00:01\nThank you for coming.\n\n0:00:12\nWith pleasure.\n'
		);
		expect(write(lines, 'markdown', true)).toMatch(
			/\n\n0:00:01\n\nThank you for coming\.\n\n0:00:12\n\nWith pleasure\.\n$/
		);
		expect(write(lines, 'srt')).toContain('00:00:01,000 --> 00:00:01,900\nThank you for coming.\n');
		expect(write(lines, 'vtt')).toContain('00:00:01.000 --> 00:00:01.900\nThank you for coming.\n');
	});
});

describe('transcriptFilename', () => {
	it('uses a filesystem-safe local timestamp and requested extension', () => {
		const date = new Date(2026, 8, 21, 9, 7, 5);
		expect(transcriptFilename(date, 'text')).toBe('transcript-20260921-090705.txt');
		expect(transcriptFilename(date, 'markdown')).toBe('transcript-20260921-090705.md');
		expect(transcriptFilename(date, 'docx')).toBe('transcript-20260921-090705.docx');
	});
});

describe('bilingual export', () => {
	// Newest first, as the store holds them.
	const translated: TranscriptLine[] = [
		{
			id: 2,
			origin: 'microphone',
			text: 'the colonial archive.',
			sourceText: 'l’archive coloniale.',
			startMs: 2000,
			endMs: 3000
		},
		{
			id: 1,
			origin: 'microphone',
			text: 'We begin with',
			sourceText: 'Nous commençons par',
			startMs: 0,
			endMs: 1500
		}
	];
	const at = new Date('2026-09-24T10:00:00Z');

	it('joins the original speech into its paragraph alongside the translation', () => {
		expect(groupTranscript(translated)).toEqual([
			{
				id: 1,
				origin: 'microphone',
				text: 'We begin with the colonial archive.',
				sourceText: 'Nous commençons par l’archive coloniale.',
				lane: 0,
				startMs: 0,
				endMs: 3000
			}
		]);
		expect(hasOriginalSpeech(translated)).toBe(true);
		expect(hasOriginalSpeech(translated.map((line) => ({ ...line, sourceText: ' ' })))).toBe(false);
	});

	it('leaves every format unchanged unless asked', () => {
		for (const format of ['markdown', 'text', 'vtt', 'srt'] as const)
			expect(formatTranscript(translated, format, at)).not.toContain('Nous commençons');
	});

	it('puts the original under each paragraph in text and Markdown', () => {
		const options = { original: true };
		expect(formatTranscript(translated, 'text', at, DEFAULT_LABELS, options)).toBe(
			'Room\nWe begin with the colonial archive.\n' +
				'Original: Nous commençons par l’archive coloniale.\n'
		);
		expect(formatTranscript(translated, 'markdown', at, DEFAULT_LABELS, options)).toContain(
			'\n**Room**\n\nWe begin with the colonial archive.\n\n' +
				'> *Original:* Nous commençons par l’archive coloniale.\n'
		);
	});

	it('sets the original as each cue’s italic second line in WebVTT and SubRip', () => {
		const options = { original: true };
		const vtt = formatTranscript(translated, 'vtt', at, DEFAULT_LABELS, options);
		expect(vtt).toContain('<v Room>We begin with</v>\n<i>Nous commençons par</i>\n');
		const srt = formatTranscript(translated, 'srt', at, DEFAULT_LABELS, options);
		expect(srt).toContain(
			'00:00:02,000 --> 00:00:03,000\n[Room] the colonial archive.\n<i>l’archive coloniale.</i>\n'
		);
		// A line with no original gains no empty italic line.
		const bare = formatTranscript(
			[{ ...translated[1], sourceText: '' }],
			'srt',
			at,
			DEFAULT_LABELS,
			options
		);
		expect(bare).not.toContain('<i>');
	});

	// Whisper's translate task writes English with no transcription of what was said. Such a
	// transcript offers no bilingual export, and asked for one anyway, writes exactly what it
	// would without: no "Original:" heading over nothing.
	it('writes a translation with no original speech as if the original were not asked for', () => {
		const english = translated.map((line) => ({ ...line, sourceText: '' }));
		expect(hasOriginalSpeech(english)).toBe(false);
		for (const format of ['markdown', 'text', 'vtt', 'srt'] as const) {
			const asked = formatTranscript(english, format, at, DEFAULT_LABELS, { original: true });
			expect(asked).toBe(formatTranscript(english, format, at));
			expect(asked).not.toContain('Original');
			expect(asked).not.toContain('<i>');
		}
	});
});

describe('recentLines', () => {
	const line = (id: number, startMs?: number, endMs?: number): TranscriptLine => ({
		id,
		text: `line ${id}`,
		sourceText: '',
		origin: 'system',
		...(startMs === undefined ? {} : { startMs, endMs })
	});

	it('keeps what reaches into the window before the latest line ends', () => {
		const lines = [line(3, 600_000, 610_000), line(2, 250_000, 320_000), line(1, 0, 60_000)];
		// The window opens at 310 s: line 2 is still running then, so it is kept whole.
		expect(recentLines(lines, 300_000).map((l) => l.id)).toEqual([3, 2]);
	});

	it('keeps everything when nothing can be placed on the timeline', () => {
		const lines = [line(2), line(1)];
		expect(recentLines(lines, 60_000)).toEqual(lines);
	});
});

describe('reusing the paragraphs that did not change', () => {
	const line = (id: number, origin: 'microphone' | 'system', text: string) => ({
		id,
		origin,
		text,
		sourceText: ''
	});

	it('makes a new item only for the paragraph that grew, and for what follows a new marker', () => {
		const reuse = createItemReuse();
		const log = [line(1, 'system', 'One.'), line(2, 'microphone', 'Two.')];
		const items = (lines: typeof log, markers: Parameters<typeof withMarkers>[1] = []) =>
			reuse(withMarkers(groupTranscript([...lines].reverse(), markers), markers));
		const first = items(log);
		const grown = items([...log, line(3, 'microphone', 'Three.')]);
		expect(grown[0]).toBe(first[0]);
		expect(grown[1]).not.toBe(first[1]);
		expect(grown[1]).toMatchObject({ paragraph: { text: 'Two. Three.' } });

		const marked = items(log, [{ id: 1.5, label: '', atMs: 0 }]);
		expect(marked.map((item) => item.kind)).toEqual(['paragraph', 'marker', 'paragraph']);
		expect(marked[0]).toBe(first[0]);
		expect(marked[2]).toMatchObject({ paragraph: { text: 'Two.' } });
	});
});
