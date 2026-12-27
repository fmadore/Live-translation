// Whether an audience can read the captions, measured in the pixels the overlay paints: every
// row over a white slide and over a black one, the letters against what surrounds them.
//
// `captionColour.ts` works the same ratio out for the readout in Settings, from the layers it
// knows about. This holds the pixels to that number, so neither the overlay's stylesheet nor
// the calculation can drift into promising more than the room sees.

import { expect, test, type Page } from '@playwright/test';
import {
	CAPTION_CONTRAST_TARGET,
	captionContrast,
	DEFAULT_CAPTION_PALETTE,
	type CaptionPalette
} from '../../src/lib/captionColour';

const STEP = { '.lead': 'lead', '.label': 'final', '.final': 'final', '.live': 'live' } as const;
type Kind = keyof typeof STEP;

/** One stretch of text on screen: what it is, and where. */
interface Stretch {
	kind: Kind;
	text: string;
	x: number;
	y: number;
	width: number;
	height: number;
}

async function openOverlay(page: Page, query: string, slide: string, palette: CaptionPalette) {
	await page.addInitScript((p) => {
		localStorage.setItem('overlay.captionColour', p.text);
		localStorage.setItem('overlay.scrimColour', p.scrim);
		localStorage.setItem('overlay.scrimOpacity', String(p.scrimOpacity));
	}, palette);
	await page.goto(`/overlay/${query}`);
	// On a layer of their own the captions are drawn in plain grey edges, as in the real window, which
	// is transparent. On the opaque slide below them, Windows would colour the edges of the letters,
	// and a small name would be measured by its fringes.
	await page.addStyleTag({
		content:
			`.stage::before { content: ''; position: fixed; inset: 0; z-index: -1; background: ${slide}; }` +
			'.captions { will-change: transform; }' +
			'.caret { visibility: hidden; }'
	});
	await page.evaluate(() => document.fonts.ready);
	await expect(page.locator('.captions .row').first()).toBeVisible();
}

/** Each lead-in, caption and label on screen, line by line as the text wraps. */
const stretches = (page: Page) =>
	page.evaluate(() => {
		const found: Stretch[] = [];
		const add = (kind: Kind, node: Node) => {
			const range = document.createRange();
			range.selectNodeContents(node);
			for (const { x, y, width, height } of range.getClientRects())
				// A line trimmed above the region is laid out all the same, outside the window.
				if (width > 8 && y >= 0 && y + height <= innerHeight + 1)
					found.push({ kind, text: node.textContent!.slice(0, 40), x, y, width, height });
		};
		for (const label of document.querySelectorAll('.captions .label')) add('.label', label);
		for (const line of document.querySelectorAll('.captions .line:not(.probe)'))
			for (const node of line.childNodes)
				if (node instanceof HTMLElement && node.classList.contains('lead')) add('.lead', node);
				else if (node instanceof Text && node.data.trim())
					add(line.classList.contains('final') ? '.final' : '.live', node);
		return found;
	});

/** The contrast of each stretch. The same view is read with its ink and without it, shadows and
 *  backing left in place: where the two differ most is a letter, and what is within two pixels
 *  of one and does not differ is what the eye tells it from. */
