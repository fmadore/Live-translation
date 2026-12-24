// The guides are Markdown, read on GitHub as well as here, so their links are written for GitHub:
// `usability.md#pause`, `assets/guides/recording.webp`. This turns them into the site's.

import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { Marked, type Tokens } from 'marked';
import { LINKS, ORIGIN } from './config';
import { PUBLISHED } from './guides';
import { escape, raw, type Html } from './html';
import { imageSize } from './images';

export const DOCS = join(process.cwd(), 'docs');

export interface Heading {
	level: number;
	id: string;
	/** Its words, as HTML. */
	html: string;
}

/** The id GitHub gives a heading, so that one address works there and here. */
export function headingId(text: string): string {
	return text
		.toLowerCase()
		.replace(/[^\p{L}\p{M}\p{N}\-_ ]/gu, '')
		.replace(/ /g, '-');
}

/** Where a link of a page in docs/ leads on the site: the page itself if the site has it, and
 *  otherwise the file on GitHub. */
function resolve(href: string): string {
	if (href.startsWith(`${ORIGIN}/`)) return href.slice(ORIGIN.length);
	if (/^([a-z][a-z\d+.-]*:|#)/i.test(href)) return href;
	const [path, id] = href.split('#');
	const hash = id ? `#${id}` : '';
	const page = /^([\w-]+)\.md$/.exec(path)?.[1];
	if (page && PUBLISHED.has(page)) return `/${page}.html${hash}`;
	if (path.startsWith('assets/')) return `/${path}`;
	return `${LINKS.blob}/docs/${path}${hash}`;
}

const isExternal = (href: string) => /^https?:/.test(href);

/** The quotation marks and apostrophes of print, for the straight ones that Markdown is typed with. */
const printed = (text: string) =>
	text
		.replaceAll("'", '’')
		.replace(/(^|[\s([])"/g, '$1“')
		.replaceAll('"', '”');

/** A link, in a new tab when it leaves the site. */
function anchor(href: string, content: string, attributes = ''): string {
	const target = resolve(href);
	const away = isExternal(target) ? ' target="_blank" rel="noopener"' : '';
	return `<a href="${escape(target)}"${attributes}${away}>${content}</a>`;
}

function renderer(headings: Heading[], attributes = '') {
	const ids = new Set<string>();
	const marked = new Marked({ gfm: true });
	marked.use({
		walkTokens(token) {
			if (token.type === 'text') token.text = printed((token as Tokens.Text).text);
		},
		renderer: {
			heading({ tokens, depth }: Tokens.Heading) {
				const content = this.parser.parseInline(tokens);
				const base = headingId(this.parser.parseInline(tokens, this.parser.textRenderer));
				let id = base;
				for (let n = 1; ids.has(id); n++) id = `${base}-${n}`;
				ids.add(id);
				headings.push({ level: depth, id, html: content });
				if (depth === 1) return `<h1>${content}</h1>\n`;
				// For the mouse: the keyboard and a screen reader have the list of the page's headings.
				const self = `<a class="self" href="#${id}" aria-hidden="true" tabindex="-1">#</a>`;
				return `<h${depth} id="${id}">${content}${self}</h${depth}>\n`;
			},
			link({ href, tokens }: Tokens.Link) {
				return anchor(href, this.parser.parseInline(tokens), attributes);
			},
			image({ href, text }: Tokens.Image) {
				const src = resolve(href);
				if (isExternal(src)) throw new Error(`${href}: the site shows no picture from elsewhere`);
				// The pictures have two pixels for each one of the window they show, and the app's own
				// colours in the dark where there is a second one for it.
				const { width, height } = imageSize(readFileSync(join(DOCS, href)));
				const dark = src.replace('.webp', '-dark.webp');
				const source = existsSync(join(DOCS, dark))
					? `<source srcset="${escape(dark)}" media="(prefers-color-scheme: dark)" />`
					: '';
				return (
					`<a class="picture" href="${escape(src)}"><picture>${source}` +
					`<img src="${escape(src)}" alt="${escape(text)}" width="${width / 2}" height="${height / 2}" loading="lazy" />` +
					'</picture></a>'
				);
			},
			table(token: Tokens.Table) {
				const row = (cells: Tokens.TableCell[], tag: 'th' | 'td') =>
					`<tr>${cells
						.map(({ tokens }) => `<${tag}>${this.parser.parseInline(tokens)}</${tag}>`)
						.join('')}</tr>`;
				return (
					`<div class="table" tabindex="0"><table><thead>${row(token.header, 'th')}</thead>` +
					`<tbody>${token.rows.map((cells) => row(cells, 'td')).join('')}</tbody></table></div>\n`
				);
			}
		}
	});
	return marked;
}

/** A page of docs/: its body without the title, which the template sets, and its headings. */
export function renderPage(source: string): { title: string; body: Html; headings: Heading[] } {
	const headings: Heading[] = [];
	const text = renderer(headings).parse(source, { async: false });
	const [first, ...rest] = headings;
	if (first?.level !== 1 || rest.some(({ level }) => level === 1))
		throw new Error('A page has one title, at its top');
	return {
		title: first.html,
		body: raw(text.replace(/^\s*<h1>.*?<\/h1>\s*/, '')),
		headings: rest
	};
}

/** A sentence of the site's own, with links, bold and code. `attributes` go on the links to the
 *  guides: the French and German pages say that those are in English. */
export function inline(text: string, attributes = ''): Html {
	const marked = renderer([]);
	marked.use({
		renderer: {
			link({ href, tokens }: Tokens.Link) {
				const guide = resolve(href).startsWith('/') ? attributes : '';
				return anchor(href, this.parser.parseInline(tokens), guide);
			}
		}
	});
	return raw(marked.parseInline(text, { async: false }));
}
