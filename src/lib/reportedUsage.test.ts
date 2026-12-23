// What a run's reported usage stands for (#370): the time of the connection that reported it, and
// never a connection that ended without a report, or the previous run.

import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { get } from 'svelte/store';
import { ledgerCost } from './billing';
import { DEFAULT_START_OPTIONS } from './startOptions';
import {
	applyStatus,
	applyUsage,
	beginSession,
	billingChanges,
	options,
	reportedUsage
} from './stores';

const STARTED = Date.parse('2026-12-15T10:00:00Z');
const HOUR = 3_600_000;
const at = (hours: number) => vi.setSystemTime(STARTED + hours * HOUR);
const usage = (costUsd: number) => applyUsage({ origin: 'system', lane: 0, costUsd });
const cost = (hours: number) =>
	ledgerCost(['system'], 'gemini', get(billingChanges), hours * HOUR, get(reportedUsage));

beforeEach(() => {
	vi.useFakeTimers({ toFake: ['Date'] });
	at(0);
	options.set({
		...DEFAULT_START_OPTIONS,
		mode: 'translate',
		provider: 'gemini',
		source: 'system'
	});
	beginSession();
	applyStatus({ state: 'running', origin: 'system', lane: 0 });
});

afterEach(() => {
	applyStatus({ state: 'idle' });
	options.set({ ...DEFAULT_START_OPTIONS });
	vi.useRealTimers();
});

it('keeps the estimate of the time before a pause that brought no report', () => {
	at(1);
	applyStatus({ state: 'paused', origin: 'system', lane: 0 });
	at(2);
	applyStatus({ state: 'connecting', origin: 'system', lane: 0 });
	applyStatus({ state: 'running', origin: 'system', lane: 0 });
	at(3);
	usage(0.2);
	expect(cost(3)).toBeCloseTo(1.73 + 0.2);
});

it('counts a report that arrives as the pause drains for the time before it', () => {
	at(1);
	applyStatus({ state: 'paused', origin: 'system', lane: 0 });
	usage(0.2);
	expect(cost(2)).toBeCloseTo(0.2);
});

it('keeps the estimate of a connection that dropped before reporting', () => {
	at(1);
	applyStatus({ state: 'reconnecting', origin: 'system', lane: 0 });
	applyStatus({ state: 'running', origin: 'system', lane: 0 });
	at(2);
	usage(0.2);
	expect(cost(2)).toBeCloseTo(1.73 + 0.2);
});

it('keeps the estimate of a connection a planned handover ended without a report', () => {
	at(1);
	applyStatus({ state: 'running', origin: 'system', lane: 0 });
	at(2);
	usage(0.2);
	expect(cost(2)).toBeCloseTo(1.73 + 0.2);
});

it('does not charge the time spent reconnecting', () => {
	at(1);
	applyStatus({ state: 'reconnecting', origin: 'system', lane: 0 });
	expect(cost(2)).toBeCloseTo(1.73);
	at(2);
	applyStatus({ state: 'running', origin: 'system', lane: 0 });
	expect(cost(3)).toBeCloseTo(2 * 1.73);
});

it('does not charge a new run for the previous one, still draining', () => {
	beginSession();
	usage(0.2);
	expect(get(reportedUsage)).toEqual({});
	applyStatus({ state: 'running', origin: 'system', lane: 0 });
	usage(0.1);
	expect(get(reportedUsage).system?.costUsd).toBeCloseTo(0.1);
});

it('ignores usage that arrives when no run is on', () => {
	applyStatus({ state: 'idle' });
	usage(0.2);
	expect(get(reportedUsage)).toEqual({});
});
