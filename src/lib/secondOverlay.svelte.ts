// The second caption overlay, on a display of its own: whether there is one, where it goes, which
// caption language it shows and whether it is being moved. The core decides which display is free
// for it (`placement/second.rs`) and takes it away while none is. This window says when to look
// again, remembers where the operator left it, and tells both overlays which language is theirs.
//
// Off, as it is until the operator switches it on, there is no second window and none of this does
// anything.

import { get } from 'svelte/store';
import { readFit } from './captionLayout';
import { asStatus } from './errors';
import { loadGeometry, rememberPlacement, SECOND_GEOMETRY_KEY } from './overlayGeometry';
import {
	options,
	secondOverlay,
	secondOverlayLanguages,
	statusMessage,
	trackEngines
} from './stores';
import type { SecondLanguages } from './preferences';
import type { Placement } from './profiles';
import type { api } from './tauri';
import { secondCaptionLanguageOf } from './types';
import type { Lane, OverlayConfig, OverlayFit, OverlayStateMsg } from './types';

type OverlayPort = Pick<
	typeof api,
	'displayLayout' | 'getOverlayPlacement' | 'setOverlayClickThrough' | 'setSecondOverlay'
>;

/** `push` sends both overlays their configuration; `show` puts hidden ones back on the screen. */
export function createSecondOverlay(
	port: OverlayPort,
	{ push, show }: { push: () => void; show: () => Promise<void> }
) {
	/** Switched on, but no display is free for it: no overlay until another one is connected. */
	let waiting = $state(false);
	let moving = $state(false);
	let fit = $state<OverlayFit | null>(null);
	/** Its own exits from move mode this window has heard of; see `OverlayConfig.moveExitsSeen`. */
	let exitsSeen = 0;
	let settling: Promise<unknown> = Promise.resolve();

	/** Make the core follow the setting, one change at a time, and once `placed`: this overlay goes
	 *  where the first one is not. */
	function settle(placed: Promise<void> = Promise.resolve()): Promise<void> {
		const settled = Promise.all([settling, placed]).then(async () => {
			const on = get(secondOverlay);
			try {
				const place = await port.setSecondOverlay(on, on ? await leftAt() : null, moving);
				waiting = on && place === null;
			} catch (e) {
				waiting = on;
				statusMessage.set(asStatus(e));
			}
			// No window: nothing to place or to say of its captions, and the next one counts its
			// exits from move mode from the start.
			if (waiting || !on) {
				moving = false;
				fit = null;
				exitsSeen = 0;
			}
			push();
		});
		settling = settled;
		return settled;
	}

	/** Where the operator left it on the displays that are connected now. While it is being moved
	 *  the core looks where it is, and knows whether a display went and the system moved it. */
	async function leftAt(): Promise<Placement | null> {
		const layout = await port.displayLayout();
		const here = loadGeometry(SECOND_GEOMETRY_KEY).find((entry) => entry.layout === layout);
		return here?.placement ?? null;
	}

	/** Hidden by the core, as `leaveHiddenMoveMode` has it for the first one. */
	async function leaveMoveMode() {
		if (!moving) return;
		moving = false;
		push();
		await port
			.setOverlayClickThrough(true, true)
			.catch((e: unknown) => statusMessage.set(asStatus(e)));
	}

	async function toggleMove() {
		await settling;
		// Its display has gone, or it was switched off, meanwhile.
		if (waiting || !get(secondOverlay)) return;
		const next = !moving;
		try {
			await show();
			await port.setOverlayClickThrough(!next, true);
		} catch (e) {
			statusMessage.set(asStatus(e));
			return;
		}
		moving = next;
		push();
		if (!next) await settle(rememberPlacement(port, true));
	}

	/** One caption language to each display, when that is the choice: the first overlay's lane and
	 *  the second's. Not while the second one has no display, whose language the room would miss,
	 *  nor while a source is continued with Whisper, which writes only one: the other display would
	 *  stay blank. */
	function lanes(): [Lane, Lane] | [] {
		const choice = get(secondOverlayLanguages);
		if (choice === 'both' || waiting) return [];
		const setup = get(options);
		const engines = [setup.provider, ...Object.values(get(trackEngines))];
		if (!engines.every((provider) => secondCaptionLanguageOf({ ...setup, provider }))) return [];
		return choice === 'each' ? [0, 1] : [1, 0];
	}

	return {
		get waiting() {
			return waiting;
		},
		get moving() {
			return moving;
		},
		get fit() {
			return fit;
		},
		setOn(on: boolean): Promise<void> {
			secondOverlay.set(on);
			return settle();
		},
		setLanguages(choice: SecondLanguages) {
			secondOverlayLanguages.set(choice);
			push();
		},
		/** Find its place again: the first overlay has been placed, or the displays have changed. */
		arrange(placed?: Promise<void>): void {
			if (get(secondOverlay)) void settle(placed);
		},
		toggleMove,
		leaveMoveMode,
		/** What the second overlay says of itself. */
		applyState(msg: OverlayStateMsg) {
			if (typeof msg.moveExits === 'number' && Number.isInteger(msg.moveExits))
				exitsSeen = msg.moveExits;
			if (msg.interactive === false) moving = false;
			if (msg.placed === true) void settle(rememberPlacement(port, true));
			if (msg.fit !== undefined) fit = readFit(msg.fit);
		},
		/** What the overlays are told besides what is the same for both. */
		config(): Pick<OverlayConfig, 'lane' | 'second'> {
			if (!get(secondOverlay)) return {};
			const [lane, other] = lanes();
			return { lane, second: { interactive: moving, moveExitsSeen: exitsSeen, lane: other } };
		}
	};
}
