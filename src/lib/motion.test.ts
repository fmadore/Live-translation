import { readdirSync, readFileSync } from 'node:fs';
import { expect, it } from 'vitest';

// An endless animation repaints for as long as it is on screen, which here is a whole event: the
// status line and dot that once pulsed took 7% of a processor core, paused or not. The caret of
// a caption still being spoken may blink: it is on screen only then, and its two steps are two
// repaints a second.
it('lets nothing repeat for ever but the caret', () => {
	const files = readdirSync('src', { recursive: true, encoding: 'utf8' }).filter((file) =>
		/\.(svelte|css)$/.test(file)
	);
	const endless = files.flatMap((file) =>
		[...readFileSync(`src/${file}`, 'utf8').matchAll(/animation[^;{]*\binfinite\b[^;]*/g)].map(
			([declaration]) => declaration
		)
	);
	expect(endless.length).toBeGreaterThan(0);
	for (const declaration of endless)
		expect(declaration).toMatch(/^animation: blink [\d.]+s steps\(1\) infinite$/);
});
