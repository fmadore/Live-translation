<script lang="ts">
	import { handFocus } from '../focus';
	import ToolButton from './ToolButton.svelte';

	/** A destructive action that asks once before it acts: the first press turns the button into
	 *  its confirmation and shows Cancel beside it, the second press acts. The same button
	 *  element changes its name, so the keyboard stays where it was and a screen reader reads
	 *  the new name in place.
	 *
	 *  Controlled: the caller owns `confirming`, because what withdraws the question (another
	 *  row chosen, the selection changed) is the caller's business. */
	let {
		confirming,
		label,
		confirmLabel,
		cancelLabel,
		disabled = false,
		cancelDisabled = disabled,
		variant = 'default',
		idleVariant = variant,
		size = 'md',
		class: className = '',
		onask,
		onconfirm,
		oncancel
	}: {
		/** The question is showing: the next press acts. */
		confirming: boolean;
		label: string;
		confirmLabel: string;
		cancelLabel: string;
		disabled?: boolean;
		/** Cancel's own state; by default the same as the button's. */
		cancelDisabled?: boolean;
		variant?: 'default' | 'danger';
		/** Variant before the first press; defaults to `variant`. */
		idleVariant?: 'default' | 'ghost' | 'danger';
		size?: 'sm' | 'md' | 'lg';
		class?: string;
		/** The first press: ask. */
		onask: () => void;
		/** The second press: act. */
		onconfirm: () => void;
		oncancel: () => void;
	} = $props();

	let buttonEl = $state<HTMLButtonElement | null>(null);
</script>

<ToolButton
	variant={confirming ? variant : idleVariant}
	{size}
	class={className}
	bind:element={buttonEl}
	{disabled}
	onclick={() => (confirming ? onconfirm() : onask())}
>
	{confirming ? confirmLabel : label}
</ToolButton>{#if confirming}<ToolButton
		variant={idleVariant === 'ghost' ? 'ghost' : 'default'}
		{size}
		disabled={cancelDisabled}
		onclick={() => {
			oncancel();
			handFocus(() => buttonEl);
		}}
	>
		{cancelLabel}
	</ToolButton>{/if}
