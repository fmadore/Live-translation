// The pages in English only: the guides, the list of them, the privacy policy, what is new, the
// page for an address that leads nowhere, and what crawlers read.

import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { homeOf, LANGS, LINKS, NAME, ORIGIN } from './config';
import type { Content } from './content/en';
import { day } from './facts';
import { GROUPS, GUIDES, PUBLISHED, type Guide } from './guides';
import { escape, html, raw, type Html } from './html';
import { cardOf, document, PERSON, WEBSITE, type Page } from './layout';
import { DOCS, renderPage, type Heading } from './markdown';
import type { Release } from './release';

/** The day a page of docs/ last changed, from its history. A copy of the repository without its
 *  history gives every file the day of the last commit, so it gives none. */
const shallow = git('rev-parse', '--is-shallow-repository') !== 'false';
function changed(page: string): string | null {
	return (!shallow && git('log', '-1', '--format=%cs', '--', `docs/${page}.md`)) || null;
}
function git(...args: string[]): string {
	try {
		return execFileSync('git', args, {
			encoding: 'utf8',
			stdio: ['ignore', 'pipe', 'ignore']
		}).trim();
	} catch {
		return '';
	}
}

const read = (page: string) => readFileSync(join(DOCS, `${page}.md`), 'utf8');

const trail = (...steps: [name: string, path: string][]) => ({
	'@type': 'BreadcrumbList',
	itemListElement: steps.map(([name, path], i) => ({
		'@type': 'ListItem',
		position: i + 1,
		name,
		item: ORIGIN + path
	}))
});

/** The list of the guides, beside each of them. */
function sidebar(current?: string): Html {
	return html`<nav class="side" aria-label="Guides">
		${GROUPS.map(
			({ title, guides }) =>
				html`<div>
					<h2>${title}</h2>
					<ul>
						${guides.map(
							({ page, title }) =>
								html`<li>
									<a href="/${page}.html" ${page === current && html` aria-current="page"`}
										>${title}</a
									>
								</li>`
						)}
					</ul>
				</div>`
		)}
	</nav>`;
}

/** The headings of a page, beside it on a wide screen and folded above it on a narrow one. */
function contents(headings: Heading[]): { beside: Html; above: Html } | null {
	if (headings.length < 3) return null;
	const list = html`<ul>
		${headings
			.filter(({ level }) => level <= 3)
			.map(
				({ level, id, html: text }) =>
					html`<li class="level-${level}">
						<a href="#${id}">${raw(text.replace(/<\/?a\b[^>]*>/g, ''))}</a>
					</li>`
			)}
	</ul>`;
	return {
		beside: html`<nav class="toc" aria-labelledby="toc-title">
			<h2 id="toc-title">On this page</h2>
			${list}
		</nav>`,
		above: html`<details class="toc-fold">
			<summary>On this page</summary>
			${list}
		</details>`
	};
}

interface Article {
	page: string;
	/** What the page is called in a search result. */
	search: string;
	description: string;
	/** What stands over the title, and where it leads. */
	over: Html;
	steps: [string, string][];
	/** What stands under the text. */
	after?: Html;
	current: Page['current'];
	source: string;
}

function article(words: Content, { page, ...it }: Article): string {
	const { title, body, headings } = renderPage(it.source);
	const path = `/${page}.html`;
	const updated = changed(page === 'changelog' ? 'release-notes' : page);
	const toc = contents(headings);
	return document({
		lang: 'en',
		path,
		title: it.search,
		description: it.description,
		card: words.card,
		type: 'article',
		style: 'guide.css',
		words,
		current: it.current,
		structured: [
			{
				'@type': 'TechArticle',
				headline: it.search,
				description: it.description,
				url: ORIGIN + path,
				inLanguage: 'en',
				...(updated && { dateModified: updated }),
				image: cardOf('en'),
				isPartOf: WEBSITE,
				about: { '@id': `${ORIGIN}/#app` },
				author: { '@id': PERSON['@id'] }
			},
			PERSON,
			trail(...it.steps, [title, path])
		],
		body: html`<div class="wrap shell">
			<main id="main">
				<article class="prose">
					<header>
						<p class="over">${it.over}</p>
						<h1>${raw(title)}</h1>
					</header>
					${toc?.above} ${body}
				</article>
				${it.after}
				<p class="updated">
					${updated && html`Last changed on ${day(updated, 'en')}. `}<a
						href="${LINKS.blob}/docs/${page === 'changelog' ? 'release-notes' : page}.md"
						target="_blank"
						rel="noopener"
						>This page on GitHub</a
					>
				</p>
			</main>
			${toc?.beside} ${sidebar(page)}
		</div>`
	});
}

