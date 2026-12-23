// Links to headings, the sticky page bar and the table of contents, on the home page and on every
// page docs/_layouts/default.html renders. Without script the pages read the same, with no #
// links, no "On this page" list and the page title alone in the bar.

// What this script says, in the language of the page: the guides are in English, the home page in
// three languages.
const WORDS = {
	en: {
		copied: 'Link copied',
		linkTo: (heading) => `Link to “${heading}”`,
		preview: 'Screenshot preview',
		openImage: 'Open full image',
		close: 'Close screenshot',
		previous: 'Previous screenshot',
		next: 'Next screenshot'
	},
	fr: {
		copied: 'Lien copié',
		linkTo: (heading) => `Lien vers «\u00a0${heading}\u00a0»`,
		preview: 'Aperçu de la capture d’écran',
		openImage: 'Ouvrir l’image entière',
		close: 'Fermer la capture d’écran',
		previous: 'Capture d’écran précédente',
		next: 'Capture d’écran suivante'
	},
	de: {
		copied: 'Link kopiert',
		linkTo: (heading) => `Link zu „${heading}“`,
		preview: 'Vorschau des Bildschirmfotos',
		openImage: 'Ganzes Bild öffnen',
		close: 'Bildschirmfoto schließen',
		previous: 'Vorheriges Bildschirmfoto',
		next: 'Nächstes Bildschirmfoto'
	}
};
const words = WORDS[document.documentElement.lang] ?? WORDS.en;

(() => {
	const root = document.documentElement;
	const masthead = document.querySelector('.sticky-top');
	const main = document.querySelector('main');
	if (!main) return;

	// How far the sticky header reaches down the window, so a heading reached by its link is not
	// hidden under it (the CSS reads --sticky in scroll-margin-top).
	const measure = () => {
		if (masthead) root.style.setProperty('--sticky', `${masthead.offsetHeight}px`);
	};
	measure();
	window.addEventListener('resize', measure);

	const toast = document.createElement('div');
	toast.className = 'toast';
	toast.setAttribute('role', 'status');
	document.body.append(toast);
	let toastTimer;
	const announce = (text) => {
		toast.textContent = text;
		toast.classList.add('is-shown');
		clearTimeout(toastTimer);
		toastTimer = setTimeout(() => toast.classList.remove('is-shown'), 1800);
	};

	const addressOf = (id) => {
		const url = new URL(window.location.href);
		url.hash = id;
		return url.href;
	};
	const copy = async (id) => {
		try {
			await navigator.clipboard.writeText(addressOf(id));
			announce(words.copied);
		} catch {
			// The address bar already shows the link: copying is a convenience.
		}
	};

	// The home page labels each section with its heading; its link is the section's own id
	// (#engines rather than #engines-title), the one the navigation uses.
	const targetOf = (heading) => {
		const section = heading.closest('section[id]');
		if (section && section.getAttribute('aria-labelledby') === heading.id) return section.id;
		return heading.id;
	};

	const headings = [...main.querySelectorAll('h2[id], h3[id], h4[id]')].filter(
		(heading) => !heading.closest('.toc, .more, .card, .sources, .steps')
	);
	for (const heading of headings) {
		const id = targetOf(heading);
		const anchor = document.createElement('a');
		anchor.className = 'anchor';
		anchor.href = `#${id}`;
		anchor.textContent = '#';
		anchor.setAttribute('aria-label', words.linkTo(heading.textContent.trim()));
		anchor.addEventListener('click', () => copy(id));
		heading.append(anchor);
	}

	// Guide pages: the bar under the masthead names the section being read, and the table of
	// contents lists the page's sections.
	const prose = main.querySelector('.prose');
	if (!prose) return;
	const sections = headings.filter((h) => h.tagName === 'H2' || h.tagName === 'H3');
	const label = (heading) =>
		[...heading.childNodes]
			.filter((node) => !(node instanceof Element && node.classList.contains('anchor')))
			.map((node) => node.textContent)
			.join('')
			.trim();

	const toc = document.querySelector('.toc');
	const tocLinks = new Map();
	if (toc && sections.length > 1) {
		const list = document.createElement('ol');
		let sub = null;
		for (const heading of sections) {
			const item = document.createElement('li');
			const link = document.createElement('a');
			link.href = `#${heading.id}`;
			link.textContent = label(heading);
			item.append(link);
			tocLinks.set(heading, link);
			if (heading.tagName === 'H2' || !list.lastElementChild) {
				list.append(item);
				sub = null;
			} else {
				if (!sub) {
					sub = document.createElement('ol');
					list.lastElementChild.append(sub);
				}
				sub.append(item);
			}
		}
		toc.append(list);
		toc.hidden = false;
		const wide = window.matchMedia('(min-width: 1040px)');
		const openWhenWide = () => {
			toc.open = wide.matches;
		};
		openWhenWide();
		wide.addEventListener('change', openWhenWide);
		toc.querySelector('summary').addEventListener('click', (event) => {
			if (wide.matches) event.preventDefault();
		});
		toc.addEventListener('click', (event) => {
			if (event.target instanceof HTMLAnchorElement && !wide.matches) toc.open = false;
		});
	}

	const sectionLink = document.querySelector('.pagebar-section');
	const separator = document.querySelector('.pagebar-sep');
	const copyButton = document.querySelector('.pagebar .copy');
	let current = null;

	const update = () => {
		const line = (masthead ? masthead.offsetHeight : 0) + 24;
		let found = null;
		for (const heading of sections) {
			if (heading.getBoundingClientRect().top - line > 0) break;
			found = heading;
		}
		if (found === current) return;
		current = found;
		for (const [heading, link] of tocLinks) {
			if (heading === found) link.setAttribute('aria-current', 'location');
			else link.removeAttribute('aria-current');
		}
		if (sectionLink && separator) {
			if (found) {
				sectionLink.textContent = label(found);
				sectionLink.href = `#${found.id}`;
			}
			sectionLink.hidden = !found;
			separator.hidden = !found;
		}
	};
	let queued = false;
	window.addEventListener(
		'scroll',
		() => {
			if (queued) return;
			queued = true;
			requestAnimationFrame(() => {
				queued = false;
				update();
			});
		},
		{ passive: true }
	);
	update();

	if (copyButton) {
		copyButton.hidden = false;
		copyButton.addEventListener('click', () => copy(current ? current.id : ''));
	}
})();

