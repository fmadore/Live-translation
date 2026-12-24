// What every page has: its head, the bar at its top and its foot.

import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { AUTHOR, homeOf, LINKS, NAME, ORIGIN, SHORT_NAME, type Lang } from './config';
import type { Content } from './content/en';
import { html, raw, type Html } from './html';
import { inline } from './markdown';

export const ASSETS = join(process.cwd(), 'site', 'assets');

/** The address of one of the site's own files, which changes with the file: a page never runs
 *  with the styles of the version before it. */
export function asset(name: string): string {
	const hash = createHash('sha256')
		.update(readFileSync(join(ASSETS, name)))
		.digest('hex');
	return `/assets/${name}?v=${hash.slice(0, 8)}`;
}

/** The page loads nothing from anywhere else, and this keeps it so. `docs/privacy.md` says it to
 *  the visitor. */
const POLICY = [
	"default-src 'none'",
	"script-src 'self'",
	"style-src 'self'",
	"img-src 'self' data:",
	"font-src 'self'",
	// No page asks for anything. Lighthouse does, from inside the page, to read robots.txt.
	"connect-src 'self'",
	"base-uri 'none'",
	"form-action 'none'"
].join('; ');

export const PERSON = {
	'@type': 'Person',
	'@id': `${AUTHOR.url}#person`,
	name: AUTHOR.name,
	url: AUTHOR.url
};
export const WEBSITE = { '@id': `${ORIGIN}/#website` };

export interface Page {
	lang: Lang;
	/** From the root of the site, `/installing.html`. */
	path: string;
	/** Of this page alone: the app's name comes after it, except on the home page, which has it. */
	title: string;
	description: string;
	/** What the picture that comes with a shared link shows. */
	card: string;
	type: 'website' | 'article';
	/** False for a page that search engines should leave out. */
	listed?: boolean;
	/** The same page in the site's other languages. */
	translations?: Lang[];
	structured?: object[];
	style: 'home.css' | 'guide.css';
	/** The words of the bar and the foot. */
	words: Content;
	current?: 'guides' | 'privacy';
	body: Html;
}

const REGION: Record<Lang, string> = { en: 'en_GB', fr: 'fr_FR', de: 'de_DE' };
/** The picture that comes with a shared link, taken with those of the app
 *  (`npm run screenshots:website`). */
export const cardOf = (lang: Lang): string =>
	`${ORIGIN}/assets/social-card${lang === 'en' ? '' : `-${lang}`}.jpg`;

const LANGUAGE: Record<Lang, string> = { en: 'English', fr: 'Français', de: 'Deutsch' };

const LOGO = html`<svg viewBox="0 0 1024 1024" aria-hidden="true">
	<rect width="1024" height="1024" rx="224" fill="#191d23" />
	<g fill="none" stroke-width="72" stroke-linecap="round" stroke-linejoin="round">
		<path
			stroke="#5ad1a0"
			d="M184 496 C222 496 232 344 280 344 C330 344 340 648 390 648 C436 648 444 428 486 428 C524 428 530 544 562 544 C586 544 592 496 620 496 L840 496"
		/>
		<path stroke="#e9ebef" d="M500 680 L840 680" />
	</g>
</svg>`;

const ARROW = html`<svg viewBox="0 0 20 20" aria-hidden="true">
	<path
		fill="none"
		stroke="currentColor"
		stroke-width="2"
		stroke-linecap="round"
		stroke-linejoin="round"
		d="M10 16.5V4M4.5 9.5 10 4l5.5 5.5"
	/>
</svg>`;

