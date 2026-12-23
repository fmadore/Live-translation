import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

// On Linux the overlay is created unfocusable (`focusable: false`, GTK's `accept-focus`), which
// only `src-tauri/tauri.linux.conf.json` says. With `focus: false` alone, tao turns
// `accept-focus` back on at the window's first draw, after the setup has turned it off, so an
// idle overlay could be given the keyboard: an older IceWM did, at launch (docs/linux.md). Not on
// Windows, where tao would write `WS_EX_NOACTIVATE` back over the overlay's move mode.
//
// It is also created hidden there, and shown once the setup has taken it out of the window
// manager's hands (`src-tauri/src/overlay/linux_impl.rs`).
//
// A platform configuration replaces the whole `windows` array, so the Linux one repeats every
// window; this test keeps it the same as `tauri.conf.json` but for those two flags.

const TAURI = new URL('../../src-tauri/', import.meta.url);

type Window = Record<string, unknown> & { label: string };
const windows = (file: string) =>
	(JSON.parse(readFileSync(new URL(file, TAURI), 'utf8')) as { app?: { windows?: Window[] } }).app
		?.windows;

describe('the Linux window configuration', () => {
	const main = windows('tauri.conf.json')!;
	const linux = windows('tauri.linux.conf.json')!;

	it('creates the overlay unfocusable and hidden, otherwise the same as tauri.conf.json', () => {
		const overlay = linux.find((window) => window.label === 'overlay');
		expect(overlay).toMatchObject({ focusable: false, visible: false });
		expect(linux.map(({ focusable: _, visible: __, ...window }) => window)).toEqual(main);
	});

	it('leaves the overlay focusable and visible at creation on the other systems', () => {
		const overlay = main.find((window) => window.label === 'overlay');
		expect(overlay).not.toHaveProperty('focusable');
		expect(overlay).not.toHaveProperty('visible');
	});
});
