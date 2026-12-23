import { beforeEach, expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import SourceFallbackBanner from './SourceFallbackBanner.svelte';
import { setLocale } from './i18n';
import type { FallbackOffer } from './sourceFallback.svelte';
import type { Origin } from './types';

beforeEach(() => setLocale('en'));

function banner(
	offer: FallbackOffer,
	{
		origins = ['system'] as Origin[],
		switching = false,
		reconnecting = (_: Origin): boolean => false,
		reason = (_: Origin): string => ''
	} = {}
) {
	const onContinue = vi.fn();
	const onDismiss = vi.fn();
	const view = render(SourceFallbackBanner, {
		props: {
			offer,
			origins,
			from: () => 'gemini',
			reconnecting,
			reason,
			switching,
			onContinue,
			onDismiss
		}
	});
	return { view, onContinue, onDismiss };
}

const english: FallbackOffer = {
	to: 'whisper-translate',
	model: 'small',
	gpu: true,
	note: { kind: 'keepsEnglish' }
};

it('names its region and says which source stopped, on which engine', () => {
	const { view } = banner(english);
	expect(view.getByRole('region', { name: 'Continue the session' })).toBeInTheDocument();
	expect(view.getByText('System audio: Google Gemini stopped captioning.')).toBeInTheDocument();
	view.unmount();
});

it.each([
	[english, 'Continue with offline Whisper', 'Offline Whisper will keep translating into English.'],
	[
		{
			...english,
			to: 'whisper',
			model: 'turbo',
			note: { kind: 'modelCannotTranslate', model: 'turbo' }
		},
		'Continue in the spoken language',
		'Large v3 Turbo cannot translate: captions will continue in the spoken language.'
	],
	[
		{ ...english, to: 'whisper', note: { kind: 'cannotTranslate', language: 'fr' } },
		'Continue in the spoken language',
		'Offline Whisper cannot translate into French: captions will continue in the spoken language.'
	],
	[
		{
			...english,
			to: 'whisper',
			model: 'cohere-nano',
			note: { kind: 'cannotTranslate', language: 'de' }
		},
		'Continue in the spoken language',
		'Offline Cohere cannot translate into German: captions will continue in the spoken language.'
	]
] as [FallbackOffer, string, string][])(
	'says on the button what the room will read (%#)',
	(offer, name, description) => {
		const { view } = banner(offer);
		expect(view.getByRole('button', { name })).toHaveAccessibleDescription(description);
		view.unmount();
	}
);

it('has no line under the button for a transcription', () => {
	const { view } = banner({ ...english, to: 'whisper', note: null });
	expect(view.getByRole('button', { name: 'Continue with offline Whisper' })).not.toHaveAttribute(
		'aria-describedby'
	);
	view.unmount();
});

it('names Cohere when a Cohere model continues the run', () => {
	const { view } = banner({ ...english, to: 'whisper', model: 'cohere', note: null });
	expect(view.getByRole('button', { name: 'Continue with offline Cohere' })).toBeInTheDocument();
	view.unmount();
});

it('says both sources continue, and that one is still reconnecting', () => {
	const { view } = banner(english, {
		origins: ['microphone', 'system'],
		reconnecting: (origin) => origin === 'microphone'
	});
	expect(
		view.getByRole('button', { name: 'Continue with offline Whisper' })
	).toHaveAccessibleDescription(
		'Offline Whisper will keep translating into English. Both sources continue with it.'
	);
	expect(
		view.getByText(
			'Room mic: Google Gemini has been reconnecting for 30 seconds. It keeps trying until you choose.'
		)
	).toBeInTheDocument();
	view.unmount();
});

it('gives the reason in the same sentence, once for two sources that stopped alike', () => {
	const why = 'Google refused the API key';
	const one = banner(english, { reason: () => why });
	expect(
		one.view.getByText(`System audio: Google Gemini stopped captioning. ${why}.`)
	).toBeInTheDocument();
	one.view.unmount();

	const both = banner(english, { origins: ['microphone', 'system'], reason: () => why });
	expect(
		both.view.getByText(`Both sources: Google Gemini stopped captioning. ${why}.`)
	).toBeInTheDocument();
	expect(both.view.container.textContent?.match(/stopped captioning/g)).toHaveLength(1);
	// It says both already, so the button's line does not say it again.
	expect(
		both.view.getByRole('button', { name: 'Continue with offline Whisper' })
	).toHaveAccessibleDescription('Offline Whisper will keep translating into English.');
	both.view.unmount();

	const apart = banner(english, {
		origins: ['microphone', 'system'],
		reason: (origin) => (origin === 'system' ? why : '')
	});
	expect(apart.view.getByText('Room mic: Google Gemini stopped captioning.')).toBeInTheDocument();
	expect(apart.view.queryByText(/^Both sources:/)).toBeNull();
	apart.view.unmount();
});

it('cannot be pressed twice while it switches', () => {
	const { view } = banner(english, { switching: true });
	expect(view.getByRole('button', { name: 'Switching engine…' })).toBeDisabled();
	expect(view.getByRole('button', { name: 'Not now' })).toBeDisabled();
	view.unmount();
});

it('continues, or ends the held run with Not now', async () => {
	const { view, onContinue, onDismiss } = banner(english);
	await fireEvent.click(view.getByRole('button', { name: 'Continue with offline Whisper' }));
	expect(onContinue).toHaveBeenCalledOnce();
	await fireEvent.click(view.getByRole('button', { name: 'Not now' }));
	expect(onDismiss).toHaveBeenCalledOnce();
	view.unmount();
});
