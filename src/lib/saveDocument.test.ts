import { beforeEach, describe, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';
const mocks = vi.hoisted(() => ({ save: vi.fn(), clear: vi.fn() }));
vi.mock('./tauri', () => ({ api: { saveTranscript: mocks.save }, isTauri: () => true }));
vi.mock('./recovery', () => ({ recovery: { clear: mocks.clear } }));
import { saveTranscriptDocument, transcriptDocument } from './saveDocument';
import { setLocale } from './i18n';
import { DEFAULT_START_OPTIONS } from './startOptions';
import {
	beginSession,
	clearTranscript,
	pushCaption,
	restoreTranscript,
	savedPath,
	transcript,
	transcriptDirty
} from './stores';
const line = {
	id: 1,
	text: 'Bonjour',
	sourceText: '',
	origin: 'microphone' as const,
	startMs: 0,
	endMs: 500
};
beforeEach(() => {
	vi.clearAllMocks();
	mocks.clear.mockResolvedValue(undefined);
	setLocale('en');
	clearTranscript();
	transcript.set([line]);
});
it('cancel preserves dirty state, saved path and recovery', async () => {
	mocks.save.mockResolvedValue(null);
	expect(await saveTranscriptDocument('text')).toBe('');
	expect(get(transcriptDirty)).toBe(true);
	expect(get(savedPath)).toBe('');
	expect(mocks.clear).not.toHaveBeenCalled();
});
it('captions arriving while the dialog is open remain dirty and recoverable', async () => {
	mocks.save.mockImplementation(async () => {
		transcript.set([{ ...line, id: 2, text: 'New' }, line]);
		return 'D:\\Chosen\\transcript.txt';
	});
	await saveTranscriptDocument('text');
	expect(get(transcriptDirty)).toBe(true);
	expect(mocks.clear).not.toHaveBeenCalled();
	expect(mocks.save.mock.calls[0][0]).not.toContain('New');
});
it('a successful save records the chosen destination and retires recovery', async () => {
	mocks.save.mockResolvedValue('D:\\Chosen\\captions.srt');
	await saveTranscriptDocument('srt');
	expect(get(savedPath)).toBe('D:\\Chosen\\captions.srt');
	expect(get(transcriptDirty)).toBe(false);
	expect(mocks.clear).toHaveBeenCalledOnce();
});

// A transcript of a recording was titled as live captions, did not say which file it was of, and
// had no language for Word to check its spelling in, though the operator had chosen one.
describe('the transcript of a recording', () => {
	const recorded = { ...DEFAULT_START_OPTIONS, provider: 'whisper' as const };
	const heard = { ...line, turnId: 1, final: true };
	const recording = { name: 'Entretien 3.m4a', durationMs: null };
	const word = () => transcriptDocument(get(transcript), [], 'docx', new Date());

	it('is titled after the file and marked with the language chosen for it', () => {
		beginSession({ ...recorded, recording, spokenLanguage: 'fr' });
		pushCaption(heard);
		expect(word()).toContain('Transcript of Entretien 3.m4a<');
		expect(word()).toContain('<w:lang w:val="fr" w:eastAsia="fr" w:bidi="fr"/>');
		expect(transcriptDocument(get(transcript), [], 'markdown', new Date())).toMatch(
			/^# Transcript of Entretien 3\.m4a\n/
		);
	});

	it('leaves a language nobody chose unchecked', () => {
		beginSession({ ...recorded, recording, spokenLanguage: null });
		pushCaption(heard);
		expect(word()).toContain('<w:noProof/>');
	});

	it('is of a recording still when a recovery file does not say which', () => {
		restoreTranscript([{ ...line, played: 'recording' }]);
		expect(word()).toContain('Transcript of a recording<');
	});

	it('gives its name to nothing that was heard live, before or after it', () => {
		beginSession({ ...recorded, recording });
		pushCaption(heard);
		beginSession(recorded);
		pushCaption({ ...heard, turnId: 2 });
		expect(word()).toContain('Live captions transcript<');
	});
});
