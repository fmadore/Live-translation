// The home page, the same in each language: what differs is in content/.

import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { Provider } from '../src/lib/types';
import { homeOf, LANGS, LINKS, NAME, ORIGIN, type Lang } from './config';
import type { Content, Feature } from './content/en';
import { SHOWN, TALK } from './content/talk';
import { TRANSLATORS, day, type Facts, type Translator } from './facts';
import { GROUPS, type GroupId, type GuideId } from './guides';
import { html, raw, type Html } from './html';
import { imageSize } from './images';
import { ASSETS, asset, cardOf, document, PERSON, WEBSITE } from './layout';
import { inline } from './markdown';
import { isOut, type Kind, type Release } from './release';

type Chapter = Content['chapters'][number];
interface Context {
	lang: Lang;
	words: Content;
	facts: Facts;
	release: Release | null;
	/** Markdown of the content, whose links to the guides say when those are in another language. */
	text: (markdown: string) => Html;
}

/** Pictures of these parts of the window are as wide as a column of the page, and are shown at
 *  their own size beside the text. */
const NARROW = ['engines', 'recording', 'running'];

/** A part of the app's window, in the page's language and in the visitor's theme. A phone gets a
 *  picture of its own where there is one. */
function picture({ lang }: Context, name: string, alt: string, lazy = true): Html {
	const file = (variant: string, theme: string) => `app/${lang}/${name}${variant}-${theme}.webp`;
	const size = (variant: string) => imageSize(readFileSync(join(ASSETS, file(variant, 'light'))));
	const source = (variant: string, theme: string, media: string) => {
		const { width, height } = size(variant);
		return html`<source
			srcset="${asset(file(variant, theme))}"
			media="${media}"
			width="${width}"
			height="${height}"
		/>`;
	};
	const { width, height } = size('');
	const dark = '(prefers-color-scheme: dark)';
	const phone = '(max-width: 599px)';
	return html`<picture class="shot">
		${
			existsSync(join(ASSETS, file('-phone', 'light'))) && [
				source('-phone', 'dark', `${phone} and ${dark}`),
				source('-phone', 'light', phone)
			]
		}
		${source('', 'dark', dark)}
		<img
			src="${asset(file('', 'light'))}"
			alt="${alt}"
			width="${width}"
			height="${height}"
			${lazy && html`loading="lazy"`}
		/>
	</picture>`;
}

function features({ words, release, text }: Context, list: Feature[]): Html {
	/** What stands beside something that the version to download does not have yet. */
	const coming = (since?: string) =>
		since && !isOut(since, release) && html` <small>${words.comingWith(since)}</small>`;
	return html`<ul class="features">
		${list.map(
			({ name, text: body, since, later }) =>
				html`<li>
					<h3>${name}${coming(since)}</h3>
					<p>${text(body)}${later && html` ${text(later.text)}${coming(later.since)}`}</p>
				</li>`
		)}
	</ul>`;
}

/** The buttons that lead to the app. Each system has its own; the script puts the visitor's
 *  first and gives it the colour, and without it Windows has both. */
function getButtons({ words }: Context): Html {
	const { stores } = words.hero;
	return html`<p class="get">
		<a class="button" data-system="windows" href="${LINKS.microsoft}" target="_blank" rel="noopener"
			>${stores.windows}</a
		>
		<a class="button" data-system="mac" href="${LINKS.apple}" target="_blank" rel="noopener"
			>${stores.mac}</a
		>
		<a class="button" data-system="linux" href="#linux">${stores.linux}</a>
	</p>`;
}

const PLOTS = raw(readFileSync(join(process.cwd(), 'site', 'content', 'plots.svg'), 'utf8'));

/** A slide and the captions over it, as the overlay sets them. The first sentence is in the page;
 *  the script writes them word by word and turns the buttons on. */
