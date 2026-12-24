<script lang="ts">
	import { onMount } from 'svelte';
	import OverlayCaptionLine from './OverlayCaptionLine.svelte';
	import OverlayMoveChrome from './OverlayMoveChrome.svelte';
	import OverlayNotice from './OverlayNotice.svelte';
	import { normalizeNotice } from '#lib/overlayNotice.js';
	import { createOverlayCaptions } from './overlayCaptions.svelte';
	import { createOverlayPlacement, overlayKeyCommand } from './overlayPlacement.svelte';
	import { previewContent } from './overlayFixtures';
	import {
		clampOverlayFont,
		fromOverlayConfig,
		loadAppearance,
		SHOW_ORIGINAL_KEY,
		type Appearance
	} from '#lib/appearance.js';
	import { loadFillerWords, normalizeFillerWords } from '#lib/cleanSpeech.js';
	import {
		bottomCaptionHeight,
		fitRows,
		ORIGINAL_GAP,
		ORIGINAL_SCALE,
		originalHeight
	} from '#lib/captionLayout.js';
	import { readFlag } from '#lib/persisted.js';
	import { captionCssVars } from '#lib/captionColour.js';
	import { captionFaceStack, loadCaptionFont } from '#lib/captionFont.js';
	import { isLocale, locale, t } from '#lib/i18n/index.js';
	import { isTargetLanguage } from '#lib/languages.js';
	import { api, on, isTauri } from '#lib/tauri.js';
	import { listenAll } from '#lib/coreEvents.js';
	import {
		LANES,
		trackOf,
		type OverlayConfig,
		type Lane,
		type OverlayFit,
		type Origin,
		type TargetLanguage
	} from '#lib/types.js';

	// The initial appearance comes from the shared localStorage keys (same origin as the
	// operator), then the operator pushes live updates via the overlay-config event.
	const initial = loadAppearance();
	const captions = createOverlayCaptions({
		layout: initial.layout,
		hideFillers: initial.cleanSpeech,
		fillerWords: loadFillerWords(),
		hold: initial.hold,
		pace: initial.pace,
		width: initial.width,
		showOriginal: readFlag(SHOW_ORIGINAL_KEY)
	});
	/** The second overlay, on another display: the same page, opened by the core at this address
	 *  (`placement/second.rs`). */
	const second = new URLSearchParams(window.location.search).has('second');
	const placement = createOverlayPlacement(api, second);

	// The whole appearance as one value, replaced by each push. The reading settings in it are
	// handed on to `captions`, which needs them to lay its lines out.
	let appearance = $state.raw<Appearance>(initial);
	const fontSize = $derived(appearance.fontSize);
	const captionFace = $derived(appearance.face);
	let fontsLoaded = $state(0);

	// The ink and the scrim behind it. The overlay keeps the operator's three plain values and
	// derives its own steps from them, rather than being handed a finished stylesheet — so the
	// contrast readout on the control panel and the pixels here come out of one function.
	const paletteVars = $derived(
		Object.entries(captionCssVars(appearance.palette))
			.map(([name, value]) => `${name}: ${value}`)
			.join('; ')
	);

	// The language of the caption text, which is not this window's interface language: the
	// move-mode chrome and the origin labels follow the operator's locale, the captions do
	// not. Only the operator window can work it out, so it is pushed. Undefined means unknown
	// — before the first push, and while a subtitle engine is detecting the spoken language.
	let trackLanguages = $state<OverlayConfig['trackLanguages']>();
	let captionLanguage = $state<TargetLanguage | undefined>(undefined);
	/** Lane 1's language, when the session captions in a second one. */
	let secondCaptionLanguage = $state<TargetLanguage | undefined>(undefined);
	/** The operator's notice for a break, shown instead of the captions while it is set. */
	let notice = $state('');

	// Words, not emoji or colour: at projector distance a two-letter cue is unreadable.
	const originLabel = $derived<Record<Origin, string>>($t.overlay.origin);

	// Live window size, for the move-mode readout and the row heights. The overlay window *is*
	// the caption region, so its own viewport is the number that matters.
	let winW = $state(0);
	let winH = $state(0);

	const lines = $derived(captions.lines);
	const layout = $derived(captions.layout);
	// The rows by speaker: someone captioned in two languages is one group of two rows, under
	// one name. `lines` keeps each source's rows together already (`TRACK_ORDER`).
	const speakers = $derived(
		[...new Set(lines.map((line) => line.origin))].map((origin) => ({
			origin,
			lines: lines.filter((line) => line.origin === origin)
		}))
	);
	// A single speaker needs no name — it is unambiguous, and the name would only steal width
	// from the caption.
	const showSpeakers = $derived(speakers.length > 1);
	// With two caption languages each row says which one it is, as a code: at projector distance
	// a language's name would crowd the caption. A row on its own needs neither, nor do rows in
	// the one language this display shows.
	const showCodes = $derived(
		captions.only === undefined && lines.length > 1 && lines.some((line) => line.lane === 1)
	);
	function rowLanguage(line: { origin: Origin; lane: Lane; detectedLanguage?: string }) {
		const override = trackLanguages?.[trackOf(line.origin, line.lane)];
		// `null`: the engine writes the language it hears, which only the line can say.
		if (override !== undefined)
			return (isTargetLanguage(override) ? override : undefined) ?? line.detectedLanguage;
		return (line.lane === 1 ? secondCaptionLanguage : captionLanguage) ?? line.detectedLanguage;
	}
	const sidePadding = $derived(
		layout !== 'compact' ? Math.min(32, Math.max(12, winW * 0.025)) : winW * 0.065
	);
	const topPadding = $derived(layout !== 'compact' ? 16 : winH * 0.09);
	const bottomPadding = $derived(layout !== 'compact' ? 16 : winH * 0.06);
	const showsOriginal = $derived(lines.some((line) => line.original));
	// How the rows share the window: at the operator's size when they can, and otherwise closed
	// up, then without the original, then smaller — down to a hard floor, so every row shows its
	// caption. The window keeps its size; Snap to bottom gives the operator's size its room back.
	const rowFit = $derived(
		fitRows(
			fontSize,
			winH - topPadding - bottomPadding,
			lines.length,
			showsOriginal,
			speakers.length
		)
	);
	const rowHeight = $derived(rowFit.rowHeight);
	const rowFont = $derived(rowFit.font);
	// The original takes two of its smaller lines when the row has room for them beside two
	// caption lines, and one otherwise: it is there to follow along, not to be read in full.
	const originalRows = $derived(rowHeight >= 4.5 * rowFont ? 2 : 1);
	const originalRegion = $derived(originalHeight(rowFont, originalRows));
	// A notice is one row: as large as a single caption would be in this strip, and the strip's
	// whole height to fit itself into.
	const noticeHeight = $derived(Math.max(0, winH - topPadding - bottomPadding));
	const noticeFont = $derived(fitRows(fontSize, noticeHeight, 1).font);

	onMount(() => {
		const measure = () => {
			winW = Math.round(window.innerWidth);
			winH = Math.round(window.innerHeight);
		};
		measure();
		let mounted = true;
		window.addEventListener('resize', measure);
		const cleanup = () => {
			mounted = false;
			window.removeEventListener('resize', measure);
			captions.dispose();
		};

		if (!isTauri()) {
			// A browser preview has no core: show labelled demo content instead.
			const params = new URLSearchParams(window.location.search);
			const preview = previewContent(params.get('language'));
			captions.show(preview);
			notice = normalizeNotice(params.get('notice'));
			if (preview.language) captionLanguage = preview.language;
			if (preview.secondLanguage) secondCaptionLanguage = preview.secondLanguage;
			return cleanup;
		}

		const events = listenAll([
			on.caption((c) => captions.push(c)),
			on.status((status) => {
				captions.status(status);
				if (status.state === 'idle' && !status.origin)
					reportFit({ fontSize, rows: 0, squeezed: false, originalHidden: false, room: true });
			}),
			on.overlayConfig((cfg) => {
				const previous = appearance;
				appearance = fromOverlayConfig(cfg, appearance);
				// Handed on only when they change (E2). Every push carries the whole appearance, and
				// setting the hold restarts every expiry timer while setting the pace releases paced
				// text: a colour drag mid-session kept finished captions up and let steady-paced text
				// out early.
				if (appearance.hold !== previous.hold) captions.setHold(appearance.hold);
				if (appearance.pace !== previous.pace) captions.setPace(appearance.pace);
				captions.setHideFillers(appearance.cleanSpeech);
				if (Array.isArray(cfg.fillerWords))
					captions.setFillerWords(normalizeFillerWords(cfg.fillerWords));
				if (typeof cfg.showOriginal === 'boolean') captions.setShowOriginal(cfg.showOriginal);
				captions.setLayout(appearance.layout);
				captions.setWidth(appearance.width);
				// The operator owns the interface language; this window follows it.
				if (isLocale(cfg.locale)) locale.set(cfg.locale);
				// Unconditional, unlike the rest: an absent caption language is a real answer
				// ("nobody knows"), so it has to be able to clear one that was set before.
				trackLanguages = cfg.trackLanguages;
				captionLanguage = isTargetLanguage(cfg.captionLanguage) ? cfg.captionLanguage : undefined;
				secondCaptionLanguage = isTargetLanguage(cfg.secondCaptionLanguage)
					? cfg.secondCaptionLanguage
					: undefined;
				// Checked again here, whatever the operator window did: plain text, one line,
				// bounded. Absent clears it, as every push carries the whole of it.
				notice = normalizeNotice(cfg.notice);
				const own = second ? cfg.second : cfg;
				captions.setOnly(LANES.find((lane) => lane === own?.lane));
				if (typeof own?.interactive === 'boolean')
					placement.setInteractive(
						own.interactive,
						typeof own.moveExitsSeen === 'number' ? own.moveExitsSeen : undefined
					);
			})
		]);

		// Ready once every listener is in place, and not before: the operator answers with a
		// whole configuration, and one that arrived while `overlay-config` was still being
		// subscribed would be lost. Without this, an overlay that loads after the operator's
		// first push (a cold start, a WebView2 reload) kept empty row labels and `lang=""` until
		// the operator happened to change a caption language.
		void events.ready.then((listening) => {
			if (listening && mounted) void api.reportOverlayState({ ready: true }).catch(() => {});
		});

		return () => {
			cleanup();
			events.stop();
		};
	});

	// The font is there before the first caption, a space standing for plain Latin text, and a
	// caption with other letters is fitted again once theirs has loaded.
	const written = $derived(
		notice || lines.map((line) => `${line.lead} ${line.text} ${line.original}`).join(' ') || ' '
	);
	$effect(() => {
		void loadCaptionFont(document.fonts, captionFace, written)
			.then((loaded) => {
				if (loaded) fontsLoaded += 1;
			})
			.catch(() => {});
	});

	// What the operator window is told about the fit, so its size control does not say 38 px
	// while the rows are drawn at 20. Only while captions are drawn — between turns there are
	// none, and a notice that came and went with every pause would chatter — and once more,
	// empty, when the session stops. Sent only when it changes.
	let reportedFit = '';
	function reportFit(fit: OverlayFit) {
		const key = JSON.stringify(fit);
		if (key === reportedFit || !isTauri()) return;
		reportedFit = key;
		void api.reportOverlayState({ fit }).catch(() => {});
	}
	$effect(() => {
		if (placement.interactive || notice || lines.length === 0 || winH <= 0) return;
		reportFit({
			fontSize: rowFont,
			rows: lines.length,
			squeezed: rowFont < fontSize,
			originalHidden: showsOriginal && !rowFit.original,
			room: rowFit.room
		});
	});

	// Reachable while move mode has the window focused (it's click-through otherwise).
	function bump(delta: number) {
		appearance = { ...appearance, fontSize: clampOverlayFont(appearance.fontSize + delta) };
		// The operator window owns the size control too; tell it what happened here so the
		// two readouts never disagree. Fire-and-forget — a dropped report costs nothing.
		if (isTauri()) void api.reportOverlayState({ fontSize }).catch(() => {});
	}

	/** Reset an enlarged reading region to a shallow subtitle strip along the bottom. */
	function snapToBottom() {
		void placement.snapToBottom(
			bottomCaptionHeight(fontSize, lines.length, layout, showsOriginal, speakers.length)
		);
	}

	let stage = $state<HTMLDivElement>();

	/** In move mode a press on the stage itself drags the window, as `data-tauri-drag-region`
	 *  did; the toolbar's controls keep their own clicks. Only the stage, not what is drawn on
	 *  it: the pill and the readout let the pointer through to it. */
	function onMouseDown(e: MouseEvent) {
		if (e.button === 0 && e.target === stage) void placement.startDrag();
	}

	function onKeyDown(e: KeyboardEvent) {
		const command = overlayKeyCommand(
			{
				key: e.key,
				shiftKey: e.shiftKey,
				onButton: e.target instanceof HTMLElement && e.target.tagName === 'BUTTON'
			},
			placement.interactive
		);
		if (!command) return;
		if (command.kind === 'bump') {
			bump(command.delta);
			return;
		}
		e.preventDefault();
		if (command.kind === 'lock') void placement.lock();
		else if (command.kind === 'cancel') void placement.cancel();
		else void placement.nudge(command.dx, command.dy);
	}
