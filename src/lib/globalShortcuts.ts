// The opt-in system-wide keys (`src-tauri/src/hotkeys.rs`): what the Settings row prints and
// announces. The core registers and hears them; this window only says which they are and
// whether the system let the app have them.

import { writable } from 'svelte/store';
import { isMac } from './platform';
import type { DesktopKeys, GlobalShortcut, GlobalShortcutStatus } from './types';

/** A key of a system-wide combination, as the catalog names it (`$t.keys`). `control` is the
 *  Control key on every system, unlike the window shortcuts' `ctrl`, which is Command on a
 *  Mac: the system-wide keys are ⌃⌥⇧ there, a set Mac apps leave alone. */
export type GlobalKeyName = 'control' | 'alt' | 'shift' | 'p' | 'o';

/** Each combination: the window's own P and O with Alt added. Ctrl+Alt+Shift is a set that
 *  PowerPoint, Keynote, Zoom, Teams and the browsers do not use, where Ctrl+Shift+P opens a
 *  private browser window. `contract.test.ts` holds this to the core's accelerators. */
export const GLOBAL_SHORTCUT_KEYS: Record<GlobalShortcut, readonly GlobalKeyName[]> = {
	'toggle-pause': ['control', 'alt', 'shift', 'p'],
	'toggle-overlay': ['control', 'alt', 'shift', 'o']
};

/** ARIA's names for the keys, whatever the interface language. */
const ARIA: Record<GlobalKeyName, string> = {
	control: 'Control',
	alt: 'Alt',
	shift: 'Shift',
	p: 'P',
	o: 'O'
};

/** The keys in the order the system writes them: Ctrl, Alt, Shift on Windows; Control, Option,
 *  Shift (⌃⌥⇧) on a Mac, which is also Apple's order. The table already holds both. */
export function globalKeyParts(
	shortcut: GlobalShortcut,
	names: Record<GlobalKeyName, string>
): string[] {
	return GLOBAL_SHORTCUT_KEYS[shortcut].map((key) => names[key]);
}

/** The combination as the operator reads it: `Ctrl+Alt+Shift+P`, or `⌃⌥⇧P` on a Mac. */
export function globalKeyLabel(
	shortcut: GlobalShortcut,
	names: Record<GlobalKeyName, string>,
	mac = isMac
): string {
	return globalKeyParts(shortcut, names).join(mac ? '' : '+');
}

/** The value for `aria-keyshortcuts`. */
export function ariaGlobalShortcut(shortcut: GlobalShortcut): string {
	return GLOBAL_SHORTCUT_KEYS[shortcut].map((key) => ARIA[key]).join('+');
}

/** What the core last answered while the keys were wanted (`nativeSync`): kept after Stop, so
 *  a refusal can still be read in Settings, and emptied when the switch goes off. */
export const globalShortcutStatus = writable<GlobalShortcutStatus>({ registered: [], failed: [] });

/** Where the keys stand with a desktop that holds them for the app. Null everywhere but on Linux
 *  under Wayland, and there too while the switch is off, unless the desktop's answer was no. */
export const desktopKeys = writable<DesktopKeys | null>(null);

/** GTK's names for the modifiers this window names too. */
const GTK_MODIFIERS: Record<string, GlobalKeyName> = {
	Control: 'control',
	Ctrl: 'control',
	Primary: 'control',
	Alt: 'alt',
	Shift: 'shift'
};

/** The keys a desktop says it has for a shortcut, one key cap for each combination. KDE writes
 *  them as the user reads them. GNOME puts a sentence around GTK's notation, in the desktop's
 *  language (`Press <Shift><Control><Alt>p`): out of that, the combinations as this window
 *  writes them. */
export function desktopKeyParts(said: string, names: Record<GlobalKeyName, string>): string[][] {
	if (!said) return [];
	const combinations = [...said.matchAll(/((?:<\w+>)+)(\w+)/g)];
	if (!combinations.length) return [said.split('+')];
	return combinations.map(([, held, key]) => {
		const modifiers = [...held.matchAll(/\w+/g)].map(([name]) => GTK_MODIFIERS[name] ?? name);
		const ours = (['control', 'alt', 'shift'] as const).filter((name) => modifiers.includes(name));
		return [
			...modifiers.filter((name) => !(ours as string[]).includes(name)),
			...ours.map((name) => names[name]),
			key.length === 1 ? key.toUpperCase() : key
		];
	});
}

/** The refused combinations as one phrase, joined with the language's “or”. */
export function refusedPhrase(labels: readonly string[], localeTag: string): string {
	return new Intl.ListFormat(localeTag, { type: 'disjunction' }).format(labels);
}

/** The combinations the system refused, as the operator reads them, in table order. */
export function refusedLabels(
	status: GlobalShortcutStatus,
	names: Record<GlobalKeyName, string>,
	mac = isMac
): string[] {
	return (Object.keys(GLOBAL_SHORTCUT_KEYS) as GlobalShortcut[])
		.filter((shortcut) => status.failed.includes(shortcut))
		.map((shortcut) => globalKeyLabel(shortcut, names, mac));
}
