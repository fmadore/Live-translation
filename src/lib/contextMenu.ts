// The browser's own right-click menu, kept where it helps and refused elsewhere.
//
// Over text that can be edited or is selected it offers Cut, Copy and Paste. Anywhere else it
// is the menu of a web page, and its Reload throws away the window mid-session: the transcript
// shown so far and the Stop button, while the session goes on. Windows' reload keys (F5,
// Ctrl+R) are switched off beside it, in `tauri.conf.json`.

/** Fields the menu can cut from and paste into; a checkbox or a slider has only the page's. */
const EDITABLE =
	'textarea, [contenteditable], ' +
	'input:not([type=checkbox], [type=radio], [type=range], [type=color], [type=button])';

function helps({ target, clientX: x, clientY: y }: MouseEvent): boolean {
	if (target instanceof Element && target.closest(EDITABLE)) return true;
	const selection = getSelection();
	if (!selection?.rangeCount) return false;
	// On the selected words themselves: beside them the menu is the page's again.
	return [...selection.getRangeAt(0).getClientRects()].some(
		(r) => x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
	);
}

/** `oncontextmenu` for a whole window. */
export function limitContextMenu(event: MouseEvent): void {
	// `npm run dev` keeps it: Inspect is in that menu.
	if (!import.meta.env.DEV && !helps(event)) event.preventDefault();
}
