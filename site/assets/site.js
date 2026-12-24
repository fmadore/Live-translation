// @ts-check
// What the pages do beyond being read. Without this script they say the same: the buttons are in
// the order of the page, the captions stand still, a picture opens by itself, and the way back to
// the top is to scroll.

const root = document.documentElement;

// The visitor's system, whose download comes first. Phones have none of the three.
const { userAgent } = navigator;
if (/Mac OS X/.test(userAgent) && !/iPhone|iPad/.test(userAgent)) root.dataset.system = 'mac';
else if (/Linux|CrOS/.test(userAgent) && !/Android/.test(userAgent)) root.dataset.system = 'linux';
else root.dataset.system = 'windows';
for (const own of document.body.querySelectorAll(`[data-system='${root.dataset.system}']`))
	own.parentElement?.prepend(own);

captions(document.querySelector('.demo'));
pictures(document.querySelectorAll('a.picture'));
contents(document.querySelector('.toc'));
backToTop(document.querySelector('.to-top'));

/** Writes the captions over the slide a word at a time, as an engine sends them.
 *  @param {HTMLElement | null} demo */
function captions(demo) {
	if (!demo) return;
	const strip = /** @type {HTMLElement} */ (demo.querySelector('.strip'));
	const lines = [...strip.querySelectorAll('.said')];
	const controls = /** @type {HTMLElement} */ (demo.querySelector('.demo-controls'));
	const play = /** @type {HTMLButtonElement} */ (demo.querySelector('.demo-play'));
	/** @type {[string, string][]} */
	const sentences = JSON.parse(demo.dataset.captions ?? '[]');

	let sentence = 0;
	let word = Infinity;
	let running = false;
	/** @type {ReturnType<typeof setTimeout>} */
	let timer;

	const length = () => Math.max(...sentences[sentence].map((text) => text.split(' ').length));
	const draw = () => {
		lines.forEach((line, i) => {
			line.textContent = sentences[sentence][i].split(' ').slice(0, word).join(' ');
		});
		strip.classList.toggle('is-live', running && word < length());
	};
	const step = () => {
		if (word >= length()) {
			sentence = (sentence + 1) % sentences.length;
			word = 0;
		}
		word += 1;
		draw();
		timer = setTimeout(step, word >= length() ? 2600 : 170);
	};
	/** @param {boolean} on */
	const run = (on) => {
		running = on;
		clearTimeout(timer);
		play.textContent = (on ? play.dataset.pause : play.dataset.play) ?? '';
		if (!on) word = Infinity;
		draw();
		if (on) timer = setTimeout(step, 1200);
	};

	controls.hidden = false;
	const choices = controls.querySelectorAll('[data-show]');
	for (const choice of choices)
		choice.addEventListener('click', () => {
			strip.dataset.show = choice.getAttribute('data-show') ?? 'both';
			for (const other of choices) other.setAttribute('aria-pressed', String(other === choice));
		});
	play.addEventListener('click', () => run(!running));

	// Only while it is on the screen, and not for someone who asked for less motion.
	if (matchMedia('(prefers-reduced-motion: reduce)').matches) return run(false);
	let paused = false;
	play.addEventListener('click', () => (paused = !running));
	new IntersectionObserver(([{ isIntersecting }]) => {
		if (isIntersecting !== running && !paused) run(isIntersecting);
	}).observe(strip);
}

/** Opens a picture of a guide over the page, at its own size.
 *  @param {NodeListOf<HTMLAnchorElement>} links */
function pictures(links) {
	if (!links.length || !window.HTMLDialogElement) return;
	const viewer = document.createElement('dialog');
	viewer.className = 'viewer';
	const close = document.createElement('button');
	close.type = 'button';
	close.textContent = 'Close';
	const image = new Image();
	viewer.append(close, image);
	document.body.append(viewer);
	viewer.addEventListener('click', () => viewer.close());
	for (const link of links)
		link.addEventListener('click', (event) => {
			if (event.ctrlKey || event.metaKey || event.shiftKey) return;
			event.preventDefault();
			const shown = /** @type {HTMLImageElement} */ (link.querySelector('img'));
			image.src = shown.currentSrc;
			image.alt = shown.alt;
			viewer.setAttribute('aria-label', shown.alt);
			viewer.showModal();
		});
}

/** Marks the part of the page being read in the list beside it.
 *  @param {HTMLElement | null} list */
function contents(list) {
	if (!list) return;
	const links = [...list.querySelectorAll('a')];
	const headings = links.map((link) =>
		document.getElementById(decodeURIComponent(link.hash.slice(1)))
	);
	const mark = () => {
		let at = headings.findLastIndex((heading) => (heading?.getBoundingClientRect().top ?? 1) < 120);
		if (at < 0) at = 0;
		links.forEach((link, i) => {
			if (i === at) link.setAttribute('aria-current', 'true');
			else link.removeAttribute('aria-current');
		});
	};
	mark();
	addEventListener('scroll', () => requestAnimationFrame(mark), { passive: true });
}

/** Offers the way back to the top once that is more than a screen away.
 *  @param {HTMLElement | null} link */
function backToTop(link) {
	const bar = document.querySelector('.masthead');
	if (!link || !bar) return;
	link.hidden = false;
	new IntersectionObserver(
		(seen) => link.classList.toggle('is-shown', !seen[seen.length - 1].isIntersecting),
		{ rootMargin: '100% 0px 0px' }
	).observe(bar);
}
