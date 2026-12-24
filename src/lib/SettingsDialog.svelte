<script module lang="ts">
	export type SettingsTab = 'captions' | 'reading' | 'history' | 'app';
</script>

<script lang="ts">
	import ModalPrompt from './ModalPrompt.svelte';
	import Tabs from './ui/Tabs.svelte';
	import LanguageCard from './ui/LanguageCard.svelte';
	import Preference from './ui/Preference.svelte';
	import ToolButton from './ui/ToolButton.svelte';
	import CaptionAppearance from './CaptionAppearance.svelte';
	import OverlayMoveButton from './OverlayMoveButton.svelte';
	import OverlayPresets from './OverlayPresets.svelte';
	import ReadingPreferences from './ReadingPreferences.svelte';
	import SecondOverlaySetting from './SecondOverlaySetting.svelte';
	import TranscriptHistory from './TranscriptHistory.svelte';
	import KeyboardHelp from './KeyboardHelp.svelte';
	import GlobalShortcutsSetting from './GlobalShortcutsSetting.svelte';
	import SpendingGuardSettings from './SpendingGuardSettings.svelte';
	import UpdateSettings from './UpdateSettings.svelte';
	import type { UpdateCheck } from './updateCheck.svelte';
	import SupportLink from './SupportLink.svelte';
	import TipJar from './TipJar.svelte';
	import { supportShown } from './support';
	import type { TipJar as TipJarController } from './tipJarController.svelte';
	import Select from './ui/Select.svelte';
	import { LOCALE_NAMES, LOCALES, locale, localeTag, setLocale, t } from './i18n';
	import { closeToTray } from './stores';
	import { THEMES, theme } from './theme';
	import { TEXT_SIZE_DEFAULT, TEXT_SIZES, textSize, type TextSize } from './textSize';

	/** The settings panel. Everything in it is persisted and applies live, so there is no
	 *  draft to keep and nothing to cancel — closing is the only exit it needs. */
	let {
		browserMode,
		tab = $bindable('captions'),
		onHideWindow,
		onClose,
		updates,
		tipJar,
		sessionRunning = false,
		focusTips = false
	}: {
		browserMode: boolean;
		/** Bound, so reopening the panel returns to the tab it was closed on. */
		tab?: SettingsTab;
		onHideWindow: () => void;
		onClose: () => void;
		/** The new-version check (issue #217); its section shows only on a copy that checks. */
		updates?: UpdateCheck;
		/** Optional Mac App Store tip jar (issue #203); shown only when available and idle. */
		tipJar?: TipJarController;
		/** True while a live session runs; keeps the tip jar hidden during sessions. */
		sessionRunning?: boolean;
		/** Focus and scroll to the tip jar when opened from the idle stage credit line. */
		focusTips?: boolean;
	} = $props();

	const tabs = $derived<readonly { id: SettingsTab; label: string }[]>([
		{ id: 'captions', label: $t.design.captions },
		{ id: 'reading', label: $t.design.reading },
		{ id: 'history', label: $t.history.heading },
		{ id: 'app', label: $t.design.app }
	]);

	// Names the interface-language group for a screen reader; the heading is the only thing
	// that says what those buttons are choosing between.
	const idBase = $props.id();
	const localeHeadingId = `${idBase}-locale`;
	const themeHeadingId = `${idBase}-theme`;
	const textSizeHeadingId = `${idBase}-text-size`;
	const textSizeNoteId = `${idBase}-text-size-note`;

	/** A Text size choice as the interface language writes a percentage: 90%, 90 %, 90 %. */
	const percent = (size: number) =>
		new Intl.NumberFormat($localeTag, { style: 'percent' }).format(size / 100);

	$effect(() => {
		if (!focusTips || tab !== 'app') return;
		const section = document.getElementById('settings-tips');
		if (typeof section?.scrollIntoView === 'function') {
			section.scrollIntoView({ block: 'nearest' });
		}
	});
</script>