function head(page: Page): Html {
	const url = ORIGIN + page.path;
	return html`
		<meta charset="utf-8" />
		<meta http-equiv="Content-Security-Policy" content="${POLICY}" />
		<meta name="viewport" content="width=device-width, initial-scale=1" />
		<meta name="color-scheme" content="light dark" />
		<meta name="theme-color" content="#0e1013" />
		<title>${page.title}${!page.translations && ` · ${SHORT_NAME}`}</title>
		<meta name="description" content="${page.description}" />
		<meta name="author" content="${AUTHOR.name}" />
		${
			page.listed === false
				? html`<meta name="robots" content="noindex" />`
				: html`<link rel="canonical" href="${url}" />`
		}
		${
			page.translations && [
				...page.translations.map(
					(lang) =>
						html`<link rel="alternate" hreflang="${lang}" href="${ORIGIN}${homeOf(lang)}" /> `
				),
				html`<link rel="alternate" hreflang="x-default" href="${ORIGIN}/" />`
			]
		}
		<meta property="og:type" content="${page.type}" />
		<meta property="og:site_name" content="${NAME}" />
		<meta property="og:title" content="${page.title}" />
		<meta property="og:description" content="${page.description}" />
		<meta property="og:url" content="${url}" />
		<meta property="og:image" content="${cardOf(page.lang)}" />
		<meta property="og:image:width" content="1200" />
		<meta property="og:image:height" content="630" />
		<meta property="og:image:alt" content="${page.card}" />
		<meta property="og:locale" content="${REGION[page.lang]}" />
		${page.translations
			?.filter((lang) => lang !== page.lang)
			.map((lang) => html`<meta property="og:locale:alternate" content="${REGION[lang]}" /> `)}
		<meta name="twitter:card" content="summary_large_image" />
		${
			page.structured &&
			html`<script type="application/ld+json">
				${raw(
					JSON.stringify({ '@context': 'https://schema.org', '@graph': page.structured }).replace(
						/</g,
						'\\u003c'
					)
				)}
			</script>`
		}
		<link rel="icon" href="/favicon.ico" sizes="32x32" />
		<link rel="icon" href="/favicon.svg" type="image/svg+xml" />
		<link rel="apple-touch-icon" href="/apple-touch-icon.png" />
		<link
			rel="preload"
			href="/assets/fonts/archivo-latin-wght-normal.woff2"
			as="font"
			type="font/woff2"
			crossorigin
		/>
		<link rel="stylesheet" href="${asset('base.css')}" />
		<link rel="stylesheet" href="${asset(page.style)}" />
		<script src="${asset('site.js')}" defer></script>
	`;
}

function masthead({ lang, words, translations, current }: Page): Html {
	const home = homeOf(lang);
	const link = (href: string, text: string, kind = '', mark = false) =>
		html`<li${kind && html` class="${kind}"`}>
			<a href="${href}"${mark && html` aria-current="true"`}>${text}</a>
		</li>`;
	return html`<header class="masthead">
		<div class="wrap">
			<a class="logo" href="${home}">${LOGO}<span>${NAME}</span></a>
			<nav aria-label="${words.nav.label}">
				<ul>
					${link(`${home}#features`, words.nav.features, 'wide')}
					${link(`${home}#engines`, words.nav.engines, 'wide')}
					${link(
						current ? '/privacy.html' : `${home}#privacy`,
						words.nav.privacy,
						'wide',
						current === 'privacy'
					)}
					${link(current ? '/guides.html' : `${home}#guides`, words.nav.guides, '', current === 'guides')}
					${link(`${home}#download`, words.nav.download)}
				</ul>
			</nav>
			${
				translations &&
				html`<nav class="languages" aria-label="${words.languages}">
					${translations.map(
						(to) =>
							html`<a
								href="${homeOf(to)}"
								lang="${to}"
								hreflang="${to}"
								title="${LANGUAGE[to]}"
								${to === lang && html`aria-current="page"`}
								><span aria-hidden="true">${to.toUpperCase()}</span
								><span class="sr-only">${LANGUAGE[to]}</span></a
							> `
					)}
				</nav>`
			}
		</div>
	</header>`;
}

function footer({ lang, words }: Page): Html {
	const { footer: text } = words;
	const english = lang === 'en' ? '' : html` hreflang="en"`;
	const away = html` target="_blank" rel="noopener"`;
	return html`<footer class="foot">
		<div class="wrap">
			<ul aria-label="${text.label}">
				<li><a href="/privacy.html" ${english}>${text.privacy}</a></li>
				<li><a href="/changelog.html" ${english}>${text.changelog}</a></li>
				<li><a href="${LINKS.issues}" ${away}>${text.support}</a></li>
				<li><a href="${LINKS.repository}" ${away}>${text.source}</a></li>
				<li><a href="${LINKS.blob}/docs/README.md" ${away}>${text.developers}</a></li>
			</ul>
			<p>${inline(text.credit)}</p>
			<p>${text.zoom}</p>
		</div>
		<a class="to-top" href="#top" title="${words.top}" hidden
			>${ARROW}<span class="sr-only">${words.top}</span></a
		>
	</footer>`;
}

export function document(page: Page): string {
	return html`<!doctype html>
		<html lang="${page.lang}">
			<head>
				${head(page)}
			</head>
			<body id="top">
				<a class="skip" href="#main">${page.words.skip}</a>
				${masthead(page)} ${page.body} ${footer(page)}
			</body>
		</html>`.text
		.replace(/\n\s*\n/g, '\n')
		.replace(/^\t+/gm, '');
}
