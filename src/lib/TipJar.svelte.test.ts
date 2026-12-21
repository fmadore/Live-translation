import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import TipJar from './TipJar.svelte';
import { createTipJar } from './tipJarController.svelte';
import { setLocale } from './i18n';
import { mockTauri, type TauriMock } from './testing/tauriMock';
import type { TipProduct, TipPurchaseOutcome } from './types';

const SAMPLE_PRODUCTS: TipProduct[] = [
	{
		tier: 'small',
		productId: 'io.github.fmadore.live_translation.tip.small',
		displayPrice: '$1.99'
	},
	{
		tier: 'medium',
		productId: 'io.github.fmadore.live_translation.tip.medium',
		displayPrice: '$4.99'
	},
	{
		tier: 'large',
		productId: 'io.github.fmadore.live_translation.tip.large',
		displayPrice: '$9.99'
	}
];

let core: TauriMock | null = null;

afterEach(async () => {
	cleanup();
	await core?.dispose();
	core = null;
	setLocale('en');
	vi.restoreAllMocks();
});

async function readyJar(purchaseTip: (tier: string) => Promise<TipPurchaseOutcome>) {
	const jar = createTipJar({
		listTips: () => Promise.resolve({ available: true, products: SAMPLE_PRODUCTS }),
		purchaseTip
	});
	await jar.load();
	return jar;
}

describe('TipJar', () => {
	it('renders nothing when StoreKit tips are unavailable', () => {
		const jar = createTipJar({
			listTips: () => Promise.resolve({ available: false, products: [] }),
			purchaseTip: () => Promise.resolve('cancelled')
		});
		const view = render(TipJar, { props: { tipJar: jar } });
		expect(view.queryByRole('group')).toBeNull();
		jar.dispose();
	});

	it('shows the three tip tiers with StoreKit prices in EN, FR and DE', async () => {
		const jar = await readyJar(() => Promise.resolve('cancelled'));
		const view = render(TipJar, { props: { tipJar: jar } });

		const group = view.getByRole('group', { name: 'Support development' });
		const buttons = [...group.querySelectorAll('button')];
		expect(buttons).toHaveLength(3);
		expect(buttons.map((b) => b.textContent?.replace(/\s+/g, ' ').trim())).toEqual([
			'Small tip $1.99',
			'Medium tip $4.99',
			'Large tip $9.99'
		]);
		expect(view.getByText(/does not unlock additional features/)).toBeInTheDocument();

		setLocale('fr');
		await vi.waitFor(() => {
			expect(view.getByRole('group', { name: 'Soutenir le développement' })).toBeInTheDocument();
			expect(view.getByRole('button', { name: /Petit pourboire/ })).toBeInTheDocument();
		});

		setLocale('de');
		await vi.waitFor(() => {
			expect(view.getByRole('group', { name: 'Entwicklung unterstützen' })).toBeInTheDocument();
			expect(view.getByRole('button', { name: /Kleines Trinkgeld/ })).toBeInTheDocument();
		});
		jar.dispose();
	});

	it('disables buttons while StoreKit is open and announces thank-you on completion', async () => {
		let finish!: (outcome: TipPurchaseOutcome) => void;
		const jar = await readyJar(
			() =>
				new Promise<TipPurchaseOutcome>((resolve) => {
					finish = resolve;
				})
		);
		const view = render(TipJar, { props: { tipJar: jar } });

		const medium = view.getByRole('button', { name: /Medium tip/ });
		await fireEvent.click(medium);

		// Unavailable, but still holding the focus a disabled button would drop.
		expect(medium).toHaveAttribute('aria-disabled', 'true');
		expect(medium).toHaveAttribute('aria-busy', 'true');
		expect(medium).toHaveTextContent('Opening App Store…');
		const small = view.getByRole('button', { name: /Small tip/ });
		expect(small).toHaveAttribute('aria-disabled', 'true');
		await fireEvent.click(small);
		expect(jar.busyTier).toBe('medium');

		finish('purchased');
		await vi.waitFor(() => {
			expect(view.getByRole('status')).toHaveTextContent(
				'Thank you for supporting Live Translation & Subtitles.'
			);
		});
		expect(medium).not.toHaveAttribute('aria-disabled');
		jar.dispose();
	});

	it('shows pending status for Ask to Buy and clears on cancellation', async () => {
		let outcome: TipPurchaseOutcome = 'pending';
		const jar = await readyJar(() => Promise.resolve(outcome));
		const view = render(TipJar, { props: { tipJar: jar } });

		await fireEvent.click(view.getByRole('button', { name: /Small tip/ }));
		await vi.waitFor(() => {
			expect(view.getByRole('status')).toHaveTextContent(/Waiting for approval/);
		});

		// Later Ask to Buy approval completes via event.
		jar.noteCompleted('small');
		await vi.waitFor(() => {
			expect(view.getByRole('status')).toHaveTextContent(/Thank you/);
		});

		outcome = 'cancelled';
		await fireEvent.click(view.getByRole('button', { name: /Large tip/ }));
		await vi.waitFor(() => {
			expect(view.getByRole('status')).toHaveTextContent('');
		});
		expect(view.queryByRole('alert')).toBeNull();
		jar.dispose();
	});

	it('surfaces a StoreKit purchase failure in the active language', async () => {
		const jar = await readyJar(() =>
			Promise.reject({ id: 'error.tipPurchase', detail: 'payment sheet failed' })
		);
		const view = render(TipJar, { props: { tipJar: jar } });

		await fireEvent.click(view.getByRole('button', { name: /Small tip/ }));
		expect(await view.findByRole('alert')).toHaveTextContent(
			'The App Store could not complete the tip (payment sheet failed)'
		);

		setLocale('fr');
		await vi.waitFor(() => {
			expect(view.getByRole('alert')).toHaveTextContent(
				'L’App Store n’a pas pu finaliser le pourboire (payment sheet failed)'
			);
		});
		jar.dispose();
	});

	it('wires list_tips and purchase_tip over real Tauri IPC', async () => {
		core = mockTauri();
		core.handle('list_tips', () => ({ available: true, products: SAMPLE_PRODUCTS }));
		core.handle('purchase_tip', () => 'purchased');

		const jar = createTipJar();
		await jar.load();
		const view = render(TipJar, { props: { tipJar: jar } });

		await fireEvent.click(view.getByRole('button', { name: /Large tip/ }));
		await vi.waitFor(() => {
			expect(core!.callsTo('list_tips')).toHaveLength(1);
			expect(core!.callsTo('purchase_tip')).toEqual([{ tier: 'large' }]);
			expect(view.getByRole('status')).toHaveTextContent(/Thank you/);
		});
		jar.dispose();
	});
});
