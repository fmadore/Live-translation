import { describe, expect, it } from 'vitest';
import { buildDictationOptions, formatDictationText, joinDictationSegments } from './dictation';
import { DEFAULT_START_OPTIONS } from './startOptions';
import { DEFAULT_FILLER_WORDS } from './cleanSpeech';

describe('buildDictationOptions', () => {
	it('forces microphone-only, single-language dictation without echo guard or rehearsal', () => {
		const built = buildDictationOptions({
			...DEFAULT_START_OPTIONS,
			mode: 'translate',
			provider: 'gemini',
			source: 'both',
			targetLanguage: 'en',
			secondTargetLanguage: 'fr',
			dropMicEcho: true,
			rehearsal: 'en',
			glossary: ['Bayreuth']
		});

		expect(built.source).toBe('microphone');
		expect(built.secondTargetLanguage).toBeNull();
		expect(built.dropMicEcho).toBe(false);
		expect(built.rehearsal).toBeUndefined();
		expect(built.dictate).toBe(true);
		expect(built.provider).toBe('gemini');
		expect(built.mode).toBe('translate');
		expect(built.targetLanguage).toBe('en');
		expect(built.glossary).toEqual(['Bayreuth']);
	});
});

describe('joinDictationSegments', () => {
	it('joins trimmed non-empty turns with single spaces', () => {
		expect(joinDictationSegments(['  Hello,   world. ', '', '   ', 'Second\nsentence.'])).toBe(
			'Hello, world. Second sentence.'
		);
	});

	it('does not insert ASCII spaces between adjacent CJK segments', () => {
		expect(joinDictationSegments(['こんにちは。', '元気ですか？'])).toBe(
			'こんにちは。元気ですか？'
		);
		expect(joinDictationSegments(['你好', '世界'])).toBe('你好世界');
	});

	it('keeps spaces between mixed CJK and Latin segments', () => {
		expect(joinDictationSegments(['Hello', '世界'])).toBe('Hello 世界');
	});
});

describe('formatDictationText', () => {
	it('leaves speech untouched when cleanSpeech is off', () => {
		expect(
			formatDictationText(['Um, let us meet tomorrow.'], {
				cleanSpeech: false,
				fillerWords: DEFAULT_FILLER_WORDS
			})
		).toBe('Um, let us meet tomorrow.');
	});

	it('removes configured filler words when cleanSpeech is on', () => {
		expect(
			formatDictationText(['Um, let us, uh, meet tomorrow.', 'Euh, merci.'], {
				cleanSpeech: true,
				fillerWords: DEFAULT_FILLER_WORDS
			})
		).toBe('Let us meet tomorrow. Merci.');
	});
});
