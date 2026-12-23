import { describe, expect, it } from 'vitest';
import { buildRecordingOptions, createEstimate, proposedChoice } from './recording';
import { DEFAULT_START_OPTIONS } from './startOptions';
import type { StartOptions, WhisperModelId, WhisperModelInfo } from './types';

const installed = (...ids: WhisperModelId[]) =>
	(['tiny', 'base', 'small', 'turbo'] as const).map((id) => ({
		id,
		bytes: 1,
		downloadedBytes: 0,
		installed: ids.includes(id),
		downloading: false
	})) as WhisperModelInfo[];

const setup = (extra: Partial<StartOptions> = {}): StartOptions => ({
	...DEFAULT_START_OPTIONS,
	...extra
});
const recording = { name: 'interview.mp3', durationMs: 60_000 };

describe('what the dialog proposes', () => {
	it('is the model of the setup where it is downloaded, else the most accurate that is', () => {
		const model = (whisperModel: WhisperModelId, ...ready: WhisperModelId[]) =>
			proposedChoice(setup({ whisperModel }), installed(...ready)).model;
		expect(model('tiny', 'tiny', 'small')).toBe('tiny');
		expect(model('turbo', 'tiny', 'small')).toBe('small');
		// None to go by: the setup's, which the dialog then offers to download.
		expect(model('small')).toBe('small');
	});

	it('is the language and the task of the setup', () => {
		expect(proposedChoice(setup({ spokenLanguage: 'fr' }), [])).toMatchObject({
			spokenLanguage: 'fr',
			translate: false
		});
		expect(proposedChoice(setup({ provider: 'whisper-translate' }), []).translate).toBe(true);
	});
});

describe('the options of a recording’s run', () => {
	const cloud = setup({
		provider: 'gemini',
		mode: 'translate',
		source: 'both',
		targetLanguage: 'fr',
		secondTargetLanguage: 'de',
		dropMicEcho: true,
		glossary: ['Ouidah'],
		rehearsal: 'en'
	});

	it('leave the engine and the languages of the setup out of it', () => {
		const choice = { model: 'small', spokenLanguage: 'fr', translate: false } as const;
		expect(buildRecordingOptions(cloud, recording, choice)).toMatchObject({
			provider: 'whisper',
			mode: 'transcribe',
			source: 'system',
			secondTargetLanguage: null,
			whisperModel: 'small',
			spokenLanguage: 'fr',
			dropMicEcho: false,
			glossary: ['Ouidah'],
			recording
		});
		expect(buildRecordingOptions(cloud, recording, choice)).not.toHaveProperty('rehearsal');
	});

	it('translate into English, by a model that can', () => {
		const translated = (model: WhisperModelId) =>
			buildRecordingOptions(cloud, recording, { model, spokenLanguage: null, translate: true });
		expect(translated('small')).toMatchObject({
			provider: 'whisper-translate',
			mode: 'translate',
			targetLanguage: 'en'
		});
		expect(translated('turbo')).toMatchObject({ provider: 'whisper', mode: 'transcribe' });
	});
});

describe('the time that is left', () => {
	it('goes by the speed since the first report, once there is one', () => {
		const estimate = createEstimate(600_000);
		expect(estimate.leftMs).toBeNull();
		// The model took a minute to load, which is not how fast it transcribes.
		estimate.note(20_000, 60_000);
		expect(estimate.leftMs).toBeNull();
		// 80 s of the recording in 8 s, so the 500 s that remain take 50.
		estimate.note(100_000, 68_000);
		expect(estimate.leftMs).toBeCloseTo(50_000);
		estimate.note(600_000, 118_000);
		expect(estimate.leftMs).toBe(0);
	});

	it('does not take a pause for slowness', () => {
		const estimate = createEstimate(600_000);
		estimate.note(20_000, 1_000);
		estimate.note(40_000, 2_000);
		estimate.interrupt();
		// Ten minutes later.
		estimate.note(60_000, 602_000);
		expect(estimate.leftMs).toBeNull();
		estimate.note(80_000, 603_000);
		expect(estimate.leftMs).toBeCloseTo(26_000);
	});

	it('ignores a report that brings nothing new, or that comes late', () => {
		const estimate = createEstimate(100_000);
		estimate.note(0, 0);
		estimate.note(20_000, 1_000);
		estimate.note(40_000, 2_000);
		estimate.note(40_000, 9_000);
		estimate.note(30_000, 9_500);
		expect(estimate.leftMs).toBeCloseTo(3_000);
	});
});
