<script lang="ts">
	// Asked once for each cloud provider, before audio is first sent to it (App Review
	// Guideline 5.1.2(i); docs/decisions/2026-11-05-mac-app-store.md). It names the provider,
	// says what goes to it, under whose account and what else the company may do with it, and
	// links to the privacy policy.
	// Escape and Cancel start nothing; only Send records the answer.

	import ModalPrompt from './ModalPrompt.svelte';
	import PageLink from './PageLink.svelte';
	import ToolButton from './ui/ToolButton.svelte';
	import { t } from './i18n';
	import { PAGES } from './pages.svelte';
	import { providerKeyName } from './providers';
	import type { Provider } from './types';

	interface Props {
		provider: Provider;
		onChoice: (send: boolean) => void;
	}

	let { provider, onChoice }: Props = $props();

	/** The provider's name as the engine picker shows it. */
	const vendor = $derived($t.provider.vendor[provider]);
	const dataUse = $derived.by(() => {
		const company = providerKeyName(provider);
		return company === 'Gemini' || company === 'Mistral'
			? $t.prompt.aiConsent.dataUse[company]
			: null;
	});

	let cancelEl = $state<HTMLButtonElement | null>(null);

	// Cancel is the safe answer, so it takes focus as in the other decision prompts: Enter
	// sends nothing, and agreeing to send audio has to be aimed at.
	$effect(() => {
		cancelEl?.focus();
	});
</script>

<ModalPrompt title={$t.prompt.aiConsent.title(vendor)} onDismiss={() => onChoice(false)}>
	<p>{$t.prompt.aiConsent.body(vendor)}</p>
	{#if dataUse}
		<p>{dataUse}</p>
	{/if}
	<!-- The address itself is the link's text: it can be read or copied without leaving the
	     prompt. -->
	<p class="note">
		{$t.prompt.aiConsent.note}
		<PageLink page="privacyPolicy">{PAGES.privacyPolicy}</PageLink>
	</p>

	<div class="actions">
		<ToolButton variant="primary" size="lg" onclick={() => onChoice(true)}>
			{$t.prompt.aiConsent.send(vendor)}
		</ToolButton>
		<ToolButton variant="ghost" size="lg" bind:element={cancelEl} onclick={() => onChoice(false)}>
			{$t.prompt.aiConsent.cancel}
		</ToolButton>
	</div>
</ModalPrompt>
