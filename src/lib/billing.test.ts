import { describe, expect, it } from 'vitest';
import { addReport, billedAt, ledgerCost, runStreams } from './billing';
import { DEFAULT_START_OPTIONS } from './startOptions';
import type { StartOptions } from './types';

const HOUR = 3_600_000;
const gemini: StartOptions = {
	...DEFAULT_START_OPTIONS,
	mode: 'translate',
	provider: 'gemini',
	targetLanguage: 'fr'
};

describe('what a run streams', () => {
	const everything: StartOptions = { ...gemini, source: 'both', secondTargetLanguage: 'de' };

	it('is every source of a live run, once per caption language', () => {
		expect(runStreams('live', { ...gemini, source: 'both' })).toEqual({
			usesMic: true,
			usesSystem: true,
			tracks: ['microphone', 'system'],
			tags: ['twoSources']
		});
		expect(runStreams('live', everything)).toMatchObject({
			tracks: ['microphone', 'microphone:1', 'system', 'system:1'],
			tags: ['twoSources', 'twoLanguages']
		});
		expect(runStreams('live', { ...gemini, source: 'system' })).toEqual({
			usesMic: false,
			usesSystem: true,
			tracks: ['system'],
			tags: []
		});
	});

	// Review D17: the estimate and the tag followed the saved source, so a rehearsal with Both
	// saved showed twice what it was streaming.
	it('is one System-origin stream per language for a rehearsal, whatever source is saved', () => {
		for (const source of ['microphone', 'system', 'both'] as const)
			expect(runStreams('rehearsal', { ...everything, source })).toEqual({
				usesMic: false,
				usesSystem: true,
				tracks: ['system', 'system:1'],
				tags: ['twoLanguages']
			});
	});

	it('is the microphone in one language for a dictation, whatever the setup says', () => {
		for (const source of ['microphone', 'system', 'both'] as const)
			expect(runStreams('dictation', { ...everything, source })).toEqual({
				usesMic: true,
				usesSystem: false,
				tracks: ['microphone'],
				tags: []
			});
	});

	it('names no multiplier where nothing is billed per stream', () => {
		for (const provider of ['whisper', 'ondevice'] as const)
			expect(runStreams('live', { ...everything, provider, mode: 'transcribe' }).tags).toEqual([]);
	});
});

describe('the cost ledger', () => {
	it('bills every stream at the setup’s rate while nothing changes, as the estimate always did', () => {
		expect(ledgerCost(['microphone', 'system'], 'gemini', [], HOUR)).toBeCloseTo(2 * 1.73);
	});

	it('stops billing a stream that ended, and bills it again when it runs again', () => {
		const changes = [
			{ track: 'system' as const, provider: null, atMs: HOUR / 2 },
			{ track: 'system' as const, provider: 'gemini' as const, atMs: HOUR }
		];
		expect(ledgerCost(['system'], 'gemini', changes, HOUR)).toBeCloseTo(1.73 / 2);
		expect(ledgerCost(['system'], 'gemini', changes, 2 * HOUR)).toBeCloseTo(1.73 * 1.5);
		expect(billedAt('system', 'gemini', changes)).toBe('gemini');
		expect(billedAt('microphone', 'gemini', changes)).toBe('gemini');
	});

	it('counts time on offline Whisper as free', () => {
		const changes = [
			{ track: 'system' as const, provider: null, atMs: HOUR / 4 },
			{ track: 'system' as const, provider: 'whisper' as const, atMs: HOUR / 4 + 1_000 }
		];
		const cost = ledgerCost(['microphone', 'system'], 'openai', changes, HOUR);
		expect(cost).toBeCloseTo(3.06 + 3.06 / 4);
		expect(billedAt('system', 'openai', changes)).toBe('whisper');
	});

	it('uses provider-reported usage for the time it covers and estimates the rest', () => {
		// Real usage of $0.12 reported at 30 minutes; at 60 minutes, add 30 min of estimate.
		const reported = { system: addReport(undefined, 0.12, 0, HOUR / 2) };
		expect(ledgerCost(['system'], 'gemini', [], HOUR, reported)).toBeCloseTo(0.12 + 1.73 / 2);
		// Until then, only the reported amount counts.
		expect(ledgerCost(['system'], 'gemini', [], HOUR / 2, reported)).toBeCloseTo(0.12);
		// Switching to offline Whisper after reported usage keeps the real cost accrued before.
		const switched = [{ track: 'system' as const, provider: 'whisper' as const, atMs: HOUR / 2 }];
		expect(ledgerCost(['system'], 'gemini', switched, HOUR, reported)).toBeCloseTo(0.12);
	});

	it('keeps the estimate of a stretch that ended without a report (#370)', () => {
		// Half an hour with no report, a pause of half an hour, then half an hour reported.
		const changes = [
			{ track: 'system' as const, provider: null, atMs: HOUR / 2 },
			{ track: 'system' as const, provider: 'gemini' as const, atMs: HOUR }
		];
		const before = ledgerCost(['system'], 'gemini', changes, 1.5 * HOUR);
		expect(before).toBeCloseTo(1.73);
		const reported = { system: addReport(undefined, 0.12, HOUR, 1.5 * HOUR) };
		expect(ledgerCost(['system'], 'gemini', changes, 1.5 * HOUR, reported)).toBeCloseTo(
			0.12 + 1.73 / 2
		);
	});

	it('joins the reports of one connection and keeps two connections apart', () => {
		const first = addReport(undefined, 0.1, 0, 1_000);
		const same = addReport(first, 0.1, 0, 3_000);
		expect(same).toEqual({ costUsd: 0.2, covered: [{ from: 0, to: 3_000 }] });
		const next = addReport(same, 0.1, 5_000, 6_000);
		expect(next.covered).toEqual([
			{ from: 0, to: 3_000 },
			{ from: 5_000, to: 6_000 }
		]);
	});
});
