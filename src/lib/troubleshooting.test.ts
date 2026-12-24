import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

/** The troubleshooting guide quotes the app's messages, so that people find them by what they read
 *  on screen. A message worded anew has to be changed there too. */

const read = (path: string) => readFileSync(path, 'utf8');
/** One line, as the guide wraps its text and the core its longest sentence. */
const flat = (text: string) => text.replace(/\\?\s+/g, ' ');

const APP = flat(
	[
		'src/lib/i18n/en.ts',
		'src/lib/i18n/mac.ts',
		'src/lib/i18n/linux.ts',
		'src-tauri/src/lib.rs' // the one message shown before there is an interface
	]
		.map(read)
		.join('\n')
);

/** What stands in italics, without bold text and code. `…` stands for a part that changes. */
const quoted = (markdown: string) =>
	Array.from(
		flat(markdown.replace(/\*\*[^*]+\*\*|`[^`]*`/g, '')).matchAll(/\*([^*]+)\*/g),
		([, text]) => text
	);

const missing = (text: string) =>
	text
		.split('…')
		.map((part) => part.trim())
		.filter((part) => part && !APP.includes(part));

describe('the troubleshooting guide', () => {
	const messages = quoted(read('docs/troubleshooting.md'));

	it('quotes messages the app really shows', () => {
		expect(messages.length).toBeGreaterThan(30);
		expect(messages.flatMap(missing)).toEqual([]);
	});

	it('has every reason a disabled Start can give', () => {
		const block = /blocked: \{([\s\S]*?)\n\t\t\}/.exec(read('src/lib/i18n/en.ts'))?.[1] ?? '';
		const reasons = Array.from(block.matchAll(/: '([^']+)'/g), ([, text]) => text);
		expect(reasons.length).toBeGreaterThan(5);
		expect(reasons.filter((reason) => !messages.includes(reason))).toEqual([]);
	});
});
