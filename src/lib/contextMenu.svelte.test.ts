import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import { createRawSnippet } from 'svelte';
import Layout from '../routes/+layout.svelte';

/** Whether a right click on `selector`, at (`x`, 10), opens the browser's menu. */
async function opensMenu(selector: string, x = 0) {
	return fireEvent.contextMenu(document.querySelector(selector)!, { clientX: x, clientY: 10 });
}

beforeEach(() => {
	vi.stubEnv('DEV', false);
	render(Layout, {
		props: {
			children: createRawSnippet(() => ({
				render: () => `<main>
					<p id="caption">Welcome <b>everyone</b></p><p id="other">Room</p>
					<input id="text" /><textarea id="notes"></textarea><input id="key" type="password" />
					<input id="box" type="checkbox" /><input id="slider" type="range" />
					<button id="stop"><span id="label">Stop</span></button>
				</main>`
			}))
		}
	});
});
afterEach(() => {
	getSelection()?.removeAllRanges();
	vi.unstubAllEnvs();
});

// Its Reload loses the transcript and the Stop button while a session runs on.
describe('the browser’s right-click menu', () => {
	it('stays shut over the app’s own surface', async () => {
		for (const place of ['main', '#caption', '#stop', '#label', '#box', '#slider'])
			expect(await opensMenu(place), place).toBe(false);
	});

	it('opens in a text field, to paste a key or a link', async () => {
		for (const field of ['#text', '#notes', '#key'])
			expect(await opensMenu(field), field).toBe(true);
	});

	it('opens on selected text, to copy it, and not beside it', async () => {
		getSelection()!.selectAllChildren(document.querySelector('#caption')!);
		// jsdom lays nothing out, so the selected words are placed by hand.
		Range.prototype.getClientRects = () => [new DOMRect(100, 0, 80, 20)] as unknown as DOMRectList;
		expect(await opensMenu('#caption', 140)).toBe(true);
		expect(await opensMenu('#caption', 240)).toBe(false);
		getSelection()!.removeAllRanges();
		expect(await opensMenu('#caption', 140)).toBe(false);
	});

	it('is left alone in development, where Inspect is in it', async () => {
		vi.stubEnv('DEV', true);
		expect(await opensMenu('#stop')).toBe(true);
	});
});
