import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { createTipJar } from './tipJarController.svelte';
import type { TipProduct } from './types';

const supportShownStore = vi.hoisted(() => {
	let value = true;
	const subs = new Set<(v: boolean) => void>();
	return {
		subscribe(fn: (v: boolean) => void) {
			subs.add(fn);
			fn(value);
			return () => subs.delete(fn);
		},
		set(next: boolean) {
			value = next;
			for (const fn of subs) fn(value);
		}
	};
});

vi.mock('./support', async () => {
	const actual = await vi.importActual<typeof import('./support')>('./support');
	return {
		...actual,
		supportShown: supportShownStore
	};
});

import AppCredit from './AppCredit.svelte';
import SettingsDialog from './SettingsDialog.svelte';

const SAMPLE_PRODUCTS: TipProduct[] = [
	{
		tier: 'small',
		productId: 'io.github.fmadore.live_translation.tip.small',
		displayPrice: '$1.99'
	}
];

afterEach(() => {
	cleanup();
	supportShownStore.set(true);
	vi.restoreAllMocks();
});

async function loadedJar() {
	const jar = createTipJar({
		listTips: () => Promise.resolve({ available: true, products: SAMPLE_PRODUCTS }),
		purchaseTip: () => Promise.resolve('purchased')
	});
	await jar.load();
	return jar;
}

describe('AppCredit and SettingsDialog Mac App Store tip jar integration', () => {
	it('shows Buy Me a Coffee outside the Mac App Store even if a tip jar is passed', async () => {
		supportShownStore.set(true);
		const jar = await loadedJar();
		const view = render(AppCredit, { props: { tipJar: jar, onOpenTips: vi.fn() } });
		expect(view.getByRole('link', { name: /Buy me a coffee/ })).toBeInTheDocument();
		expect(view.queryByRole('button', { name: /Leave a tip/ })).toBeNull();
		jar.dispose();
	});

	it('shows the quiet Leave a tip button in the Mac App Store credit line when tips load', async () => {
		supportShownStore.set(false);
		const jar = await loadedJar();
		const onOpenTips = vi.fn();
		const view = render(AppCredit, { props: { tipJar: jar, onOpenTips } });

		expect(view.queryByRole('link')).toBeNull();
		const button = view.getByRole('button', { name: 'Leave a tip…' });
		await fireEvent.click(button);
		expect(onOpenTips).toHaveBeenCalledTimes(1);
		jar.dispose();
	});

	it('shows only the author credit when StoreKit tips are unavailable in the Mac App Store', () => {
		supportShownStore.set(false);
		const jar = createTipJar({
			listTips: () => Promise.resolve({ available: false, products: [] }),
			purchaseTip: () => Promise.resolve('cancelled')
		});
		const view = render(AppCredit, { props: { tipJar: jar, onOpenTips: vi.fn() } });
		expect(view.getByText('Made by Frédérick Madore')).toBeInTheDocument();
		expect(view.queryByRole('button')).toBeNull();
		expect(view.queryByRole('link')).toBeNull();
		jar.dispose();
	});

	it('shows the tip jar in Settings › App when idle and hides it while a session runs', async () => {
		supportShownStore.set(false);
		const jar = await loadedJar();

		const idle = render(SettingsDialog, {
			props: {
				browserMode: false,
				tab: 'app',
				onHideWindow: vi.fn(),
				onClose: vi.fn(),
				tipJar: jar,
				sessionRunning: false,
				focusTips: true
			}
		});
		const tipButton = idle.getByRole('button', { name: /Small tip/ });
		expect(tipButton).toHaveFocus();
		cleanup();

		const running = render(SettingsDialog, {
			props: {
				browserMode: false,
				tab: 'app',
				onHideWindow: vi.fn(),
				onClose: vi.fn(),
				tipJar: jar,
				sessionRunning: true
			}
		});
		expect(running.queryByRole('button', { name: /Small tip/ })).toBeNull();
		jar.dispose();
	});
});