async function measured(page: Page, where: Stretch[]): Promise<number[]> {
	const inked = await page.screenshot();
	const bare = await page.addStyleTag({
		content: '.captions * { color: transparent !important; }'
	});
	const plain = await page.screenshot();
	await bare.evaluate((style) => (style as HTMLElement).remove());

	return page.evaluate(
		async ([a, b, boxes]) => {
			const pixels = async (png: string) => {
				const response = await fetch(`data:image/png;base64,${png}`);
				const image = await createImageBitmap(await response.blob());
				const canvas = new OffscreenCanvas(image.width, image.height).getContext('2d')!;
				canvas.drawImage(image, 0, 0);
				return canvas.getImageData(0, 0, image.width, image.height);
			};
			const [ink, ground] = [await pixels(a), await pixels(b)];
			const linear = (v: number) => {
				const c = v / 255;
				return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
			};
			const luminance = ({ data }: ImageData, i: number) =>
				0.2126 * linear(data[i]) + 0.7152 * linear(data[i + 1]) + 0.0722 * linear(data[i + 2]);
			const mean = (values: number[]) => values.reduce((sum, v) => sum + v, 0) / values.length;

			return boxes.map((box) => {
				const at = (x: number, y: number) => 4 * (y * ink.width + x);
				const [left, top] = [Math.ceil(box.x), Math.ceil(box.y)];
				const right = Math.min(ink.width, Math.floor(box.x + box.width));
				const bottom = Math.min(ink.height, Math.floor(box.y + box.height));
				const change = (x: number, y: number) =>
					x < left || x >= right || y < top || y >= bottom
						? 0
						: Math.abs(ink.data[at(x, y) + 1] - ground.data[at(x, y) + 1]);
				let most = 0;
				for (let y = top; y < bottom; y++)
					for (let x = left; x < right; x++) most = Math.max(most, change(x, y));
				const letters: number[] = [];
				const around: number[] = [];
				for (let y = top; y < bottom; y++)
					for (let x = left; x < right; x++) {
						if (change(x, y) >= 0.92 * most) {
							letters.push(luminance(ink, at(x, y)));
							continue;
						}
						if (change(x, y) > 0.04 * most) continue;
						let beside = false;
						for (let dy = -2; dy <= 2; dy++)
							for (let dx = -2; dx <= 2; dx++) beside ||= change(x + dx, y + dy) >= 0.92 * most;
						if (beside) around.push(luminance(ink, at(x, y)));
					}
				const [light, dark] = [mean(letters), mean(around)].sort((p, q) => q - p);
				return (light + 0.05) / (dark + 0.05);
			});
		},
		[inked.toString('base64'), plain.toString('base64'), where] as const
	);
}

const PALETTES: Record<string, CaptionPalette> = {
	'the default colours': DEFAULT_CAPTION_PALETTE,
	'high contrast': { text: '#ffffff', scrim: '#000000', scrimOpacity: 0.95 },
	'dark ink on a light backing': { text: '#101010', scrim: '#f2f2f2', scrimOpacity: 0.72 }
};

// Two speakers with a lead-in and names, and four rows with names and languages: the more rows,
// the further the first is from the edge the backing used to be strongest at.
const VIEWS = [
	{ name: 'two speakers', query: '', height: 320 },
	{ name: 'four rows in the default strip', query: '?language=bilingual-both', height: 160 },
	{ name: 'four rows in a tall window', query: '?language=bilingual-both', height: 480 }
];

for (const [colours, palette] of Object.entries(PALETTES)) {
	const judged = captionContrast(palette);
	for (const view of VIEWS) {
		test(`${view.name} can be read over a white slide and a black one in ${colours}`, async ({
			page
		}) => {
			await page.setViewportSize({ width: 1280, height: view.height });
			for (const slide of ['#ffffff', '#000000']) {
				await openOverlay(page, view.query, slide, palette);
				const rows = await stretches(page);
				expect(rows.length).toBeGreaterThanOrEqual(view.query ? 8 : 5);
				const ratios = await measured(page, rows);
				rows.forEach(({ kind, text }, i) => {
					const step = judged.steps.find((s) => s.step === STEP[kind])!;
					const promised = slide === '#ffffff' ? step.onBright : step.onDark;
					const what = `${kind} “${text}” over ${slide}`;
					expect(ratios[i], what).toBeGreaterThanOrEqual(CAPTION_CONTRAST_TARGET);
					// Less what the antialiasing of small text takes, which differs between machines: a
					// language's two letters came to 0.94 of the promise on one and 0.8996 on another.
					expect(ratios[i], what).toBeGreaterThanOrEqual(0.88 * promised);
				});
			}
		});
	}
}
