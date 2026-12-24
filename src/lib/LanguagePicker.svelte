<script lang="ts">
	import { tick } from 'svelte';
	import { locale, t } from './i18n';
	import { languageName, languageRows, type TargetLanguage } from './languages';
	import type { Provider } from './types';
	let {
		value,
		provider,
		favourites,
		disabled = false,
		error = '',
		label,
		none,
		exclude,
		onchange,
		onpin
	}: {
		value: TargetLanguage | null;
		provider: Provider;
		favourites: TargetLanguage[];
		disabled?: boolean;
		error?: string;
		/** The field's accessible name; the caption language by default. */
		label?: string;
		/** Offer "no language" first, worded this way, for a choice that may be left empty. */
		none?: string;
		/** A language never listed here: the second caption language is never the first. */
		exclude?: TargetLanguage;
		onchange: (code: TargetLanguage | null) => void;
		onpin: (code: TargetLanguage) => void;
	} = $props();
	// "No language" in the keyboard's list of rows, which are otherwise language codes.
	const NONE = '' as const;
	type Choice = TargetLanguage | typeof NONE;
	const id = $props.id();
	let root: HTMLDivElement;
	let input: HTMLInputElement;
	let results = $state<HTMLDivElement>();
	// Closed whenever `disabled` changes, so a lock that lands while the list is open closes it.
	// Otherwise opened and closed by assignment: `$derived` is writable. `locked` passes on a
	// change of the answer only, so a parent re-evaluating its expression to the same value
	// leaves an open list alone.
	const locked = $derived(disabled);
	let open = $derived.by(() => {
		void locked;
		return false;
	});
	let query = $state('');
	let edited = $state(false);
	const rows = $derived(
		languageRows(provider, favourites, query, $locale).filter((r) => r.code !== exclude)
	);
	// The "no language" row leads the unfiltered list; a search is for a language.
	const noneRow = $derived(!!none && !query);
	const choices = $derived<Choice[]>([...(noneRow ? [NONE] : []), ...rows.map((r) => r.code)]);
	// The row the operator last moved to. While the list is open the active option is that row
	// if the filter still shows it, and the first row otherwise, so a query or an unpinned
	// language never leaves the list without an active option.
	let chosen = $state<Choice | undefined>();
	const active = $derived(open && !choices.includes(chosen as Choice) ? choices[0] : chosen);
	function gridRow(index: number) {
		return (
			index +
			1 +
			(noneRow ? 1 : 0) +
			(query
				? 0
				: 1 + (rows[0]?.favourite && rows.slice(0, index + 1).some((r) => !r.favourite) ? 1 : 0))
		);
	}
	const display = $derived(
		value ? `${value.toUpperCase()} · ${languageName(value, $locale)}` : (none ?? '')
	);
	const optionId = (code: Choice) => `${id}-${code || 'none'}`;
	$effect(() => {
		if (open && active !== undefined)
			document.getElementById(optionId(active))?.scrollIntoView?.({ block: 'nearest' });
	});
	async function show() {
		if (disabled || open) return;
		query = '';
		edited = false;
		chosen = value ?? NONE;
		open = true;
		await tick();
		input.select();
		results?.scrollIntoView?.({ block: 'nearest' });
	}
	function close() {
		open = false;
		query = '';
		edited = false;
	}
	function choose(code: Choice) {
		if (disabled || (code !== NONE && !rows.find((r) => r.code === code)?.supported)) return;
		onchange(code || null);
		input.focus();
		close();
	}
	function keydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			event.preventDefault();
			close();
			return;
		}
		if (event.key === 'Enter') {
			event.preventDefault();
			if (!open) void show();
			else if (active !== undefined) choose(active);
			return;
		}
		if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
		if (!open) {
			if (event.key.startsWith('Arrow')) {
				event.preventDefault();
				void show();
			}
			return;
		}
		event.preventDefault();
		const index = choices.indexOf(active as Choice);
		const next =
			event.key === 'Home'
				? 0
				: event.key === 'End'
					? choices.length - 1
					: Math.max(0, Math.min(choices.length - 1, index + (event.key === 'ArrowDown' ? 1 : -1)));
		chosen = choices[next];
	}
