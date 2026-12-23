import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';

// Windows alone has these keys; the setting is ignored on the other systems. A platform's file
// replaces the whole `windows` list, so each one that has a list has to say it again.
it.each(['tauri.conf.json', 'tauri.linux.conf.json'])(
	'no window in %s reloads on F5 or Ctrl+R',
	(file) => {
		const config = JSON.parse(
			readFileSync(new URL(`../../src-tauri/${file}`, import.meta.url), 'utf8')
		) as { app: { windows: { label: string; browserAcceleratorKeys?: boolean }[] } };
		expect(config.app.windows.map((w) => [w.label, w.browserAcceleratorKeys])).toEqual([
			['operator', false],
			['overlay', false]
		]);
	}
);