function guide(words: Content, { page, title, search, description }: Guide): string {
	const at = GUIDES.findIndex((guide) => guide.page === page);
	const step = (to: Guide | undefined, label: string, rel: string) =>
		to && html`<a href="/${to.page}.html" rel="${rel}"><small>${label}</small> ${to.title}</a>`;
	const group = GROUPS.find(({ guides }) => guides.some((guide) => guide.page === page))!;
	return article(words, {
		page,
		search,
		description,
		over: html`<a href="/guides.html">Guides</a> <span aria-hidden="true">/</span> ${group.title}`,
		steps: [
			['Home', '/'],
			['Guides', '/guides.html']
		],
		after: html`<nav class="around" aria-label="Previous and next guide">
			${step(GUIDES[at - 1], 'Previous', 'prev')} ${step(GUIDES[at + 1], 'Next', 'next')}
		</nav>`,
		current: 'guides',
		source: read(page).replace(/^# .*$/m, `# ${title}`)
	});
}

function guideList(words: Content): string {
	return document({
		lang: 'en',
		path: '/guides.html',
		title: 'Guides to live captions and transcripts',
		description:
			'Every guide to Live Translation & Subtitles: installing, captioning an event, offline and cloud engines, Zoom, recordings, transcripts and troubleshooting.',
		card: words.card,
		type: 'website',
		style: 'guide.css',
		words,
		current: 'guides',
		structured: [trail(['Home', '/'], ['Guides', '/guides.html'])],
		body: html`<main id="main" class="wrap guide-list">
			<header>
				<h1>Guides</h1>
				<p>
					New to the app? Start with
					<a href="/installing.html">installing it</a>, then
					<a href="/captioning-an-event.html">captioning an event</a>.
				</p>
			</header>
			${GROUPS.map(
				({ title, guides }) =>
					html`<section>
						<h2>${title}</h2>
						<ul>
							${guides.map(
								({ page, title, description }) =>
									html`<li>
										<h3><a href="/${page}.html">${title}</a></h3>
										<p>${description}</p>
									</li>`
							)}
						</ul>
					</section>`
			)}
		</main>`
	});
}

/** The versions that are out, from the table of docs/release-notes.md, as a page of Markdown. The
 *  oldest have no notes of their own to link to there. */
export function changelog(notes: string, release: Release | null): string {
	const rows = notes.matchAll(
		/^\| \[?([\d.]+)(?:\]\([^)]+\))? \| (?:\[([^\]]+)\]\(([^)]+)\)|[^|]*) \|[^|]*\|[^|]*\| (.+?) \|$/gm
	);
	const versions = [...rows].flatMap(([, version, date, page, brought]) => {
		// Between a release and the day the table hears of it, GitHub knows more.
		if (date) return [{ version, date, page, brought }];
		if (!release || version !== release.version) return [];
		return [
			{ version, date: day(release.date, 'en'), page: `${LINKS.releases}/tag/v${version}`, brought }
		];
	});
	return [
		'# What is new',
		'What each version brought, newest first. The two Stores offer a version once they have checked it, so theirs can be an earlier one.',
		...versions.map(
			({ version, date, page, brought }) =>
				`## Version ${version}\n\n${date}. [Full notes and files](${page})\n\n${brought}`
		)
	].join('\n\n');
}

function missing(words: Content): string {
	return document({
		lang: 'en',
		path: '/404.html',
		title: 'Page not found',
		description: 'This address leads nowhere on the site.',
		card: words.card,
		type: 'website',
		listed: false,
		style: 'guide.css',
		words,
		current: 'guides',
		body: html`<main id="main" class="wrap guide-list">
			<header>
				<h1>Page not found</h1>
				<p>
					The address is wrong, or the page has moved. Try the
					<a href="/guides.html">list of guides</a> or the <a href="/">home page</a>.
				</p>
			</header>
		</main>`
	});
}

/** Sends an address of the old site to where its page is now. The old site published every file of
 *  docs/, the notes for developers too, and release pages link to some of them. */
