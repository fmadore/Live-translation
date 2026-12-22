<script lang="ts">
	import { tick } from 'svelte';
	import { handFocus } from './focus';
	import { t } from './i18n';
	import { asStatus, describeError, type AppError } from './errors';
	import { api, isTauri } from './tauri';
	import { overlayPlaced } from './stores';
	import { overlayContext } from './operatorContext';
	import {
		MAX_OVERLAY_PRESETS,
		MAX_PRESET_NAME_LENGTH,
		normalizePresetName,
		overlayPresets,
		removePreset,
		saveOverlayPresets,
		upsertPreset,
		type OverlayPreset
	} from './overlayPresets';
	import ToolButton from './ui/ToolButton.svelte';

	/** One-click saved overlay positions for multi-monitor or room-layout switches. */
	let { disabled = false }: { disabled?: boolean } = $props();
	const overlay = overlayContext();
	const desktop = isTauri();
	const idBase = $props.id();

	let adding = $state(false);
	let busy = $state(false);
	let name = $state('');
	let field = $state<HTMLInputElement | null>(null);
	let opener = $state<HTMLButtonElement | null>(null);
	let listEl = $state<HTMLDivElement | null>(null);
	let announcement = $state('');
	let error = $state.raw<string | AppError>('');

	const full = $derived($overlayPresets.length >= MAX_OVERLAY_PRESETS);
	const canSave = $derived(
		normalizePresetName(name) !== '' &&
			(!full ||
				$overlayPresets.some(
					(p) => p.name.toLowerCase() === normalizePresetName(name).toLowerCase()
				))
	);

	function persist(next: OverlayPreset[]) {
		overlayPresets.set(next);
		saveOverlayPresets(next);
	}

	async function openForm() {
		error = '';
		adding = true;
		await tick();
		field?.focus();
	}

	function closeForm() {
		adding = false;
		name = '';
		error = '';
		void tick().then(() => opener?.focus());
	}

	async function saveCurrent() {
		if (disabled || !desktop || busy || !canSave) return;
		busy = true;
		error = '';
		try {
			const placement = await api.getOverlayPlacement();
			const result = upsertPreset($overlayPresets, name, placement);
			if (!result) return;
			persist(result.list);
			announcement = $t.overlayPresets.saved(result.preset.name);
			name = '';
			adding = false;
			void tick().then(() => opener?.focus());
		} catch (e) {
			error = asStatus(e);
		} finally {
			busy = false;
		}
	}

	async function apply(preset: OverlayPreset) {
		if (disabled || !desktop || busy) return;
		busy = true;
		error = '';
		try {
			await overlay.applyPlacement(preset.placement);
			overlayPlaced.set(true);
			announcement = $t.overlayPresets.applied(preset.name);
		} catch (e) {
			error = asStatus(e);
		} finally {
			busy = false;
		}
	}

	function remove(preset: OverlayPreset) {
		if (disabled || busy) return;
		error = '';
		const index = $overlayPresets.findIndex((p) => p.id === preset.id);
		persist(removePreset($overlayPresets, preset.id));
		announcement = $t.overlayPresets.removed(preset.name);
		// The next preset's Remove, or the last one's, as in a list of chips.
		handFocus(() => {
			const buttons = listEl?.querySelectorAll<HTMLButtonElement>('.preset-remove');
			return buttons?.[Math.min(index, buttons.length - 1)] ?? opener;
		});
	}
</script>