// Download buttons: each names the end of a release file (`_aarch64.dmg`), and once the latest
// release is known its link becomes that file's own address, so a click downloads the disk image
// or package instead of opening the release page. Without script, or if GitHub does not answer,
// the link stays on the latest release's page.
(() => {
	const links = document.querySelectorAll('a[data-asset]');
	if (links.length === 0) return;
	fetch('https://api.github.com/repos/fmadore/Live-translation/releases/latest', {
		headers: { Accept: 'application/vnd.github+json' }
	})
		.then((response) => (response.ok ? response.json() : null))
		.then((release) => {
			const assets = release && Array.isArray(release.assets) ? release.assets : [];
			for (const link of links) {
				const asset = assets.find((a) => a.name.endsWith(link.dataset.asset));
				if (asset) link.href = asset.browser_download_url;
			}
		})
		.catch(() => {
			// The release page is still a step away from the file.
		});
})();

// Screenshot lightbox: opens tour screenshots (`a.shot`) and guide images (`.prose img`) inside a
// native <dialog> with a Close (×) button, Escape key, backdrop click and keyboard navigation so
// visitors never have to use the browser Back button after viewing a screenshot. Without script,
// links still open the image directly.
(() => {
	const tourLinks = [...document.querySelectorAll('.steps a.shot')];
	const guideImages = [...document.querySelectorAll('.prose img')].filter(
		(img) => !img.closest('a')
	);
	if (tourLinks.length === 0 && guideImages.length === 0) return;

	const dialog = document.createElement('dialog');
	dialog.className = 'lightbox';
	dialog.setAttribute('aria-label', words.preview);

	const bar = document.createElement('div');
	bar.className = 'lightbox-bar';

	const count = document.createElement('span');
	count.className = 'lightbox-count';

	const actions = document.createElement('div');
	actions.className = 'lightbox-actions';

	const svgIcon = (paths, size = 20) => {
		const ns = 'http://www.w3.org/2000/svg';
		const svg = document.createElementNS(ns, 'svg');
		svg.setAttribute('viewBox', '0 0 24 24');
		svg.setAttribute('width', String(size));
		svg.setAttribute('height', String(size));
		svg.setAttribute('fill', 'none');
		svg.setAttribute('stroke', 'currentColor');
		svg.setAttribute('stroke-width', '2');
		svg.setAttribute('stroke-linecap', 'round');
		svg.setAttribute('stroke-linejoin', 'round');
		svg.setAttribute('aria-hidden', 'true');
		for (const d of paths) {
			const path = document.createElementNS(ns, 'path');
			path.setAttribute('d', d);
			svg.append(path);
		}
		return svg;
	};

	const openLink = document.createElement('a');
	openLink.className = 'lightbox-open';
	openLink.target = '_blank';
	openLink.rel = 'noopener noreferrer';
	openLink.append(
		document.createTextNode(words.openImage),
		svgIcon(
			['M15 3h6v6', 'M10 14 21 3', 'M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6'],
			15
		)
	);

	const closeBtn = document.createElement('button');
	closeBtn.type = 'button';
	closeBtn.className = 'lightbox-btn lightbox-close';
	closeBtn.setAttribute('aria-label', words.close);
	closeBtn.append(svgIcon(['M18 6 6 18', 'M6 6 18 18'], 20));

	actions.append(openLink, closeBtn);
	bar.append(count, actions);

	const stage = document.createElement('div');
	stage.className = 'lightbox-stage';

	const prevBtn = document.createElement('button');
	prevBtn.type = 'button';
	prevBtn.className = 'lightbox-btn lightbox-nav lightbox-prev';
	prevBtn.setAttribute('aria-label', words.previous);
	prevBtn.append(svgIcon(['M15 18l-6-6 6-6'], 22));

	const preview = document.createElement('img');
	preview.alt = '';

	const nextBtn = document.createElement('button');
	nextBtn.type = 'button';
	nextBtn.className = 'lightbox-btn lightbox-nav lightbox-next';
	nextBtn.setAttribute('aria-label', words.next);
	nextBtn.append(svgIcon(['M9 18l6-6-6-6'], 22));

	stage.append(prevBtn, preview, nextBtn);

	const caption = document.createElement('p');
	caption.className = 'lightbox-caption';

	dialog.append(bar, stage, caption);
	document.body.append(dialog);

	let items = [];
	let index = 0;
	let returnFocus = null;

	const render = () => {
		const item = items[index];
		if (!item) return;
		preview.src = item.src;
		preview.alt = item.alt;
		openLink.href = item.src;
		caption.textContent = item.caption;
		const multiple = items.length > 1;
		count.textContent = multiple ? `${index + 1} / ${items.length}` : '';
		prevBtn.hidden = !multiple;
		nextBtn.hidden = !multiple;
	};

	const open = (gallery, startIndex, trigger) => {
		items = gallery;
		index = startIndex;
		returnFocus = trigger;
		render();
		if (!dialog.open) dialog.showModal();
		closeBtn.focus();
	};

	const step = (delta) => {
		if (items.length < 2) return;
		index = (index + delta + items.length) % items.length;
		render();
	};

	closeBtn.addEventListener('click', () => dialog.close());
	prevBtn.addEventListener('click', () => step(-1));
	nextBtn.addEventListener('click', () => step(1));

	// Clicking the dark backdrop or empty space around the image closes the lightbox.
	dialog.addEventListener('click', (event) => {
		if (event.target === dialog || event.target === stage) dialog.close();
	});

	dialog.addEventListener('keydown', (event) => {
		if (event.key === 'ArrowLeft') {
			event.preventDefault();
			step(-1);
		} else if (event.key === 'ArrowRight') {
			event.preventDefault();
			step(1);
		}
	});

	dialog.addEventListener('close', () => {
		if (returnFocus instanceof HTMLElement) returnFocus.focus();
		returnFocus = null;
	});

	// Home page tour: collect only the currently visible OS set (Windows or macOS).
	const visibleTourItems = () =>
		tourLinks
			.filter((link) => link.offsetParent !== null)
			.map((link) => {
				const img = link.querySelector('img');
				const heading = link.closest('li')?.querySelector('h3')?.textContent?.trim() ?? '';
				const alt = img?.alt ?? '';
				return {
					link,
					src: link.getAttribute('href') || img?.currentSrc || img?.src || '',
					alt,
					caption: heading && alt ? `${heading} — ${alt}` : alt || heading
				};
			});

	for (const link of tourLinks) {
		link.addEventListener('click', (event) => {
			if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) {
				return;
			}
			const gallery = visibleTourItems();
			const start = gallery.findIndex((item) => item.link === link);
			if (start === -1) return;
			event.preventDefault();
			open(gallery, start, link);
		});
	}

	// Guide pages: allow clicking or pressing Enter/Space on any standalone guide screenshot.
	const guideItems = guideImages.map((img) => ({
		img,
		src: img.currentSrc || img.src,
		alt: img.alt || '',
		caption: img.alt || ''
	}));

	for (let i = 0; i < guideImages.length; i++) {
		const img = guideImages[i];
		img.classList.add('is-zoomable');
		img.tabIndex = 0;
		img.setAttribute('role', 'button');
		img.setAttribute(
			'aria-label',
			img.alt ? `Enlarge screenshot: ${img.alt}` : 'Enlarge screenshot'
		);
		const launch = () => open(guideItems, i, img);
		img.addEventListener('click', launch);
		img.addEventListener('keydown', (event) => {
			if (event.key === 'Enter' || event.key === ' ') {
				event.preventDefault();
				launch();
			}
		});
	}
})();

// External links: open links to other sites in a new tab so readers stay on the guide or home
// page. Direct package downloads (`a[data-asset]`) keep their normal behaviour.
(() => {
	const here = window.location.origin;
	for (const link of document.querySelectorAll('a[href]')) {
		if (link.hasAttribute('data-asset') || link.hasAttribute('target')) continue;
		const href = link.getAttribute('href') || '';
		if (!/^https?:\/\//i.test(href)) continue;
		try {
			if (new URL(href).origin === here) continue;
		} catch {
			continue;
		}
		link.target = '_blank';
		const rel = new Set((link.getAttribute('rel') || '').split(/\s+/).filter(Boolean));
		rel.add('noopener');
		rel.add('noreferrer');
		link.setAttribute('rel', [...rel].join(' '));
	}
})();
