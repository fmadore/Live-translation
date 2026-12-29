import { existsSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import {
	AUDIO_SOURCES,
	EVT,
	GLOBAL_SHORTCUTS,
	GRAPHICS_OUTCOMES,
	ORIGINS,
	OUTPUT_MODES,
	PROVIDERS,
	SESSION_STATES,
	TIP_PURCHASE_OUTCOMES,
	TIP_TIERS,
	TRAY_COMMANDS,
	UPDATE_CHECKS,
	WHISPER_MODELS,
	ZOOM_STATES
} from './types';
import type {
	AppPage,
	CurrentRun,
	DesktopKeys,
	ModelSpeed,
	Provider,
	RunStatus,
	SourceSwitch,
	StatusUpdate,
	Timed
} from './types';
import { captureSettings } from './deviceFailure.svelte';
import { en } from './i18n/en';
import { DEMO_LANGUAGES } from './languages';
import { GLOBAL_SHORTCUT_KEYS } from './globalShortcuts';
import { PAGES, pageAddress } from './pages.svelte';
import { PROVIDER_META } from './providers';
import { DEFAULT_START_OPTIONS } from './startOptions';
import {
	glossaryEngineLimit,
	MAX_GLOSSARY_TERM_LENGTH,
	MAX_GLOSSARY_TERMS,
	SHORT_LIST_TERMS
} from './glossary';

// The interface and the core agree on command names, event names and the string values of
// shared enums only by convention: nothing at runtime connects them, and a mismatch shows up
// as a rejected IPC call, an event nobody hears, or a value that fails to deserialize. These
// tests read the Rust source, as `errors.test.ts` does for error ids, so a rename on either
// side fails here instead.

const rust = (path: string) =>
	readFileSync(new URL(`../../src-tauri/src/${path}`, import.meta.url), 'utf8');
const TAURI_TS = readFileSync(new URL('./tauri.ts', import.meta.url), 'utf8');

/** A Rust field's name as `#[serde(rename_all = "camelCase")]` writes it. */
const camelCase = (field: string) => field.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());

const sorted = (values: Iterable<string>) => [...values].sort();