</script>

<svelte:window onkeydown={onKeyDown} onmousedown={onMouseDown} />

<div
	bind:this={stage}
	class="stage"
	class:interactive={placement.interactive}
	class:stable={layout === 'stable'}
	class:fit={layout !== 'compact'}
	style="--row-gap: {rowFit.gap}px; --speaker-gap: {rowFit.speakerGap}px; --side-pad: {sidePadding}px; --top-pad: {topPadding}px; --bottom-pad: {bottomPadding}px; --fs: {rowFont}px; --original-scale: {ORIGINAL_SCALE}; --measure: {captions.width}ch; --caption-face: {captionFaceStack(
		captionFace
	)}; {paletteVars}"
>
	{#if placement.interactive}
		<OverlayMoveChrome
			{fontSize}
			width={winW}
			height={winH}
			onBump={bump}
			onSnap={snapToBottom}
			onLock={() => void placement.lock()}
		/>
	{:else if notice}
		<!-- The break notice replaces the captions until the operator clears it; captions keep
		     arriving underneath and are there again the moment it goes. -->
		<div class="captions notice">
			<OverlayNotice
				text={notice}
				maxFont={noticeFont}
				height={noticeHeight}
				fontKey={captionFace + ':' + fontsLoaded}
			/>
		</div>
	{:else if lines.length > 0}
		<!-- Painted only while there is something to read: with no captions the window must
		     paint nothing at all, or it would veil the presenter's slides. -->
		<div class="captions">
			<!-- One grid for every row, so all the captions centre on the same line whatever the
			     width of the labels beside them. The labels are interface-language text and inherit
			     `<html lang>`, which is the interface language. Correct as it is. -->
			<div
				class="speakers"
				class:named={showSpeakers}
				class:coded={showCodes}
				style:--labels={Number(showSpeakers) + Number(showCodes)}
			>
				{#each speakers as speaker (speaker.origin)}
					<div class="speaker">
						{#if showSpeakers}
							<span class="label name" style:grid-row="span {speaker.lines.length}">
								{originLabel[speaker.origin]}
							</span>
						{/if}
						{#each speaker.lines as line (line.track)}
							<div class="row">
								{#if showCodes}
									<span class="label">{(rowLanguage(line) ?? '').toUpperCase()}</span>
								{/if}
								<div class="texts">
									<OverlayCaptionLine
										stable={layout === 'stable'}
										onTrim={(chars) => captions.trimStable(line.track, chars)}
										lead={line.lead}
										text={line.text}
										interim={line.interim}
										height={line.original && rowFit.original
											? rowHeight - originalRegion - ORIGINAL_GAP
											: rowHeight}
										fontKey={rowFont + ':' + captionFace + ':' + fontsLoaded}
										language={rowLanguage(line) ?? ''}
									/>
									{#if line.original && rowFit.original}
										<!-- The speaker's language is whatever they spoke, which nobody has
									     named: no `lang`, and the direction is left to the text. -->
										<div class="original" style:margin-top="{ORIGINAL_GAP}px">
											<OverlayCaptionLine
												muted
												lead=""
												text={line.original}
												interim={false}
												height={originalRegion}
												fontKey={rowFont + ':' + captionFace + ':' + fontsLoaded + ':original'}
												language=""
											/>
										</div>
									{/if}
								</div>
							</div>
						{/each}
					</div>
				{/each}
			</div>
		</div>
	{/if}
</div>

<style>
	.stable .captions {
		top: 0;
		bottom: auto;
		background: var(--caption-scrim);
	}
	/* The window itself is transparent (Tauri transparent:true). Nothing here may paint a
	   full-window background in audience view — the scrim is the only ink, and only while
	   captions are on screen. */
	:global(html),
	:global(body) {
		background: transparent !important;
	}
	.stage {
		position: fixed;
		inset: 0;
		pointer-events: none;
		user-select: none;
	}
	.stage.interactive {
		pointer-events: auto;
		cursor: move;
	}

	/* The backing is the container's own background, so it is exactly as tall as the captions
	   plus the padding above them, where it fades out. */
	.captions {
		position: absolute;
		left: 0;
		right: 0;
		bottom: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: var(--top-pad) var(--side-pad) var(--bottom-pad);
		max-height: 100%;
		overflow: hidden;
		pointer-events: none;
		/* The audience view only. Move-mode chrome stays on the app's own face: it is this
		   operator's interface, not the thing being projected. */
		font-family: var(--caption-face);
		/* Whole behind every row, whatever their number: a backing that thinned toward the top
		   let a white slide through the upper rows. Only the padding above the first row fades,
		   so the band has no hard edge over the slide. */
		background: linear-gradient(
			to top,
			var(--caption-scrim) calc(100% - var(--top-pad)),
			var(--caption-scrim-none)
		);
	}
	/* Centred like cinema subtitles, beside up to two columns of labels: who is speaking, then
	   the language of the row. */
	.speakers {
		width: 100%;
		min-height: 0;
		max-width: var(--measure);
		font-size: var(--fs);
		display: grid;
		grid-template-columns: repeat(var(--labels), auto) minmax(0, 1fr);
		column-gap: 20px;
		row-gap: var(--speaker-gap);
	}
	.speakers:not(.named, .coded) {
		grid-template-columns: minmax(0, 1fr);
	}
	.fit .speakers {
		max-width: none;
	}
	.speaker,
	.row {
		display: grid;
		grid-template-columns: subgrid;
		align-items: baseline;
		min-height: 0;
	}
	.speaker {
		grid-column: 1 / -1;
		row-gap: var(--row-gap);
	}
	.row {
		grid-column: 1 / -1;
	}
	.named .row {
		grid-column-start: 2;
	}
	/* With two languages the name stands for both rows: centred on the pair, beside a rule as
	   tall as it. The rule stays when only one of them has text, so nothing shifts as the other
	   arrives. */
	.named.coded .name {
		align-self: stretch;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		margin-inline-end: -8px;
	}
	.named.coded .name::after {
		content: '';
		align-self: stretch;
		width: 2px;
		background: var(--caption-ink-label);
		box-shadow: 0 0 3px var(--caption-halo-soft);
	}
	.texts {
		min-width: 0;
		display: flex;
		flex-direction: column;
	}
	.original {
		font-size: calc(var(--fs) * var(--original-scale));
	}
	.label {
		font-weight: 600;
		/* Scales with the caption so the label stays legible at projector distance. */
		font-size: max(11px, calc(var(--fs) * 0.37));
		line-height: 1;
		letter-spacing: var(--tracking-caps);
		text-transform: uppercase;
		/* A finished caption's ink and halo: over a bright slide a fainter label was lost. Its
		   size and capitals set it apart. */
		color: var(--caption-ink-final);
		text-shadow:
			0 1px 3px var(--caption-halo-tight),
			0 2px 14px var(--caption-halo-soft);
	}

	/* Windows contrast themes. The audience view opts out entirely: these captions are the
	   content being projected into a room, not application chrome, and repainting them in the
	   operator's system palette would put system-coloured text over a scrim built for white.
	   The move-mode chrome keeps its own rules; see OverlayMoveChrome. */
	@media (forced-colors: active) {
		.captions {
			forced-color-adjust: none;
		}
	}
</style>
