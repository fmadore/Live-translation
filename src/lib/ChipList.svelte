<script lang="ts" generics="Problem extends string">
	import { tick, type Snippet } from 'svelte';
	import Field from './ui/Field.svelte';
	import ToolButton from './ui/ToolButton.svelte';

	/** A list of short entries edited as chips: each chip removes its entry, a field adds one,
	 *  a refused entry says why, and every change is announced. The caller owns the list, its
	 *  rules and its wording; this owns the editing, focus and announcements. Used by the names
	 *  and terms (`GlossaryList`) and the filler words (`FillerWordList`). */
	let {
		items,
		labels,
		add,
		remove,
		save,
		describe,
		locked = false,
		search,
		paste,
		notes,
		footer
	}: {
		items: readonly string[];
		labels: {
			heading: string;
			empty: string;
			add: string;
			addButton: string;
			remove: (item: string) => string;
			added: (item: string) => string;
			removed: (item: string) => string;
		};
		/** The list with `input` added, the entry as stored, or why it is refused. */
		add: (
			items: readonly string[],
			input: string
		) => { list: string[]; item: string } | { problem: Problem | 'blank' };
		remove: (items: readonly string[], item: string) => string[];
		save: (list: string[]) => void;
		/** The sentence for a refusal of `item`. */
		describe: (problem: Problem, item: string) => string;
		/** Shown but not editable: the list is part of a session that is running. */
		locked?: boolean;
		/** From `from` entries on, a field that narrows the chips shown, and a list that
		 *  scrolls rather than push the rest of the page down. */
		search?: { from: number; label: string; noMatch: string };
		/** Several lines pasted into the field, handed over whole instead of typed in. The
		 *  caller adds them and reports through `replaced`. */
		paste?: (text: string) => void;
		/** Under the heading, before the chips. */
		notes?: Snippet;
		/** After the form, before the status region. */
		footer?: Snippet;
	} = $props();

	const id = $props.id();

	let draft = $state('');
	let query = $state('');
	let problem = $state<{ kind: Problem; item: string } | null>(null);
	let announcement = $state('');
	let chips = $state<HTMLUListElement>();
	let field = $state<HTMLInputElement>();

	const message = $derived(problem ? describe(problem.kind, problem.item) : '');
	const long = $derived(search !== undefined && items.length >= search.from);
	const needle = $derived(long ? query.trim().toLowerCase() : '');
	const shown = $derived(
		needle ? items.filter((item) => item.toLowerCase().includes(needle)) : items
	);

	$effect(() => {
		if (!long) query = '';
	});

	/** Said once by the status region. Cleared first, so removing, re-adding and removing the
	 *  same entry is announced every time rather than only the first. */
	async function announce(text: string) {
		announcement = '';
		await tick();
		announcement = text;
	}

	/** After the caller replaced the whole list (a reset): clear any filter and refusal, say
	 *  `text`, and put the keyboard in the field, since the control that did it may now be
	 *  disabled. */
	export function replaced(text: string) {
		query = '';
		problem = null;
		void announce(text);
		field?.focus();
	}

	function pasted(event: ClipboardEvent) {
		const text = event.clipboardData?.getData('text/plain') ?? '';
		if (locked || !paste || !/[\r\n]/.test(text.trim())) return;
		event.preventDefault();
		paste(text);
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();
		if (locked) return;
		const result = add(items, draft);
		if ('problem' in result) {
			problem =
				result.problem === 'blank' ? null : { kind: result.problem as Problem, item: draft.trim() };
			return;
		}
		save(result.list);
		draft = '';
		problem = null;
		void announce(labels.added(result.item));
	}

	async function drop(item: string, index: number) {
		if (locked) return;
		save(remove(items, item));
		problem = null;
		void announce(labels.removed(item));
		// The button that had focus is gone. Keep the keyboard in the list: on the entry that
		// took its place, the one before it at the end, or the field once the list is empty.
		await tick();
		const buttons = chips?.querySelectorAll('button');
		(buttons?.[Math.min(index, buttons.length - 1)] ?? field)?.focus();
	}
</script>

<div class="chip-list" role="group" aria-labelledby="{id}-heading">
	<span class="heading" id="{id}-heading">{labels.heading}</span>
	{@render notes?.()}
	{#if long && search}
		<Field label={search.label}>
			<input type="search" bind:value={query} autocomplete="off" spellcheck="false" />
		</Field>
	{/if}
	{#if items.length && !shown.length}
		<p class="note">{search?.noMatch}</p>
	{:else if items.length}
		<ul bind:this={chips} class={{ long }} aria-labelledby="{id}-heading">
			{#each shown as item, index (item.toLowerCase())}
				<li>
					<ToolButton
						size="sm"
						disabled={locked}
						aria-label={labels.remove(item)}
						title={labels.remove(item)}
						onclick={() => void drop(item, index)}
					>
						<span class="item">{item}</span><svg
							width="0.625rem"
							height="0.625rem"
							viewBox="0 0 10 10"
							fill="none"
							stroke="currentColor"
							stroke-width="1.6"
							stroke-linecap="round"
							aria-hidden="true"
						>
							<path d="M2 2l6 6M8 2l-6 6" />
						</svg>
					</ToolButton>
				</li>
			{/each}
		</ul>
	{:else}
		<p class="note">{labels.empty}</p>
	{/if}
	<form onsubmit={submit}>
		<Field label={labels.add}>
			<input
				bind:this={field}
				bind:value={draft}
				disabled={locked}
				autocomplete="off"
				spellcheck="false"
				aria-invalid={problem ? 'true' : undefined}
				aria-describedby={problem ? `${id}-problem` : undefined}
				oninput={() => (problem = null)}
				onpaste={pasted}
			/>
		</Field>
		<ToolButton type="submit" disabled={locked || !draft.trim()}>{labels.addButton}</ToolButton>
	</form>
	{#if problem}<p class="problem" id="{id}-problem" role="alert">{message}</p>{/if}
	{@render footer?.()}
	<p class="sr-only" role="status">{announcement}</p>
</div>

<style>
	.chip-list {
		display: grid;
		gap: var(--space-2);
		min-width: 0;
	}
	.heading {
		font-weight: 600;
	}
	/* The callers' own notes (in `notes`) are styled by them; this one is the empty list's. */
	.note {
		margin: 0;
		line-height: var(--leading-body);
		color: var(--text-muted);
	}
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	/* A long list scrolls inside its own box, so the field and the next step stay in reach. */
	ul.long {
		max-height: 14rem;
		overflow-y: auto;
		padding: var(--space-1);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	/* An entry can be a long institution's name: it wraps inside its chip rather than widen it. */
	li {
		min-width: 0;
		max-width: 100%;
	}
	.item {
		min-width: 0;
		overflow-wrap: anywhere;
		line-height: var(--leading-tight);
		text-align: start;
	}
	/* The remove mark keeps its size beside an entry that wraps. */
	li svg {
		flex: none;
	}
	form {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: end;
		gap: var(--space-2);
	}
	.problem {
		margin: 0;
		line-height: var(--leading-body);
		color: var(--danger-soft);
	}
</style>