describe('commands', () => {
	// The `COMMANDS` list alone: the file's tests write command names out too.
	const names = rust('command_names.rs');
	const list = names.slice(names.indexOf('pub const COMMANDS'));
	const core = [...list.slice(0, list.indexOf('];')).matchAll(/^\s+"([a-z_]+)",$/gm)].map(
		(m) => m[1]
	);
	const wrapped = [...TAURI_TS.matchAll(/invoke<[^>]*>\(\s*'([a-z_]+)'/g)].map((m) => m[1]);

	it('finds both lists', () => {
		expect(core.length).toBeGreaterThan(20);
		expect(core).toContain('start_session');
		expect(wrapped).toContain('start_session');
	});

	it('wraps exactly the commands the core registers', () => {
		expect(sorted(new Set(wrapped))).toEqual(sorted(core));
	});
});

describe('events', () => {
	const source = rust('types.rs');
	const block = source.slice(source.indexOf('pub mod events {'));
	const core = [
		...block.slice(0, block.indexOf('\n}')).matchAll(/pub const [A-Z_]+: &str = "([a-z-]+)";/g)
	].map((m) => m[1]);
	/** Sent from the operator window to the overlay; the core never emits or listens for it.
	 *  `overlay-state` used to be the other half, until the overlay lost `emit` (B4): the core
	 *  sends it now, on the overlay's behalf. */
	const WEBVIEW_ONLY = ['overlay-config'];

	it('finds the core event names', () => {
		expect(core).toContain('caption');
		expect(core.length).toBeGreaterThan(5);
	});

	it('listens under the names the core emits, plus the webview-only pair', () => {
		expect(sorted(Object.values(EVT))).toEqual(sorted([...core, ...WEBVIEW_ONLY]));
	});
});

describe('the pages the core opens', () => {
	// One arm to a line, however rustfmt broke it.
	const source = rust('links.rs').replace(/\s+/g, ' ');
	/** The address each `match` arm of `kind` gives in the function `name`, by variant. */
	const addresses = (kind: string, name: string) => {
		const arm = new RegExp(
			`((?:${kind}::\\w+(?: \\| )?)+) => (?:\\{ )?(?:Some\\( ?"([^"]+)"|None)`,
			'g'
		);
		const body = source.split(`fn ${name}(`)[1].split(' fn ')[0];
		return new Map(
			[...body.matchAll(arm)].flatMap(([, variants, address]) =>
				variants.split(' | ').map((v) => [v.trim().slice(kind.length + 2), address ?? null])
			)
		);
	};

	it('are the ones the interface shows', () => {
		const core = addresses('AppPage', 'address');
		expect(core.size).toBe(Object.keys(PAGES).length);
		for (const [variant, address] of core) {
			const page = (variant[0].toLowerCase() + variant.slice(1)) as Extract<AppPage, string>;
			expect(pageAddress(page), variant).toBe(address);
		}
	});

	it.each([
		['where each engine’s key is made', 'key_page', (p: Provider) => ({ apiKeys: p })],
		['where each engine’s rate is published', 'price_page', (p: Provider) => ({ prices: p })]
	])('include the page %s', (_, name, page) => {
		const core = addresses('Provider', name);
		const names = serdeNames(rust('types.rs'), 'Provider');
		expect(sorted(core.keys())).toEqual(sorted(names.keys()));
		for (const [variant, id] of names) {
			expect(pageAddress(page(id as Provider)), variant).toBe(core.get(variant));
		}
	});

	it('include every page of the system’s settings a failed capture names', () => {
		const named = ['micCapture', 'micStream', 'systemCapture']
			.map((id) => captureSettings({ id: `error.${id}` }))
			.sort();
		expect(sorted(serdeVariants(rust('links.rs'), 'SettingsPage'))).toEqual(named);
	});
});

// The two overlays are one page, which knows the second by the address the core opens it at.
it('opens the second overlay at the address its page looks for', () => {
	const [, page, second] = /WebviewUrl::App\("(\/\w+)\?(\w+)"/.exec(rust('placement/second.rs'))!;
	const source = readFileSync(new URL(`../routes${page}/+page.svelte`, import.meta.url), 'utf8');
	expect(source).toContain(`new URLSearchParams(window.location.search).has('${second}')`);
});

/** The JSON strings a serde enum accepts. */
const serdeVariants = (source: string, name: string) => [...serdeNames(source, name).values()];

/** Each variant of a serde enum and its JSON string: an explicit `rename` wins, then
 *  `rename_all`. */
function serdeNames(source: string, name: string): Map<string, string> {
	const start = source.indexOf(`pub enum ${name} {`);
	expect(start, `pub enum ${name} not found`).toBeGreaterThan(-1);
	// Everything since the previous item closed; the first item in a file has none.
	const attributes = source.slice(Math.max(0, source.lastIndexOf('\n}', start)), start);
	const renameAll = /#\[serde\((?:tag = "\w+", )?rename_all = "([a-z-]+|camelCase)"\)\]/.exec(
		attributes
	)?.[1];
	const body = source.slice(start, source.indexOf('\n}', start)).split('\n').slice(1);

	const names = new Map<string, string>();
	let rename: string | undefined;
	for (const line of body) {
		const explicit = /#\[serde\(rename = "([^"]+)"\)\]/.exec(line);
		if (explicit) {
			rename = explicit[1];
			continue;
		}
		const variant = /^\s+([A-Z][A-Za-z0-9]*)(?: \{.*\})?,?\s*$/.exec(line);
		if (!variant) continue;
		names.set(variant[1], rename ?? applyRenameAll(variant[1], renameAll));
		rename = undefined;
	}
	return names;
}

function applyRenameAll(variant: string, rule: string | undefined): string {
	switch (rule) {
		case 'lowercase':
			return variant.toLowerCase();
		case 'kebab-case':
			return variant.replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase();
		case 'camelCase':
			return variant[0].toLowerCase() + variant.slice(1);
		// No `rename_all`: serde keeps the variant's name as written.
		case undefined:
			return variant;
		// A rule this helper has not learnt would otherwise read as no rule at all, and the
		// comparison below would fail on every variant instead of naming the cause.
		default:
			throw new Error(`#[serde(rename_all = "${rule}")] is not handled here`);
	}
}

describe('shared enums', () => {
	const types = rust('types.rs');

	it('reads serde renames the way serde does', () => {
		expect(serdeVariants(types, 'Provider')).toContain('gemini-transcribe');
		expect(serdeVariants(types, 'Provider')).toContain('openai');
		expect(applyRenameAll('StopSession', 'kebab-case')).toBe('stop-session');
	});

	it.each([
		['AudioSource', types, AUDIO_SOURCES],
		['Origin', types, ORIGINS],
		['Provider', types, PROVIDERS],
		['OutputMode', types, OUTPUT_MODES],
		['SessionState', types, SESSION_STATES],
		['DemoLanguage', types, DEMO_LANGUAGES],
		['TrayCommand', rust('tray.rs'), TRAY_COMMANDS],
		['GlobalShortcut', rust('hotkeys.rs'), GLOBAL_SHORTCUTS],
		['UpdateChecks', rust('update.rs'), UPDATE_CHECKS],
		['TipTier', rust('tips.rs'), TIP_TIERS],
		['TipPurchaseOutcome', rust('tips.rs'), TIP_PURCHASE_OUTCOMES],
		// The model picker's ids, which the model commands and the start options carry.
		['ModelId', rust('whisper/models.rs'), WHISPER_MODELS]
	] as const)('%s has the same values on both sides', (name, source, values) => {
		expect(sorted(values)).toEqual(sorted(serdeVariants(source, name)));
	});

	it('DesktopKeys has the same states on both sides', () => {
		const states: Record<DesktopKeys['state'], true> = {
			asking: true,
			granted: true,
			refused: true,
			missing: true
		};
		expect(sorted(Object.keys(states))).toEqual(
			sorted(serdeVariants(rust('hotkeys.rs'), 'DesktopKeys'))
		);
	});

	// Settings prints the system-wide keys; the core registers them. Each accelerator, in the
	// plugin's syntax, is the printed keys in the same order.
	it('the system-wide keys Settings prints are the ones the core registers', () => {
		const source = rust('hotkeys.rs');
		const PLUGIN = { control: 'Control', alt: 'Alt', shift: 'Shift', p: 'KeyP', o: 'KeyO' };
		for (const shortcut of GLOBAL_SHORTCUTS) {
			const variant = shortcut.replace(/(^|-)([a-z])/g, (_, _dash, c: string) => c.toUpperCase());
			const accelerator = new RegExp(`Self::${variant} => "([^"]+)"`).exec(source)?.[1];
			expect(accelerator).toBe(GLOBAL_SHORTCUT_KEYS[shortcut].map((k) => PLUGIN[k]).join('+'));
		}
	});

	// Read when the test runs rather than in the table above, which is built as the file loads:
	// the module may be a file or a folder, and a missing one should fail this test alone.
	it('ZoomState has the same values on both sides', () => {
		const file = existsSync(new URL('../../src-tauri/src/zoom.rs', import.meta.url))
			? 'zoom.rs'
			: 'zoom/mod.rs';
		expect(sorted(ZOOM_STATES)).toEqual(sorted(serdeVariants(rust(file), 'ZoomState')));
	});
});

// Reported usage is priced by the core and the time between reports by the interface, at the same
// list rate, so a price change made on one side only would bend the cost meter mid-session.
describe('list rates', () => {
	it.each([
		['openai-transcribe', 'openai/transcribe.rs', 'RATE_PER_HOUR'],
		['mistral', 'mistral/client.rs', 'RATE_REALTIME_3']
	] as const)('%s costs the same on both sides', (provider, file, name) => {
		const rate = new RegExp(`^const ${name}: f64 = ([\\d.]+);$`, 'm').exec(rust(file))?.[1];
		expect(Number(rate)).toBe(PROVIDER_META[provider].hourlyEstimate);
	});
});

// The fallback banner's request (#248): the fields the core reads are the ones the interface
// sends, under the argument name the handler takes.
describe('SourceSwitch', () => {
	const types = rust('types.rs');
	const block = types.slice(types.indexOf('pub struct SourceSwitch {'));
	const fields = [...block.slice(0, block.indexOf('\n}')).matchAll(/^\s+pub ([a-z_]+):/gm)].map(
		(m) => camelCase(m[1])
	);
	// Every field and no other: `Required` fails the type check on a missing one, the object
	// literal on an extra one.
	const sent: Required<SourceSwitch> = {
		origin: 'system',
		from: 'gemini',
		to: 'whisper',
		whisperModel: 'small',
		whisperGpu: true,
		reconnecting: false
	};

	it('has the same fields on both sides', () => {
		expect(fields.length).toBeGreaterThan(3);
		expect(sorted(fields)).toEqual(sorted(Object.keys(sent)));
	});

	it('is passed as the argument the handler names', () => {
		expect(rust('commands.rs')).toMatch(
			/pub async fn switch_source_engine\([^)]*request: SourceSwitch/
		);
		expect(TAURI_TS).toMatch(/invoke<void>\('switch_source_engine', \{ request \}\)/);
	});
});

describe('ModelSpeed', () => {
	it('has the same fields on both sides', () => {
		const source = rust('whisper/speed.rs');
		const fields = (name: string) => {
			const block = source.slice(source.indexOf(`pub struct ${name} {`));
			const found = block.slice(0, block.indexOf('\n}')).matchAll(/^\s+pub ([a-z_]+):/gm);
			return sorted([...found].map(([, field]) => camelCase(field)));
		};
		const timed: Timed = { audioMs: 0, tookMs: 0 };
		const graphics: NonNullable<ModelSpeed['graphics']> = {
			timed,
			device: null,
			npu: false,
			outcome: 'right'
		};
		const speed: ModelSpeed = { processor: timed, graphics, threads: null, busy: false };
		expect(fields('Timed')).toEqual(sorted(Object.keys(timed)));
		expect(fields('OnGraphics')).toEqual(sorted(Object.keys(graphics)));
		expect(fields('Speed')).toEqual(sorted(Object.keys(speed)));
	});

	it('has the same outcomes on both sides', () => {
		expect(sorted(GRAPHICS_OUTCOMES)).toEqual(
			sorted(serdeVariants(rust('whisper/speed.rs'), 'Outcome'))
		);
	});
});

// What the core adds to the events of a run. The window sorts them by it, and the answers of a
// start and a stop name a run by the same number.
describe('OfRun', () => {
	it('has the same fields on both sides', () => {
		const types = rust('types.rs');
		const block = types.slice(types.indexOf('pub struct OfRun<T> {'));
		const fields = [...block.slice(0, block.indexOf('\n}')).matchAll(/^\s+pub ([a-z_]+): (.+),$/gm)]
			// The event itself, whose fields go beside these.
			.filter(([, , type]) => type !== 'T')
			.map(([, name]) => camelCase(name));
		const added: Omit<RunStatus, keyof StatusUpdate> = { run: 1, elapsedMs: 0 };
		expect(sorted(fields)).toEqual(sorted(Object.keys(added)));
	});

	it('brings a reloaded window the run going on, with the same fields on both sides', () => {
		const types = rust('types.rs');
		const block = types.slice(types.indexOf('pub struct CurrentRun {'));
		const fields = [...block.slice(0, block.indexOf('\n}')).matchAll(/^\s+pub ([a-z_]+):/gm)];
		const told: Omit<CurrentRun, 'run' | 'elapsedMs'> = {
			options: DEFAULT_START_OPTIONS,
			paused: false,
			statuses: []
		};
		expect(sorted(fields.map(([, name]) => camelCase(name)))).toEqual(sorted(Object.keys(told)));
		expect(rust('commands.rs')).toMatch(
			/pub async fn current_run\([^)]*\) -> Result<Option<OfRun<CurrentRun>>, AppError>/
		);
	});

	it('is what a start and a stop answer with', () => {
		const commands = rust('commands.rs');
		const answer = (name: string) =>
			new RegExp(`pub async fn ${name}\\([^)]*\\) -> Result<(.+), AppError>`).exec(commands)?.[1];
		expect(answer('start_session')).toBe('u64');
		expect(answer('stop_session')).toBe('Option<u64>');
		expect(TAURI_TS).toContain("invoke<number>('start_session'");
		expect(TAURI_TS).toContain("invoke<number | null>('stop_session'");
	});
});

