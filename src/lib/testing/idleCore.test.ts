import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { IDLE_CORE } from './idleCore';

// The mocked core answers `null` to any command it has no handler for, which is right for the
// core's unit-returning commands and wrong for every other: a component test that reaches an
// unanswered one gets `null` where the app gets a value, and passes or fails for the wrong
// reason. So every command whose wrapper in `tauri.ts` returns a value has an idle answer.
const TAURI_TS = readFileSync(new URL('../tauri.ts', import.meta.url), 'utf8');

/** Each wrapped command with the type its `invoke` returns. */
const wrapped = [...TAURI_TS.matchAll(/invoke<([^(]*?)>\(\s*'([a-z_]+)'/g)].map((m) => ({
	type: m[1].trim(),
	command: m[2]
}));

describe('the idle core', () => {
	it('finds the wrappers it checks', () => {
		expect(wrapped.length).toBeGreaterThan(40);
		expect(wrapped.some(({ type }) => type === 'void')).toBe(true);
	});

	it('answers every command that returns a value', () => {
		const unanswered = wrapped
			.filter(({ type, command }) => type !== 'void' && !(command in IDLE_CORE))
			.map(({ command }) => command);
		expect(unanswered).toEqual([]);
	});

	it('answers only commands the app has', () => {
		const commands = new Set(wrapped.map(({ command }) => command));
		expect(Object.keys(IDLE_CORE).filter((command) => !commands.has(command))).toEqual([]);
	});
});
