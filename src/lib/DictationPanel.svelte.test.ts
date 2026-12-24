// What the dictation panel says of a text the clipboard refused while a newer one is shown.

import { fireEvent, render, screen } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';
import DictationPanel from './DictationPanel.svelte';
import { createDictationController } from './dictationController.svelte';
import { en, locale } from './i18n';
import type { Caption } from './types';

const said = (text: string): Caption => ({
	turnId: 1,
	text,
	sourceText: '',
	final: true,
	origin: 'microphone',
	startMs: 0,
	endMs: 900
});

it('says that an earlier text still waits, and shows it once the newer one is dismissed', async () => {
	locale.set('en');
	const writeClipboard = vi.fn().mockRejectedValueOnce(new Error('in use')).mockResolvedValue(null);
	const dictation = createDictationController({ writeClipboard, cleanSpeech: () => false });
	render(DictationPanel, { props: { dictation } });
	const dictate = async (text: string) => {
		dictation.begin();
		dictation.noteCaption(said(text));
		await dictation.finish(true);
	};

	await dictate('The first note.');
	expect(await screen.findByText('The first note.')).toBeInTheDocument();
	expect(screen.queryByText(en.dictation.earlierWaits)).toBeNull();

	await dictate('The second note.');
	expect(await screen.findByText('The second note.')).toBeInTheDocument();
	expect(screen.getByText(en.dictation.earlierWaits)).toBeInTheDocument();
	expect(screen.getByRole('status')).toHaveTextContent(
		`${en.dictation.copied}. ${en.dictation.earlierWaits}`
	);

	await fireEvent.click(screen.getByRole('button', { name: en.dictation.dismiss }));
	expect(screen.getByText('The first note.')).toBeInTheDocument();
	expect(screen.queryByText(en.dictation.earlierWaits)).toBeNull();
	dictation.dispose();
});
