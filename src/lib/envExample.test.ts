import { readFileSync, readdirSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// `.env.example` is where a developer finds what can be set. The core reads each variable by name
// and has a default of its own, so the list falls behind without a word: it had no model for
// OpenAI's subtitles a month after they shipped.

const root = new URL('../../', import.meta.url);
const read = (path: string) => readFileSync(new URL(path, root), 'utf8');

const example = new Map(
	[...read('.env.example').matchAll(/^(?:# )?([A-Z][A-Z_]+)=(.*)$/gm)].map(([, name, value]) => [
		name,
		value
	])
);

const settings = read('src-tauri/src/session/settings.rs');
const overrides = [
	...settings.matchAll(
		/\b(?:host|model|server|var\))\(\s*(?:var,\s*)?"([A-Z_]+)"(?:,\s*(DEFAULT_[A-Z_]+))?/g
	)
].map(([, name, fallback]) => ({ name, fallback }));
const keys = [...read('src-tauri/src/secrets.rs').matchAll(/"([A-Z]+_API_KEY)"/g)].map(
	([, name]) => name
);

/** The models and hosts the core falls back to, by the name of their constant. */
const defaults = new Map(
	readdirSync(new URL('src-tauri/src/', root), { recursive: true, encoding: 'utf8' })
		.filter((path) => path.endsWith('.rs'))
		.flatMap((path) => [
			...read(`src-tauri/src/${path.replaceAll('\\', '/')}`).matchAll(
				/const (DEFAULT_[A-Z_]+): &str = "([^"]+)";/g
			)
		])
		.map(([, name, value]) => [name, value])
);

describe('.env.example', () => {
	it('names every variable the core reads, and no other', () => {
		expect(overrides.length).toBeGreaterThan(10);
		expect(keys.length).toBeGreaterThan(4);
		const names = new Set([...overrides.map(({ name }) => name), ...keys]);
		expect([...example.keys()].sort()).toEqual([...names].sort());
	});

	it("gives each override the core's own default", () => {
		const withDefault = overrides.filter(({ fallback }) => fallback);
		expect(withDefault.length).toBeGreaterThan(10);
		expect(withDefault.map(({ name }) => `${name}=${example.get(name)}`)).toEqual(
			withDefault.map(({ name, fallback }) => `${name}=${defaults.get(fallback)}`)
		);
	});
});
