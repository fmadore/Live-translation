<script lang="ts">
	import type { Snippet } from 'svelte';
	import { describeError } from './errors';
	import { t } from './i18n';
	import { createPageLink } from './pages.svelte';
	import type { AppPage } from './types';

	/** A link in running text to one of the app's pages outside it. */
	let { page, children }: { page: AppPage; children: Snippet } = $props();

	const link = createPageLink(() => page);
</script>

<a href={link.href} onclick={link.open}>
	{@render children()}<span class="sr-only">{$t.support.opensInBrowser}</span>
</a>
{#if link.error}<span class="failed" role="alert">{describeError(link.error, $t)}</span>{/if}

<style>
	/* Underlined, not only coloured, so it reads as a link without relying on colour. */
	a {
		color: var(--accent-soft);
		text-decoration: underline;
		text-underline-offset: 0.15em;
		overflow-wrap: anywhere;
	}
	a:hover {
		color: var(--text-bright);
	}
	.failed {
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--warn);
	}
</style>