<div class="overlay-presets" role="group" aria-label={$t.overlayPresets.heading}>
	{#if $overlayPresets.length > 0}
		<div class="preset-list" bind:this={listEl}>
			{#each $overlayPresets as preset (preset.id)}
				<div class="preset-chip">
					<button
						type="button"
						class="preset-apply"
						disabled={disabled || !desktop || busy}
						onclick={() => void apply(preset)}
					>
						{preset.name}
					</button>
					<button
						type="button"
						class="preset-remove"
						disabled={disabled || busy}
						aria-label={$t.overlayPresets.remove(preset.name)}
						onclick={() => remove(preset)}
					>
						<svg
							width="0.75rem"
							height="0.75rem"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="2"
							stroke-linecap="round"
							aria-hidden="true"
						>
							<path d="M6 6l12 12M18 6l-12 12" />
						</svg>
					</button>
				</div>
			{/each}
		</div>
	{/if}

	{#if adding}
		<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape puts the inline form away.) -->
		<form
			class="preset-form"
			onsubmit={(event) => {
				event.preventDefault();
				void saveCurrent();
			}}
			onkeydown={(event) => {
				if (event.key === 'Escape') {
					event.preventDefault();
					event.stopPropagation();
					closeForm();
				}
			}}
		>
			<label class="field" for="{idBase}-name">
				<span>{$t.overlayPresets.nameLabel}</span>
				<input
					id="{idBase}-name"
					bind:this={field}
					bind:value={name}
					type="text"
					maxlength={MAX_PRESET_NAME_LENGTH}
					placeholder={$t.overlayPresets.namePlaceholder}
					autocomplete="off"
					disabled={busy}
				/>
			</label>
			{#if full && !canSave && normalizePresetName(name)}
				<p class="hint">{$t.overlayPresets.limit(MAX_OVERLAY_PRESETS)}</p>
			{/if}
			<div class="actions">
				<ToolButton type="submit" variant="primary" size="sm" disabled={busy || !canSave}>
					{$t.overlayPresets.save}
				</ToolButton>
				<ToolButton variant="ghost" size="sm" disabled={busy} onclick={closeForm}>
					{$t.overlayPresets.cancel}
				</ToolButton>
			</div>
		</form>
	{:else if desktop}
		<ToolButton
			variant="ghost"
			size="sm"
			wide
			bind:element={opener}
			disabled={disabled || busy}
			onclick={() => void openForm()}
		>
			{$t.overlayPresets.saveCurrent}
		</ToolButton>
	{/if}

	{#if error}<p class="error" role="alert">{describeError(error, $t)}</p>{/if}
	<p class="sr-only" role="status">{announcement}</p>
</div>

<style>
	.overlay-presets {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		min-width: 0;
	}
	.preset-list {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.preset-chip {
		display: inline-flex;
		align-items: stretch;
		min-width: 0;
		max-width: 100%;
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-control);
		background: var(--surface-0);
	}
	.preset-chip:hover {
		border-color: var(--line-hover);
	}
	.preset-apply {
		min-height: var(--control-sm);
		padding: var(--space-1) var(--space-2);
		border: 0;
		background: transparent;
		color: var(--text-body);
		font-size: var(--type-small);
		line-height: var(--leading-tight);
		text-align: left;
		overflow-wrap: anywhere;
	}
	.preset-apply:hover:not(:disabled) {
		color: var(--accent-soft);
	}
	.preset-remove {
		display: grid;
		place-items: center;
		min-width: var(--control-sm);
		min-height: var(--control-sm);
		padding: 0 var(--space-1);
		border: 0;
		border-left: 1px solid var(--line);
		background: transparent;
		color: var(--text-muted);
	}
	.preset-remove:hover:not(:disabled) {
		color: var(--danger-soft);
	}
	.preset-form {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		padding: var(--space-3);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-0);
	}
	.field {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
		font-size: var(--type-small);
		color: var(--text-secondary);
	}
	.field input {
		font: inherit;
		min-height: var(--control-sm);
		color: var(--text-body);
		background: var(--surface-1);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-control);
		padding: var(--space-1) var(--space-2);
	}
	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}
	.hint {
		margin: 0;
		font-size: var(--type-caption);
		line-height: var(--leading-snug);
		color: var(--text-muted);
	}
	.error {
		margin: 0;
		font-size: var(--type-small);
		line-height: var(--leading-body);
		color: var(--danger-soft);
	}
</style>