<!-- Modal for the focus handling rather than because it demands an answer, so Escape and
     Close are the same harmless exit. It is deliberately reachable while a session runs: the
     appearance controls in the rail and the ones in here are the same controls over the same
     stores, and an operator who opens this mid-session to raise the caption size should get
     exactly that. -->
<ModalPrompt
	wide
	stableHeight
	title={$t.settings.heading}
	dismissLabel={$t.settings.closeLabel}
	onDismiss={onClose}
	initialFocus={focusTips && tab === 'app'
		? '#settings-tips button'
		: '[role="tab"][aria-selected="true"]'}
>
	<p class="hint">{$t.design.applies}</p>
	<Tabs
		{tabs}
		bind:selected={tab}
		label={$t.settings.heading}
		idPrefix="settings"
		panelId="settings-panel"
	/>
	{#key tab}
		<div
			class="settings"
			id="settings-panel"
			role="tabpanel"
			aria-labelledby={`settings-${tab}`}
			tabindex="0"
		>
			{#if tab === 'captions'}
				<div class="rail-section">
					<CaptionAppearance heading={$t.settings.appearance} />
					<p class="hint">{$t.settings.appearanceNote}</p>
					<!-- Placement mode is the preview: the overlay stands a sample caption in, set in
					     whatever is chosen above. Same button and same labels as the pre-flight
					     check, because it is the same thing being done. -->
					<OverlayMoveButton wide disabled={browserMode} />
					<OverlayPresets disabled={browserMode} />
					<SecondOverlaySetting disabled={browserMode} />
				</div>
			{:else if tab === 'reading'}
				<ReadingPreferences />
			{:else if tab === 'history'}
				<TranscriptHistory />
			{:else}
				<!-- What belongs to the app rather than to a session: none of these touches
				     capture, so all of them stay usable mid-session. -->
				<!-- The interface language, not the caption language. -->
				<div class="rail-section">
					<h2 class="kicker" id={localeHeadingId}>{$t.locale.label}</h2>
					<!-- Buttons rather than a select: with a handful of interface languages, both
					     choices fit on screen and the switch costs one click instead of two. Built
					     from LOCALES so another language needs no markup, and grouped under the
					     heading because `aria-pressed` buttons on their own do not say what they
					     are choosing between. -->
					<div class="locale-cards" role="group" aria-labelledby={localeHeadingId}>
						{#each LOCALES as code (code)}
							<LanguageCard
								code={code.toUpperCase()}
								name={LOCALE_NAMES[code]}
								selected={$locale === code}
								onclick={() => setLocale(code)}
							/>
						{/each}
					</div>
					<p class="hint">{$t.locale.note}</p>
				</div>

				<div class="divider"></div>
				<!-- The operator window only: the overlay's captions have their own palette. -->
				<div class="rail-section">
					<h2 class="kicker" id={themeHeadingId}>{$t.theme.label}</h2>
					<div class="theme-cards" role="group" aria-labelledby={themeHeadingId}>
						{#each THEMES as choice (choice)}
							<button
								class="theme-card ui-card"
								aria-pressed={$theme === choice}
								onclick={() => theme.set(choice)}
							>
								<svg
									width="1rem"
									height="1rem"
									viewBox="0 0 24 24"
									fill="none"
									stroke="currentColor"
									stroke-width="1.75"
									stroke-linecap="round"
									stroke-linejoin="round"
									aria-hidden="true"
								>
									{#if choice === 'system'}
										<rect x="3" y="4" width="18" height="12" rx="2" /><path d="M8 20h8M12 16v4" />
									{:else if choice === 'light'}
										<circle cx="12" cy="12" r="4" /><path
											d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4"
										/>
									{:else}
										<path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z" />
									{/if}
								</svg>
								<span>{$t.theme[choice]}</span>
							</button>
						{/each}
					</div>
					<p class="hint">{$t.theme.note}</p>
				</div>

				<div class="divider"></div>
				<!-- The operator window only, like the theme: the overlay's captions keep the size
				     chosen for the room. A percentage of the system's own text size, so the default
				     is the window as Windows sizes it and no separate "System" choice is needed. -->
				<div class="rail-section">
					<h2 class="kicker" id={textSizeHeadingId}>{$t.textSize.label}</h2>
					<Select
						value={String($textSize)}
						aria-labelledby={textSizeHeadingId}
						aria-describedby={textSizeNoteId}
						onchange={(e) => textSize.set(Number(e.currentTarget.value) as TextSize)}
					>
						{#each TEXT_SIZES as size (size)}
							<option value={String(size)}>
								{size === TEXT_SIZE_DEFAULT ? $t.textSize.standard(percent(size)) : percent(size)}
							</option>
						{/each}
					</Select>
					<p class="hint" id={textSizeNoteId}>{$t.textSize.note}</p>
				</div>

				<div class="divider"></div>
				<div class="rail-section">
					<h2 class="kicker">{$t.window.heading}</h2>
					<ToolButton wide disabled={browserMode} onclick={onHideWindow}>
						<svg
							width="0.875rem"
							height="0.875rem"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="1.75"
							stroke-linecap="round"
							stroke-linejoin="round"
							aria-hidden="true"
						>
							<path d="M12 4v10" /><path d="M8.5 10.5L12 14l3.5-3.5" /><path d="M4.5 17.5h15" />
						</svg>
						{$t.window.minimizeToTray}
					</ToolButton>
					<Preference
						label={$t.window.keepRunning}
						note={browserMode ? $t.window.needsDesktop : $t.window.keepRunningNote}
						checked={$closeToTray}
						disabled={browserMode}
						onchange={(value) => closeToTray.set(value)}
					/>
				</div>
				<div class="divider"></div>
				<SpendingGuardSettings />
				{#if updates}<UpdateSettings {updates} />{/if}
				<KeyboardHelp />
				<GlobalShortcutsSetting {browserMode} />

				<!-- Issue #180 / #203: last, and only here and on the idle stage, so it is there for
				     anyone who looks and in the way of nobody. Buy Me a Coffee shows outside the Mac
				     App Store; the Mac App Store build shows the StoreKit tip jar when products loaded
				     and no session is running. -->
				{#if $supportShown}
					<div class="divider"></div>
					<div class="rail-section">
						<h2 class="kicker">{$t.support.heading}</h2>
						<p class="hint">{$t.support.note}</p>
						<SupportLink />
					</div>
				{:else if tipJar && !sessionRunning}
					<TipJar {tipJar} />
				{/if}
			{/if}
		</div>
	{/key}
</ModalPrompt>

<style>
	/* The panel is a column of the same `.rail-section` blocks the rail is built from, so all
	   it contributes is the rhythm between them. */
	.settings {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		flex: 1 0 0;
		min-height: 0;
		overflow-y: auto;
		scrollbar-gutter: stable;
		padding: var(--space-1);
	}
	.settings > :global(*) {
		flex-shrink: 0;
	}
	/* A menu or a stepper as wide as the panel puts its value a screen away from its label. */
	.settings :global(:is(.ui-field, .ui-stepper)),
	.settings > .rail-section > :global(:is(.ui-select, .ui-tool.wide)) {
		max-width: 26rem;
	}
	.kicker {
		flex: 0 0 auto;
	}

	/* The language cards of the setup sheet, sized from however many interface languages
	   there are rather than from the two the caption step happens to offer. */
	.locale-cards {
		display: grid;
		grid-auto-flow: column;
		grid-auto-columns: 1fr;
		gap: var(--space-2);
	}
	/* The theme choice, laid out like the language cards above it: one row, equal columns. */
	.theme-cards {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: var(--space-2);
	}
	.theme-card {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-3);
		font-size: var(--type-body);
		font-weight: 500;
		line-height: 1;
		color: var(--text-secondary);
	}
	.theme-card svg {
		flex: 0 0 auto;
		color: var(--text-muted);
	}
	.theme-card[aria-pressed='true'] {
		color: var(--text-body);
		font-weight: 600;
	}
	.theme-card[aria-pressed='true'] svg {
		color: var(--accent-soft);
	}
</style>
