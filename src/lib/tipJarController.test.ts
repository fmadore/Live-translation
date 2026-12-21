import { describe, expect, it, vi } from 'vitest';
import { createTipJar } from './tipJarController.svelte';
import type { TipProduct, TipPurchaseOutcome, TipTier } from './types';

const SAMPLE_PRODUCTS: TipProduct[] = [
	{
		tier: 'small',
		productId: 'io.github.fmadore.live-translation.tip.small',
		displayPrice: '$1.99'
	},
	{
		tier: 'medium',
		productId: 'io.github.fmadore.live-translation.tip.medium',
		displayPrice: '$4.99'
	},
	{
		tier: 'large',
		productId: 'io.github.fmadore.live-translation.tip.large',
		displayPrice: '$9.99'
	}
];

describe('createTipJar', () => {
	it('stays hidden when the core reports tips unavailable (Windows, Linux, Mac DMG)', async () => {
		const listTips = vi.fn(() => Promise.resolve({ available: false, products: [] }));
		const jar = createTipJar({
			listTips,
			purchaseTip: () => Promise.resolve('cancelled')
		});
		await jar.load();
		expect(jar.available).toBe(false);
		expect(jar.products).toEqual([]);
		expect(listTips).toHaveBeenCalledTimes(1);
		jar.dispose();
	});

	it('hides silently if loading tips throws', async () => {
		const jar = createTipJar({
			listTips: () => Promise.reject(new Error('offline')),
			purchaseTip: () => Promise.resolve('cancelled')
		});
		await jar.load();
		expect(jar.available).toBe(false);
		expect(jar.products).toEqual([]);
		expect(jar.error).toBeNull();
		jar.dispose();
	});

	it('loads products and handles purchased, pending, cancelled and failed outcomes', async () => {
		let nextOutcome: () => Promise<TipPurchaseOutcome> = () => Promise.resolve('purchased');
		const purchased: TipTier[] = [];
		const jar = createTipJar({
			listTips: () => Promise.resolve({ available: true, products: SAMPLE_PRODUCTS }),
			purchaseTip: (tier) => {
				purchased.push(tier);
				return nextOutcome();
			}
		});
		await jar.load();
		expect(jar.available).toBe(true);
		expect(jar.products).toEqual(SAMPLE_PRODUCTS);

		await jar.purchase('small');
		expect(purchased).toEqual(['small']);
		expect(jar.status).toBe('thanks');
		expect(jar.error).toBeNull();
		expect(jar.busyTier).toBeNull();

		nextOutcome = () => Promise.resolve('pending');
		await jar.purchase('medium');
		expect(jar.status).toBe('pending');
		expect(jar.error).toBeNull();

		nextOutcome = () => Promise.resolve('cancelled');
		await jar.purchase('large');
		expect(jar.status).toBe('idle');
		expect(jar.error).toBeNull();

		nextOutcome = () =>
			Promise.reject({ id: 'error.tipPurchase', detail: 'storefront unavailable' });
		await jar.purchase('small');
		expect(jar.status).toBe('idle');
		expect(jar.error).toEqual({ id: 'error.tipPurchase', detail: 'storefront unavailable' });

		// Out-of-band Ask to Buy approval clears errors and shows thanks.
		jar.noteCompleted('medium');
		expect(jar.status).toBe('thanks');
		expect(jar.error).toBeNull();
		jar.dispose();
	});

	it('ignores a second purchase call while one is in flight', async () => {
		let resolvePurchase!: (value: 'purchased') => void;
		const purchaseTip = vi.fn(
			() =>
				new Promise<'purchased'>((resolve) => {
					resolvePurchase = resolve;
				})
		);
		const jar = createTipJar({
			listTips: () => Promise.resolve({ available: true, products: SAMPLE_PRODUCTS }),
			purchaseTip
		});
		await jar.load();

		const first = jar.purchase('small');
		expect(jar.busyTier).toBe('small');
		await jar.purchase('large');
		expect(purchaseTip).toHaveBeenCalledTimes(1);

		resolvePurchase('purchased');
		await first;
		expect(jar.busyTier).toBeNull();
		expect(jar.status).toBe('thanks');
		jar.dispose();
	});

	it('ignores late responses after dispose', async () => {
		let resolveLoad!: (value: { available: boolean; products: TipProduct[] }) => void;
		const jar = createTipJar({
			listTips: () =>
				new Promise((resolve) => {
					resolveLoad = resolve;
				}),
			purchaseTip: () => Promise.resolve('purchased')
		});
		const loading = jar.load();
		jar.dispose();
		resolveLoad({ available: true, products: SAMPLE_PRODUCTS });
		await loading;
		expect(jar.available).toBe(false);
	});
});
