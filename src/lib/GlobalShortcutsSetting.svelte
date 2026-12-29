<script lang="ts">
	import { localeTag, t } from './i18n';
	import { globalShortcuts } from './stores';
	import {
		ariaGlobalShortcut,
		desktopKeyParts,
		desktopKeys,
		globalKeyParts,
		globalShortcutStatus,
		refusedLabels,
		refusedPhrase
	} from './globalShortcuts';
	import { GLOBAL_SHORTCUTS } from './types';
	import Kbd from './ui/Kbd.svelte';
	import Preference from './ui/Preference.svelte';

	/** Settings › App, under the window's shortcuts: the opt-in system-wide Pause and Show /
	 *  hide overlay keys. The core holds them only while this is on and a session is running or
	 *  paused (`src-tauri/src/hotkeys.rs`); a combination another app holds is named below. Under
	 *  Wayland the desktop has a say: the list shows the keys it gave, or the commands to give
	 *  keys to in its settings, and the line below what to do. */
	let { browserMode }: { browserMode: boolean } = $props();

	const refused = $derived($globalShortcuts ? refusedLabels($globalShortcutStatus, $t.keys) : []);
	const desktop = $derived($desktopKeys);
	/** The line below the list, and whether something is missing. */
	const [said, amiss] = $derived.by((): [string, boolean] => {
		const words = $t.usability;
		if (!desktop)
			return refused.length
				? [words.globalRefused(refusedPhrase(refused, $localeTag), refused.length), true]
				: ['', false];
		switch (desktop.state) {
			case 'asking':
				return [words.desktopAsking, false];
			case 'granted':
				return GLOBAL_SHORTCUTS.every((shortcut) => desktop.keys[shortcut])
					? [words.desktopGranted, false]
					: [words.desktopChoose, true];
			case 'refused':
				return [words.desktopRefused, true];
			case 'missing':
				return [words.desktopMissing, true];
		}
	});
	const label = (shortcut: (typeof GLOBAL_SHORTCUTS)[number]) =>
		shortcut === 'toggle-pause' ? $t.usability.shortcutPause : $t.usability.shortcutOverlay;
</script>

<section class="global">
	<Preference
		label={$t.usability.globalShortcuts}
		note={$t.usability.globalShortcutsNote}
		checked={$globalShortcuts}
		disabled={browserMode}
		onchange={(value) => globalShortcuts.set(value)}
	/>
	<dl>
		{#each GLOBAL_SHORTCUTS as shortcut (shortcut)}
			{#if desktop?.state === 'missing'}
				{const command = $derived(desktop.commands[shortcut])}
				{const option = $derived(command.lastIndexOf(' ') + 1)}
				<dt>
					<code>{command.slice(0, option)}<span>{command.slice(option)}</span></code>
				</dt>
			{:else if desktop?.state === 'granted'}
				<dt>
					{#each desktopKeyParts(desktop.keys[shortcut] ?? '', $t.keys) as parts, i (i)}
						<Kbd {parts} />
					{:else}
						{$t.usability.desktopNoKeys}
					{/each}
				</dt>
			{:else}
				<dt aria-keyshortcuts={ariaGlobalShortcut(shortcut)}>
					<Kbd parts={globalKeyParts(shortcut, $t.keys)} />
				</dt>
			{/if}
			<dd>{label(shortcut)}</dd>
		{/each}
	</dl>
	<!-- Always in the page, so what it says is announced when it appears rather than missed
	     because the region arrived with it. -->
	<p class={['said', { amiss }]} role="status">{said}</p>
</section>

<style>
	.global {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		margin: 0 0 var(--space-4);
		font-size: var(--type-small);
		color: var(--text-secondary);
	}
	dl {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		align-items: baseline;
		gap: var(--space-3);
		margin: 0;
	}
	dt {
		font-weight: 600;
		line-height: var(--leading-body);
	}
	dd {
		margin: 0;
		color: var(--text-muted);
		line-height: var(--leading-body);
	}
	/* As in the shortcut list above: a cap may break after a `+` at large text sizes. */
	dt :global(.ui-kbd) {
		white-space: normal;
		box-decoration-break: clone;
	}
	/* To be typed into the desktop's settings: a long path may break anywhere rather than be cut,
	   but the option not between its two hyphens. */
	dt code {
		font-weight: 400;
		overflow-wrap: anywhere;
	}
	dt code span {
		white-space: nowrap;
	}
	/* Never `display: none` while empty: a status region that appears with its text is not
	   always announced. Empty, it takes no height. Two classes, to outrank the dialog's own
	   paragraph rule (`.prompt p`). */
	.global p.said {
		margin: 0;
		font-size: var(--type-small);
		color: var(--text-muted);
		line-height: var(--leading-body);
	}
	.global p.amiss {
		color: var(--warn-soft);
	}
</style>