function demo({ lang, words }: Context): Html {
	const { demo } = words.hero;
	const { spoken, captions: shown } = SHOWN[lang];
	const slide = TALK[spoken];
	const sentences = TALK[lang].captions.map((_, i) => shown.map((it) => TALK[it].captions[i]));
	return html`<div class="demo" data-captions="${JSON.stringify(sentences)}">
		<figure>
			<div class="slide" aria-hidden="true">
				<div class="slide-text" lang="${spoken}">
					<strong>${slide.title}</strong>
					<span>${slide.subtitle}</span>
				</div>
				${PLOTS}
			</div>
			<div class="strip" data-show="both">
				${shown.map(
					(it, i) =>
						html`<p lang="${it}">
							<b>${it.toUpperCase()}</b><span class="said">${sentences[0][i]}</span>
						</p>`
				)}
			</div>
			<figcaption>${demo.label}</figcaption>
		</figure>
		<div class="demo-controls" hidden>
			<span id="demo-choose">${demo.choose}</span>
			<div role="group" aria-labelledby="demo-choose">
				<button type="button" data-show="first" aria-pressed="false">${demo.first}</button>
				<button type="button" data-show="second" aria-pressed="false">${demo.second}</button>
				<button type="button" data-show="both" aria-pressed="true">${demo.both}</button>
			</div>
			<button type="button" class="demo-play" data-pause="${demo.pause}" data-play="${demo.play}">
				${demo.pause}
			</button>
		</div>
	</div>`;
}

function chapter(
	context: Context,
	{ id, title, lead, picture: shot, more, ...rest }: Chapter
): Html {
	const { text } = context;
	const narrow = NARROW.includes(shot.name);
	return html`<section
		class="chapter ${narrow ? 'beside' : 'above'}"
		id="${id}"
		aria-labelledby="${id}-title"
	>
		<div class="chapter-head">
			<h2 id="${id}-title">${title}</h2>
			<p class="lead">${text(lead)}</p>
		</div>
		${picture(context, shot.name, shot.alt)}
		<div class="chapter-body">
			${features(context, rest.features)}
			<p class="more">${text(more)}</p>
			${'table' in rest && rest.table && languageTable(context, rest.table)}
		</div>
	</section>`;
}

function languageTable(
	{ facts, words }: Context,
	table: { summary: string; language: string; yes: string; no: string }
): Html {
	const name = (id: Translator) =>
		words.engines.cloud[id].name.replace(/^Google | LiveTranslate$/, '');
	// The id is inside, so that a link to it opens the list.
	return html`<details class="all-languages">
		<summary>${table.summary}</summary>
		<div class="scroll" id="languages" tabindex="0">
			<table>
				<thead>
					<tr>
						<th scope="col">${table.language}</th>
						${TRANSLATORS.map((id) => html`<th scope="col">${name(id)}</th>`)}
					</tr>
				</thead>
				<tbody>
					${facts.languages.map(
						({ name, engines }) =>
							html`<tr>
								<th scope="row">${name}</th>
								${TRANSLATORS.map((id) =>
									engines.includes(id)
										? html`<td class="yes"><span class="sr-only">${table.yes}</span></td>`
										: html`<td><span class="sr-only">${table.no}</span></td>`
								)}
							</tr>`
					)}
				</tbody>
			</table>
		</div>
	</details>`;
}