</script>

<svelte:window
	onpointerdown={(event) => {
		if (root && !root.contains(event.target as Node)) close();
	}}
/>
<div
	class="language-picker"
	bind:this={root}
	onfocusout={(event) => {
		if (!root.contains(event.relatedTarget as Node)) close();
	}}
>
	<span class="ui-select">
		<input
			bind:this={input}
			role="combobox"
			aria-label={label ?? $t.usability.language}
			aria-expanded={open}
			aria-controls={`${id}-list`}
			aria-activedescendant={open && active !== undefined ? optionId(active) : undefined}
			aria-autocomplete="list"
			aria-invalid={!!error}
			aria-describedby={`${id}-help${error ? ` ${id}-error` : ''}`}
			{disabled}
			value={open && edited ? query : display}
			autocomplete="off"
			spellcheck="false"
			onclick={show}
			onfocus={show}
			onkeydown={keydown}
			oninput={(event) => {
				open = true;
				edited = true;
				query = event.currentTarget.value;
				// The best match leads, and stays active if a pin then reorders the list.
				chosen = rows[0]?.code;
			}}
		/>
		<svg
			width="0.75rem"
			height="0.75rem"
			viewBox="0 0 24 24"
			fill="none"
			stroke="currentColor"
			stroke-width="2"
			aria-hidden="true"
		>
			<path d="m6 9 6 6 6-6" />
		</svg>
	</span>
	<!-- Kept in the DOM so `aria-describedby` always resolves for screen readers, and shown
	     visually only while the list is open so two pickers do not repeat the same help text. -->
	<p class="hint" class:sr-only={!open} id={`${id}-help`}>{$t.language.searchHint}</p>
	<!-- Both statuses stay in the DOM and only their text changes: a live region inserted
	     together with its text is often missed. Empty, they take no room (`.live-slot`). -->
	<p class="error live-slot" id={`${id}-error`} role="status">
		{#if error}{error}{/if}
	</p>
	{#if open}
		<div class="results" bind:this={results}>
			<!-- Pin buttons are siblings of the listbox, never interactive children of options. -->
			<div role="listbox" id={`${id}-list`} aria-label={label ?? $t.usability.language}>
				{#if noneRow}
					<div
						class="option"
						class:active={active === NONE}
						style:grid-row={1}
						id={optionId(NONE)}
						role="option"
						aria-selected={value === null}
						tabindex="-1"
						onpointerdown={(e) => e.preventDefault()}
						onclick={() => choose(NONE)}
						onkeydown={(e) => {
							if (e.key === 'Enter') choose(NONE);
						}}
					>
						<span>{none}</span>
					</div>
				{/if}
				{#each rows as row, i (row.code)}
					{#if !query && (i === 0 || row.favourite !== rows[i - 1].favourite)}
						<div class="group" role="presentation" style:grid-row={gridRow(i) - 1}>
							{row.favourite ? `★ ${$t.language.favourites}` : $t.language.all}
						</div>
					{/if}
					<div
						class="option"
						class:active={active === row.code}
						class:unsupported={!row.supported}
						style:grid-row={gridRow(i)}
						id={optionId(row.code)}
						role="option"
						aria-selected={row.code === value}
						aria-disabled={!row.supported}
						tabindex="-1"
						onpointerdown={(e) => e.preventDefault()}
						onclick={() => choose(row.code)}
						onkeydown={(e) => {
							if (e.key === 'Enter') choose(row.code);
						}}
					>
						<span><b>{row.code.toUpperCase()}</b> · {row.name}</span>
						{#if !row.supported}<small>
								{$t.language.unsupported($t.engine[provider], row.name)}
							</small>{/if}
					</div>
				{/each}
			</div>
			<div class="pins">
				{#if noneRow}<div class="pin-row" style:grid-row={1} aria-hidden="true"></div>{/if}
				{#each rows as row, i (row.code)}
					{#if !query && (i === 0 || row.favourite !== rows[i - 1].favourite)}<div
							class="group pin-group"
							style:grid-row={gridRow(i) - 1}
							aria-hidden="true"
						>
							&nbsp;
						</div>{/if}
					<div class="pin-row" style:grid-row={gridRow(i)}>
						<button
							type="button"
							tabindex={row.code === active ? 0 : -1}
							aria-pressed={row.favourite}
							aria-label={row.favourite ? $t.language.unpin(row.name) : $t.language.pin(row.name)}
							onclick={() => {
								onpin(row.code);
								input.focus();
							}}
							onkeydown={(e) => {
								if (e.key === 'Escape') {
									input.focus();
									close();
								}
							}}
						>
							{row.favourite ? '★' : '☆'}
						</button>
					</div>
				{/each}
			</div>
			<p class="no-matches live-slot" role="status">
				{#if rows.length === 0}{$t.language.noMatches}{/if}
			</p>
		</div>
	{/if}
</div>

<style>
	.language-picker {
		min-width: 0;
	}
	/* Drawn like the selects around it on the rail: the same height, padding, size and grey,
	   so the one searchable field does not stand 4px taller than its neighbours. */
	input {
		width: 100%;
		min-width: 0;
		min-height: var(--control-md);
		padding: var(--space-2) var(--space-6) var(--space-2) var(--space-3);
		color: var(--text-secondary);
		background: var(--surface-1);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-control);
		font: inherit;
		font-size: var(--type-small);
	}
	.hint,
	.error {
		margin: var(--space-2) 0;
		font-size: var(--type-small);
		overflow-wrap: anywhere;
	}
	.hint {
		color: var(--text-muted);
		/* Not the shared hint's 1.5: this one sits in the picker's own rhythm. */
		line-height: inherit;
	}
	.error {
		color: var(--warn);
	}
	.results {
		display: grid;
		grid-template-columns: minmax(0, 1fr) 2.5em;
		max-height: min(20em, 45vh);
		overflow: auto;
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-overlay);
		background: var(--surface-1);
		scrollbar-color: var(--text-muted) var(--surface-1);
	}
	[role='listbox'],
	.pins {
		display: contents;
	}
	.option,
	.group {
		grid-column: 1;
	}
	.pin-row,
	.pin-group {
		grid-column: 2;
	}
	.group {
		padding: var(--space-2);
		height: 2.5em;
		box-sizing: border-box;
		font-size: var(--type-small);
		color: var(--text-muted);
		border-top: 1px solid var(--line-strong);
	}
	/* Across both columns, drawn like a group heading. Only while it has something to say: empty,
	   it is the hidden live slot of `app.css`. */
	.no-matches:not(:empty) {
		grid-column: 1 / -1;
		margin: 0;
		padding: var(--space-2);
		font-size: var(--type-small);
		color: var(--text-muted);
	}
	.option,
	.pin-row {
		min-height: 3em;
		box-sizing: border-box;
	}
	.option {
		display: flex;
		flex-direction: column;
		justify-content: center;
		padding: var(--space-2);
		cursor: pointer;
		overflow-wrap: anywhere;
	}
	.option b {
		font-family: var(--font-mono);
		font-size: var(--type-small);
	}
	.option.active {
		background: var(--accent-wash);
		outline: 1px solid var(--accent);
		outline-offset: -1px;
	}
	.option:hover {
		background: var(--accent-wash);
	}
	.option.unsupported {
		cursor: default;
		color: var(--text-muted);
	}
	small {
		display: block;
		font-size: var(--type-small);
	}
	.pin-row {
		display: flex;
	}
	.pin-row button {
		display: grid;
		place-items: center;
		width: 100%;
		min-height: 3em;
		background: transparent;
		border: 0;
		color: var(--text-body);
		cursor: pointer;
	}
	.pin-row button:hover {
		color: var(--accent);
	}
	@media (forced-colors: active) {
		.option.active {
			outline-color: Highlight;
		}
	}
</style>