function moved(to: string): string {
	return html`<!doctype html>
		<html lang="en">
			<head>
				<meta charset="utf-8" />
				<title>This page has moved</title>
				<meta name="robots" content="noindex" />
				<meta http-equiv="refresh" content="0; url=${to}" />
			</head>
			<body>
				<p>This page has moved to <a href="${to}">${to}</a>.</p>
			</body>
		</html>`.text.replace(/^\t+/gm, '');
}

/** Pages that said to users what a guide says now. */
const NOW_IN: Record<string, string> = { linux: '/installing.html#linux' };

export function pages(words: Content, release: Release | null): [path: string, page: string][] {
	const list: [string, string][] = GUIDES.map((it) => [`${it.page}.html`, guide(words, it)]);

	list.push(
		['guides.html', guideList(words)],
		[
			'privacy.html',
			article(words, {
				page: 'privacy',
				search: 'Privacy policy',
				description:
					'What Live Translation & Subtitles keeps on your computer, what it sends to the service you choose, and what the developer never receives.',
				over: html`${NAME}`,
				steps: [['Home', '/']],
				current: 'privacy',
				source: read('privacy').replace(/^# .*$/m, '# Privacy policy')
			})
		],
		[
			'changelog.html',
			article(words, {
				page: 'changelog',
				search: 'What is new in each version',
				description:
					'Every version of Live Translation & Subtitles with its date, its files and what it brought, from offline Whisper captions to recordings and Zoom.',
				over: html`<a href="/#download">Download</a>`,
				steps: [['Home', '/']],
				current: 'guides',
				source: changelog(read('release-notes'), release)
			})
		],
		['404.html', missing(words)]
	);

	for (const file of readdirSync(DOCS, { recursive: true, encoding: 'utf8' })) {
		const path = file.replaceAll('\\', '/');
		const page = /^(.+)\.md$/.exec(path)?.[1];
		if (page && !PUBLISHED.has(page))
			list.push([`${page}.html`, moved(NOW_IN[page] ?? `${LINKS.blob}/docs/${path}`)]);
	}

	list.push(['sitemap.xml', sitemap()], ['robots.txt', ROBOTS], ['llms.txt', forModels(words)]);
	return list;
}

/** The site for a language model that answers questions about the app (https://llmstxt.org): what it
 *  is, and which page says what. */
function forModels(words: Content): string {
	const link = (title: string, path: string, about: string) =>
		`- [${title}](${ORIGIN}${path}): ${about}`;
	return [
		`# ${NAME}`,
		`> ${words.description}`,
		words.hero.lead,
		...GROUPS.map(({ title, guides }) =>
			[
				`## ${title}`,
				'',
				...guides.map(({ page, title, description }) => link(title, `/${page}.html`, description))
			].join('\n')
		),
		[
			'## About the app',
			'',
			link(
				'Engines and prices',
				'/#engines',
				'What each engine writes, costs and does with sound.'
			),
			link('Privacy policy', '/privacy.html', 'What is kept on the computer, and what is sent.'),
			link('What is new', '/changelog.html', 'Every version, with its date and what it brought.'),
			`- [Source code](${LINKS.repository}): under the MIT licence.`
		].join('\n')
	]
		.join('\n\n')
		.concat('\n');
}

function sitemap(): string {
	const url = (path: string, date: string | null, more = '') =>
		`\t<url><loc>${escape(ORIGIN + path)}</loc>${date ? `<lastmod>${date}</lastmod>` : ''}${more}</url>`;
	const alternates = LANGS.map(
		(lang) => `<xhtml:link rel="alternate" hreflang="${lang}" href="${ORIGIN}${homeOf(lang)}"/>`
	).join('');
	return [
		'<?xml version="1.0" encoding="UTF-8"?>',
		'<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">',
		...LANGS.map((lang) => url(homeOf(lang), null, alternates)),
		url('/guides.html', null),
		...GUIDES.map(({ page }) => url(`/${page}.html`, changed(page))),
		url('/changelog.html', changed('release-notes')),
		url('/privacy.html', changed('privacy')),
		'</urlset>',
		''
	].join('\n');
}

const ROBOTS = `User-agent: *
Allow: /

Sitemap: ${ORIGIN}/sitemap.xml
`;