function engines({ words, facts, text }: Context): Html {
	const { engines: say } = words;
	const cost = (id: Provider, label: string) =>
		html`<span class="cost"><b>${facts.rate(id)}</b> ${label}</span>`;
	const cloud = (
		id: keyof typeof say.cloud,
		costs: [Provider, string][],
		experimental = false
	) => html`<tr${experimental && html` class="experimental"`}>
		<th scope="row">
			${say.cloud[id].name}
			<a href="${facts.keyUrl(id)}" target="_blank" rel="noopener">${say.key}</a>
		</th>
		<td data-label="${say.head.does}">
			${say.cloud[id].does}
			${costs
				.filter(([provider]) => provider !== 'deepl')
				.map(([provider]) => html`<code>${facts.model(provider)}</code>`)}
		</td>
		<td data-label="${say.head.cost}">${costs.map(([provider, label]) => cost(provider, label))}</td>
		<td data-label="${say.head.sound}">${text(say.cloud[id].sound)}</td>
	</tr>`;
	return html`<section class="chapter plain" id="engines" aria-labelledby="engines-title">
		<div class="chapter-head">
			<h2 id="engines-title">${say.title}</h2>
			<p class="lead">${text(say.lead)}</p>
		</div>
		<dl class="choices">
			${say.choices.map(
				([need, engine]) =>
					html`<div>
						<dt>${need}</dt>
						<dd>${engine}</dd>
					</div>`
			)}
		</dl>
		<table class="engines">
			<caption>
				${say.caption}
			</caption>
			<thead>
				<tr>
					<th scope="col">${say.head.engine}</th>
					<th scope="col">${say.head.does}</th>
					<th scope="col">${say.head.cost}</th>
					<th scope="col">${say.head.sound}</th>
				</tr>
			</thead>
			<tbody>
				<tr>
					<th scope="row">${say.local.name}</th>
					<td data-label="${say.head.does}">${say.local.does}</td>
					<td data-label="${say.head.cost}">
						<span class="cost"><b>${say.free}</b></span>
					</td>
					<td data-label="${say.head.sound}">${say.local.sound}</td>
				</tr>
				${cloud('gemini', [
					['gemini', say.translation],
					['gemini-transcribe', say.subtitles]
				])}
				${cloud('openai', [
					['openai', say.translation],
					['openai-transcribe', say.subtitles]
				])}
				${cloud('deepl', [['deepl', say.translation]])}
				${cloud('qwen', [['qwen', say.translation]])}
				${cloud('mistral', [['mistral', say.subtitles]])}
			</tbody>
		</table>
		<div class="fine">
			<p>${text(say.sources)}</p>
			<p class="more">${text(say.more)}</p>
		</div>
	</section>`;
}

function guides({ lang, words }: Context): Html {
	const { guides: say } = words;
	const english = lang !== 'en' && html` hreflang="en"`;
	const group = (id: GroupId, title: string) => (say.groups ? say.groups[id] : title);
	const guide = (id: GuideId, title: string) => (say.titles ? say.titles[id] : title);
	return html`<section class="chapter plain" id="guides" aria-labelledby="guides-title">
		<div class="chapter-head">
			<h2 id="guides-title">${say.title}</h2>
			<p class="lead">${say.lead}</p>
		</div>
		<div class="guide-groups">
			${GROUPS.map(
				({ id, title, guides: list }) =>
					html`<div>
						<h3>${group(id, title)}</h3>
						<ul>
							${list.map(
								({ page, title }) =>
									html`<li><a href="/${page}.html" ${english}>${guide(page, title)}</a></li>`
							)}
						</ul>
					</div>`
			)}
		</div>
		<p class="more"><a href="/guides.html" ${english}>${say.all}</a></p>
	</section>`;
}

function download(context: Context): Html {
	const { lang, words, release, text } = context;
	const { download: say } = words;
	const size = (bytes: number) =>
		`${Math.round(bytes / 1_000_000)}\u00a0${lang === 'fr' ? 'Mo' : 'MB'}`;
	/** Straight to the file, or to the page of the latest release where GitHub was not asked. */
	const file = (kind: Kind, label: string) => {
		const found = release?.files[kind];
		return html`<a
			href="${found?.url ?? LINKS.latest}"
			${!found && html` target="_blank" rel="noopener"`}
			>${label}${found && html` <small>${size(found.bytes)}</small>`}</a
		>`;
	};
	const store = (href: string, label: string) =>
		html`<a class="button" href="${href}" target="_blank" rel="noopener">${label}</a>`;
	const system = (
		id: 'windows' | 'mac' | 'linux',
		{ name, needs, notes }: { name: string; needs: string; notes: string[] },
		links: Html
	) =>
		html`<div class="system" id="${id}" data-system="${id}">
			<h3>${name}</h3>
			<p class="needs">${needs}</p>
			${links}
			<ul>
				${notes.map((note) => html`<li>${text(note)}</li>`)}
			</ul>
		</div>`;
	return html`<section class="chapter plain" id="download" aria-labelledby="download-title">
		<div class="chapter-head">
			<h2 id="download-title">${say.title}</h2>
			${release && html`<p class="lead">${text(say.version(release.version, day(release.date, lang)))}</p>`}
		</div>
		<div class="systems">
			${system(
				'windows',
				say.windows,
				html`<p class="files">
					${store(LINKS.microsoft, say.windows.store)} ${file('exe', say.windows.file)}
				</p>`
			)}
			${system(
				'mac',
				say.mac,
				html`<p class="files">${store(LINKS.apple, say.mac.store)} ${file('dmg', say.mac.file)}</p>`
			)}
			${system(
				'linux',
				say.linux,
				html`<p class="files">
					${file('deb', '.deb')} ${file('rpm', '.rpm')} ${file('appimage', 'AppImage')}
				</p>`
			)}
		</div>
		<div class="fine">
			<p>${text(say.stores)}</p>
			<p class="more">${text(say.help)}</p>
		</div>
	</section>`;
}

