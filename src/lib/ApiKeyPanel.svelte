<script lang="ts" module>
	import type { Provider } from './types';

	/** Each engine's last keychain answer, so switching back to an engine shows its row as it
	 *  was while the keychain is asked again, rather than flashing the key form for a round
	 *  trip. Per engine, so one engine never borrows another's answer. */
	const knownKeys = new Map<Provider, boolean>();

	/** The question to the keychain each engine waits for, by number. A newer question takes its
	 *  place, and a key saved or removed here ends it: an older answer says how things were
	 *  before that. */
	const questions = new Map<Provider, number>();
	let lastQuestion = 0;

	/** The window's own save or removal went through, so the answer is known. */
	function settleKey(provider: Provider, saved: boolean) {
		knownKeys.set(provider, saved);
		questions.delete(provider);
	}

	/** For tests, which each start from a keychain nobody has asked yet. */
	export function forgetKnownKeys() {
		knownKeys.clear();
		questions.clear();
	}
</script>

<script lang="ts">
	import { untrack } from 'svelte';
	import { handFocus } from './focus';
	import { api, isTauri } from './tauri';
	import { t } from './i18n';
	import { asStatus, describeError, type AppError } from './errors';
	import { PROVIDER_META, providerKeyName } from './providers';
	import type { KeyDoubt } from './preflightController.svelte';
	import ChecklistRow from './ui/ChecklistRow.svelte';
	import ToolButton from './ui/ToolButton.svelte';
	import ModalPrompt from './ModalPrompt.svelte';
	import PageLink from './PageLink.svelte';

	interface Props {
		provider: Provider;
		locked?: boolean;
		/** `doubt` says why there is no answer, when no key is not the answer itself. */
		onAvailability: (provider: Provider, available: boolean, doubt?: KeyDoubt) => void;
		onError: (message: string | AppError) => void;
	}

	let { provider, locked = false, onAvailability, onError }: Props = $props();
	// The key field's label is visually carried by the row title beside it; these tie the two
	// together for a screen reader, which can land on the input without ever seeing the row.
	// One `$props.id()` per component, suffixed — Svelte allows exactly one call.
	const uid = $props.id();
	const fieldId = `${uid}-key`;
	const descId = `${uid}-desc`;
	let apiKeyInput = $state('');
	let saving = $state(false);
	let editing = $state(false);
	let available = $state(false);
	// Why the keychain could not say whether there is a key (locked, access refused). Shown in
	// place of the form: asking for a key that is already saved would send the operator to the
	// provider's page when the keychain is what needs attention.
	let unreadable = $state<string | AppError | null>(null);
	// The engine whose key Remove asked about, while the question is showing. A removed key
	// has to be found and pasted again, so the deletion waits for an explicit yes.
	let removing = $state<Provider | null>(null);
	let keepEl = $state<HTMLButtonElement | null>(null);
	// The row swaps its buttons for the key field and back, so each hands the keyboard on.
	let replaceEl = $state<HTMLButtonElement | null>(null);
	let keyEl = $state<HTMLInputElement | null>(null);

	// Keep is the safe answer, so it takes focus as in the other decision prompts: Enter keeps
	// the key, and deleting it has to be aimed at.
	$effect(() => {
		keepEl?.focus();
	});

	const meta = $derived(PROVIDER_META[provider]);

	// The row title wants the credential's short name, not the full product name. Both Gemini
	// backends read the same stored key, so switching mode never re-prompts for it.
	const keyName = $derived(providerKeyName(provider));

	async function checkKey(activeProvider: Provider) {
		// Second line of defence behind the caller's `browserMode` check: a browser preview has
		// no Credential Manager to ask, and the effect below has already reported "no key", so
		// there is nothing to do but leave it at that. Invoking anyway would surface a Tauri IPC
		// error the operator can neither act on nor dismiss.
		if (!isTauri()) return;
		const question = ++lastQuestion;
		questions.set(activeProvider, question);
		try {
			const result = await api.hasApiKey(activeProvider);
			if (questions.get(activeProvider) !== question) return;
			knownKeys.set(activeProvider, result);
			if (provider !== activeProvider) return;
			unreadable = null;
			available = result;
			onAvailability(activeProvider, result);
		} catch (error) {
			if (questions.get(activeProvider) !== question || provider !== activeProvider) return;
			unreadable = asStatus(error);
			available = false;
			onAvailability(activeProvider, false, 'unreadable');
		}
	}

	// The check runs again when the engine changes, and on nothing else. The engine is read
	// through a `$derived` because the page passes it as a getter over the whole setup, and the
	// rest is untracked because what the parent's callback reads is not a reason to ask again:
	// re-asking the keychain on every setup change turned Start off for a round trip.
	const currentProvider = $derived(provider);
	$effect(() => {
		const activeProvider = currentProvider;
		untrack(() => {
			removing = null;
			editing = false;
			apiKeyInput = '';
			unreadable = null;
			const known = knownKeys.get(activeProvider);
			available = known ?? false;
			if (known === undefined) onAvailability(activeProvider, false, 'asking');
			else onAvailability(activeProvider, known);
			void checkKey(activeProvider);
		});
	});

	// Both answers below belong to the engine the operator acted on, read before the keychain is
	// asked (review U10). The engine cards stay enabled while it answers, so by then the panel can
	// be showing another engine: the key is that one's, and so is the news that it is stored.
	// The panel itself has already moved on to the new engine's own check, so it is left alone.
	async function saveKey() {
		const key = apiKeyInput.trim();
		if (!key || locked) return;
		const target = provider;
		saving = true;
		try {
			await api.setApiKey(target, key);
			settleKey(target, true);
			onAvailability(target, true);
			if (provider !== target) return;
			unreadable = null;
			available = true;
			closeEditor();
		} catch (error) {
			onError(asStatus(error));
		} finally {
			saving = false;
		}
	}

	/** Ask the keychain once more. An answer replaces the row the button was on. */
	async function tryAgain() {
		await checkKey(provider);
		handFocus(() => replaceEl ?? keyEl);
	}

	function openEditor() {
		editing = true;
		apiKeyInput = '';
		handFocus(() => keyEl);
	}

	function closeEditor() {
		editing = false;
		apiKeyInput = '';
		handFocus(() => replaceEl);
	}

	async function clearKey(target: Provider) {
		removing = null;
		if (locked) return;
		try {
			await api.clearApiKey(target);
			settleKey(target, false);
			onAvailability(target, false);
			if (provider !== target) return;
			available = false;
			handFocus(() => keyEl);
		} catch (error) {
			onError(asStatus(error));
		}
	}
