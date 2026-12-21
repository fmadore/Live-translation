// Optional Mac App Store tip jar controller (issue #203, `src-tauri/src/tips.rs`).
//
// The core decides whether StoreKit tips exist at all (Mac App Store build only, when StoreKit
// can make payments and returns at least one product). Anywhere else — Windows, Linux, the
// direct Mac disk image, offline, or restricted payments — `load()` quietly leaves `available`
// false so the interface hides the tip jar without showing any error.

import { api } from './tauri';
import type { TipProduct, TipTier } from './types';

type TipPort = Pick<typeof api, 'listTips' | 'purchaseTip'>;

export type TipJar = ReturnType<typeof createTipJar>;

export type TipFeedbackStatus = 'idle' | 'thanks' | 'pending';

export function createTipJar(port: TipPort = api) {
	let available = $state(false);
	let products = $state.raw<TipProduct[]>([]);
	let busyTier = $state<TipTier | null>(null);
	let status = $state<TipFeedbackStatus>('idle');
	let error = $state<unknown>(null);
	let disposed = false;

	/** Load available tip products from StoreKit. Any failure hides the section silently. */
	async function load(): Promise<void> {
		try {
			const catalog = await port.listTips();
			if (disposed || !catalog) return;
			available = catalog.available && catalog.products.length > 0;
			products = available ? catalog.products : [];
		} catch {
			if (disposed) return;
			available = false;
			products = [];
		}
	}

	/** Start a StoreKit consumable purchase for one of the fixed tiers. */
	async function purchase(tier: TipTier): Promise<void> {
		if (disposed || busyTier !== null || !available) return;
		busyTier = tier;
		error = null;
		status = 'idle';
		try {
			const outcome = await port.purchaseTip(tier);
			if (disposed) return;
			if (outcome === 'purchased') {
				status = 'thanks';
			} else if (outcome === 'pending') {
				status = 'pending';
			}
			// `cancelled` leaves status at 'idle' with no error and nothing changed.
		} catch (e) {
			if (disposed) return;
			error = e;
			status = 'idle';
		} finally {
			if (!disposed) busyTier = null;
		}
	}

	/** Called when `tip-completed` arrives out of band (for example, an Ask to Buy approval). */
	function noteCompleted(_tier: TipTier): void {
		if (disposed) return;
		error = null;
		status = 'thanks';
	}

	function dispose(): void {
		disposed = true;
	}

	return {
		get available() {
			return available;
		},
		get products() {
			return products;
		},
		get busyTier() {
			return busyTier;
		},
		get status() {
			return status;
		},
		get error() {
			return error;
		},
		load,
		purchase,
		noteCompleted,
		dispose
	};
}