/** The app, for search engines: only what the page says too. */
function application({ lang, words, release }: Context): object {
	return {
		'@type': 'SoftwareApplication',
		'@id': `${ORIGIN}/#app`,
		name: NAME,
		url: ORIGIN + homeOf(lang),
		description: words.description,
		applicationCategory: 'MultimediaApplication',
		operatingSystem: 'Windows 11, macOS 15, Linux',
		...(release && { softwareVersion: release.version, dateModified: release.date }),
		featureList: words.chapters.map(({ title }) => title),
		screenshot: ['setup', 'languages', 'transcript'].map(
			(name) => `${ORIGIN}/assets/app/${lang}/${name}-light.webp`
		),
		image: cardOf(lang),
		installUrl: [LINKS.microsoft, LINKS.apple].map((url) => url.split('?')[0]),
		downloadUrl: LINKS.latest,
		softwareHelp: `${ORIGIN}/guides.html`,
		license: 'https://opensource.org/license/mit',
		isAccessibleForFree: true,
		offers: { '@type': 'Offer', price: 0, priceCurrency: 'USD' },
		author: { '@id': PERSON['@id'] },
		inLanguage: LANGS
	};
}

export function home(lang: Lang, words: Content, facts: Facts, release: Release | null): string {
	const guideLink = lang === 'en' ? '' : ' hreflang="en"';
	const context: Context = {
		lang,
		words,
		facts,
		release,
		text: (markdown) => inline(markdown, guideLink)
	};
	const { hero, overview, privacy, questions } = words;

	return document({
		lang,
		path: homeOf(lang),
		title: words.title,
		description: words.description,
		card: words.card,
		type: 'website',
		translations: LANGS,
		style: 'home.css',
		words,
		structured: [
			{
				'@type': 'WebSite',
				...WEBSITE,
				url: `${ORIGIN}/`,
				name: NAME,
				inLanguage: LANGS,
				publisher: { '@id': PERSON['@id'] }
			},
			PERSON,
			application(context)
		],
		body: html`<main id="main">
			<div class="hero">
				<div class="wrap">
					<div class="hero-text">
						<h1>${hero.title}</h1>
						<p class="lead">${hero.lead}</p>
						${getButtons(context)}
						<p class="facts">${hero.facts}</p>
					</div>
					${demo(context)}
				</div>
			</div>
			<div class="wrap">
				<section class="chapter above" id="features" aria-labelledby="features-title">
					<div class="chapter-head across">
						<h2 id="features-title">${overview.title}</h2>
						<p class="lead">${overview.lead}</p>
					</div>
					${picture(context, 'setup', overview.picture, false)}
					<div class="chapter-body">
						<ol class="features steps">
							${overview.steps.map(
								({ name, text }) =>
									html`<li>
										<h3>${name}</h3>
										<p>${text}</p>
									</li>`
							)}
						</ol>
						<p class="more">${context.text(overview.after)}</p>
					</div>
				</section>
				${words.chapters.map((part) => chapter(context, part))} ${engines(context)}
				<section class="chapter plain" id="privacy" aria-labelledby="privacy-title">
					<div class="chapter-head">
						<h2 id="privacy-title">${privacy.title}</h2>
						<p class="lead">${privacy.lead}</p>
					</div>
					<div class="chapter-body">
						${features(context, privacy.points)}
						<p class="more">${context.text(privacy.more)}</p>
					</div>
				</section>
				<section class="chapter plain" aria-labelledby="questions-title">
					<div class="chapter-head">
						<h2 id="questions-title">${questions.title}</h2>
					</div>
					<div class="chapter-body">${features(context, questions.list)}</div>
				</section>
				${guides(context)}
			</div>
			<div class="night">
				<div class="wrap">${download(context)}</div>
			</div>
		</main>`
	});
}