</script>

{#if unreadable && !editing}
	{const reason = $derived(unreadable)}
	<ChecklistRow status="wait" warn tag={$t.preflight.required} title={$t.key.title(keyName)}>
		{#snippet description()}<span role="alert">{describeError(reason, $t)}</span>{/snippet}
		{#snippet action()}
			<div class="actions">
				<ToolButton variant="ghost" size="sm" disabled={locked} onclick={() => void tryAgain()}>
					{$t.key.tryAgain}
				</ToolButton>
				<ToolButton
					variant="ghost"
					size="sm"
					bind:element={replaceEl}
					disabled={locked}
					onclick={openEditor}
				>
					{$t.key.replace}
				</ToolButton>
			</div>
		{/snippet}
	</ChecklistRow>
{:else if available && !editing}
	<ChecklistRow status="ok" title={$t.key.title(keyName)} desc={$t.key.saved}>
		{#snippet action()}
			<div class="actions">
				<ToolButton
					variant="ghost"
					size="sm"
					bind:element={replaceEl}
					disabled={locked}
					onclick={openEditor}
				>
					{$t.key.replace}
				</ToolButton>
				<ToolButton
					variant="ghost"
					size="sm"
					disabled={locked}
					onclick={() => (removing = provider)}
				>
					{$t.key.remove}
				</ToolButton>
			</div>
		{/snippet}
	</ChecklistRow>
	{#if removing}
		{const target = $derived(removing)}
		<ModalPrompt
			title={$t.key.removePrompt.title(providerKeyName(target))}
			onDismiss={() => (removing = null)}
		>
			<p>{$t.key.removePrompt.body(providerKeyName(target))}</p>
			<div class="actions">
				<ToolButton variant="danger" size="lg" disabled={locked} onclick={() => clearKey(target)}>
					{$t.key.removePrompt.confirm}
				</ToolButton>
				<ToolButton
					variant="ghost"
					size="lg"
					bind:element={keepEl}
					onclick={() => (removing = null)}
				>
					{$t.key.removePrompt.cancel}
				</ToolButton>
			</div>
		</ModalPrompt>
	{/if}
{:else}
	<ChecklistRow
		status="wait"
		pending
		tag={available ? '' : $t.preflight.required}
		title={$t.key.title(keyName)}
		titleFor={fieldId}
		{descId}
	>
		{#snippet description()}
			{$t.key.desc.before}
			<code>{meta.modelId}</code>{$t.key.desc.after}
			{#if provider === 'deepl'}{$t.key.deeplPlan}{/if}
			{#if meta.keyUrl}
				<PageLink page={{ apiKeys: provider }}>{$t.key.getKey}</PageLink>
			{/if}
		{/snippet}
		{#snippet action()}
			<div class="actions">
				<input
					id={fieldId}
					type="password"
					placeholder={$t.key.placeholder(keyName)}
					aria-describedby={descId}
					autocomplete="off"
					autocapitalize="off"
					autocorrect="off"
					spellcheck="false"
					bind:this={keyEl}
					bind:value={apiKeyInput}
					disabled={locked}
					onkeydown={(event) => event.key === 'Enter' && void saveKey()}
				/>
				<ToolButton
					variant="primary"
					size="sm"
					disabled={locked || saving || !apiKeyInput.trim()}
					aria-busy={saving}
					onclick={saveKey}
				>
					{saving ? $t.key.saving : $t.key.save}
				</ToolButton>
				{#if available || unreadable}
					<ToolButton variant="ghost" size="sm" onclick={closeEditor}>
						{$t.key.cancel}
					</ToolButton>
				{/if}
			</div>
		{/snippet}
	</ChecklistRow>
{/if}

<style>
	code {
		font-family: var(--font-mono);
		font-size: var(--type-caption);
		color: var(--text-secondary);
	}
	.actions {
		display: flex;
		align-items: center;
		gap: var(--space-2);
	}
	input {
		/* 220px at 100%. A key is a long opaque string, so the field is sized in the text
		   it holds rather than in pixels that stop matching it. */
		width: 13.75em;
		max-width: 100%;
		min-height: var(--control-sm);
		background: var(--surface-1);
		border: 1px solid var(--line-strong);
		color: var(--text-body);
		border-radius: var(--radius-control);
		padding: var(--space-2) var(--space-2);
		font-size: var(--type-small);
	}
	/* The mint border says "this field is where you are typing"; the ring from app.css stays,
	   because on a dark panel a border tint alone is not a focus indicator. */
	input:focus {
		border-color: var(--accent-border);
	}
</style>
