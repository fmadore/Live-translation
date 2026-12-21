import { tick } from 'svelte';

/** Hand the keyboard on after an action that removes the control it was on: once the DOM has
 *  changed, focus `target` if focus was left with the page. Focus that has gone anywhere else
 *  meanwhile is left alone. */
export function handFocus(target: () => HTMLElement | null | undefined): void {
	void tick().then(() => {
		const held = document.activeElement;
		if (!held || held === document.body) target()?.focus();
	});
}