// The macOS application menu's labels, which the catalogues hold and the core writes.
describe('AppMenuLabels', () => {
	it('has a field for each message of the catalogue, and no other', () => {
		const source = rust('app_menu.rs');
		const block = source.slice(source.indexOf('pub struct AppMenuLabels {'));
		const fields = [...block.slice(0, block.indexOf('\n}')).matchAll(/^\s+([a-z_]+): String,/gm)];
		expect(sorted(fields.map(([, name]) => camelCase(name)))).toEqual(
			sorted(Object.keys(en.appMenu))
		);
	});

	// Shown until the window has loaded and pushed the interface language's.
	it('starts with the English messages', () => {
		const source = rust('app_menu.rs');
		const block = source.slice(source.indexOf('fn english() -> Self {'));
		const labels = [...block.matchAll(/^\s+([a-z_]+): "([^"]+)"\.into\(\),/gm)];
		expect(Object.fromEntries(labels.map(([, name, label]) => [camelCase(name), label]))).toEqual(
			en.appMenu
		);
	});
});

describe('names and terms', () => {
	const source = rust('glossary.rs');
	const constant = (name: string) => {
		const found = source.match(new RegExp(`pub const ${name}: usize = (\\d+);`));
		if (!found) throw new Error(`${name} not found in glossary.rs`);
		return Number(found[1]);
	};

	it('has the limits the core enforces', () => {
		expect(MAX_GLOSSARY_TERMS).toBe(constant('MAX_TERMS'));
		expect(MAX_GLOSSARY_TERM_LENGTH).toBe(constant('MAX_TERM_CHARS'));
		expect(SHORT_LIST_TERMS).toBe(constant('SHORT_LIST_TERMS'));
	});

	it('sends each engine as many terms as the core does', () => {
		const body = source.slice(source.indexOf('pub fn engine_limit'));
		const arms = body.slice(0, body.indexOf('\n}'));
		const arm = (limit: string) =>
			sorted(
				(
					arms.match(
						new RegExp(
							`((?:Provider::\\w+\\s*\\|\\s*)*Provider::\\w+)\\s*=>\\s*\\{?\\s*Some\\(${limit}\\)`
						)
					)?.[1] ?? ''
				)
					.split(/\s*\|\s*/)
					.map((name) => name.trim().replace('Provider::', ''))
			);
		expect(arm('SHORT_LIST_TERMS')).toEqual(['Gemini', 'Mistral', 'OpenAiTranscribe', 'Qwen']);
		expect(arm('MAX_TERMS')).toEqual(['GeminiTranscribe']);
		expect(glossaryEngineLimit('gemini')).toBe(SHORT_LIST_TERMS);
		expect(glossaryEngineLimit('mistral')).toBe(SHORT_LIST_TERMS);
		expect(glossaryEngineLimit('openai-transcribe')).toBe(SHORT_LIST_TERMS);
		expect(glossaryEngineLimit('qwen')).toBe(SHORT_LIST_TERMS);
		expect(glossaryEngineLimit('gemini-transcribe')).toBe(MAX_GLOSSARY_TERMS);
	});
});
