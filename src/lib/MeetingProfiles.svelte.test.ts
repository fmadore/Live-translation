import { beforeEach, expect, it, vi } from 'vitest';
import { render, fireEvent, waitFor } from '@testing-library/svelte';
import { get } from 'svelte/store';
import MeetingProfiles from './MeetingProfiles.svelte';
import { api } from './tauri';
import { createOverlayController } from './overlayController.svelte';
import { options, overlayFontSize, overlayPace } from './stores';
import { PROFILES_KEY } from './profiles';
import { OVERLAY_GEOMETRY_KEY } from './overlayGeometry';
import { blockStorage } from './testing/storage';
import { operatorContextMap } from './operatorContext';
import { locale } from './i18n';
vi.mock('./tauri', () => ({
	isTauri: () => true,
	api: {
		getOverlayPlacement: vi.fn(),
		setOverlayPlacement: vi.fn(),
		displayLayout: vi.fn(),
		listMicrophones: vi.fn(),
		listOutputs: vi.fn(),
		setOverlayConfig: vi.fn()
	}
}));
beforeEach(() => {
	localStorage.removeItem(PROFILES_KEY);
	localStorage.removeItem(OVERLAY_GEOMETRY_KEY);
	vi.mocked(api.getOverlayPlacement).mockResolvedValue({ x: 0, y: 0, width: 900, height: 240 });
	vi.mocked(api.setOverlayPlacement).mockResolvedValue();
	vi.mocked(api.displayLayout).mockResolvedValue('0,0 1920x1080 100%');
	vi.mocked(api.listMicrophones).mockResolvedValue([]);
	vi.mocked(api.listOutputs).mockResolvedValue([]);
	vi.mocked(api.setOverlayConfig).mockResolvedValue();
});
it('saves and reloads setup, revalidates missing devices and excludes old process ids', async () => {
	const overlay = createOverlayController();
	vi.spyOn(overlay, 'initialize').mockImplementation(() => {});
	options.set({
		source: 'both',
		mode: 'translate',
		targetLanguage: 'fr',
		provider: 'gemini',
		micDeviceId: 'missing',
		systemCapture: { kind: 'application', process: { pid: 3, createdAt: 'old' } }
	});
	overlayFontSize.set(52);
	overlayPace.set('steady');
	const loaded = vi.fn().mockResolvedValue(undefined);
	const busy = vi.fn();
	const view = render(MeetingProfiles, {
		props: { locked: false, onLoaded: loaded, onBusy: busy },
		context: operatorContextMap({ overlay })
	});
	// Empty state offers a quiet Save trigger instead of an empty select box.
	expect(view.queryByRole('combobox')).toBeNull();
	await fireEvent.click(view.getByRole('button', { name: 'Save current setup…' }));
	await fireEvent.input(view.getByLabelText('Profile name'), { target: { value: 'Lecture hall' } });
	await fireEvent.click(view.getByText('Save current setup'));
	await waitFor(() => expect(view.getByText('Profile saved.')).toBeTruthy());
	expect(
		JSON.parse(localStorage.getItem(PROFILES_KEY)!)[0].options.systemCapture.process
	).toBeNull();
	// Once a profile exists, selecting it in the combobox loads it in one step.
	overlayFontSize.set(30);
	overlayPace.set('immediate');
	await fireEvent.change(view.getByRole('combobox', { name: /^Meeting profiles/ }), {
		target: { value: JSON.parse(localStorage.getItem(PROFILES_KEY)!)[0].id }
	});
	await waitFor(() => expect(loaded).toHaveBeenCalledOnce());
	expect(get(overlayFontSize)).toBe(52);
	expect(get(overlayPace)).toBe('steady');
	expect(get(options).micDeviceId).toBeNull();
	expect(api.setOverlayPlacement).toHaveBeenCalledWith({ x: 0, y: 0, width: 900, height: 240 });
	// Loading a profile places the overlay as explicitly as move mode does, so the next launch
	// on these displays reopens it there.
	expect(JSON.parse(localStorage.getItem(OVERLAY_GEOMETRY_KEY)!)).toEqual([
		{ layout: '0,0 1920x1080 100%', placement: { x: 0, y: 0, width: 900, height: 240 } }
	]);
	expect(view.getByText(/An audio device is unavailable/)).toBeTruthy();
	// Update current profile overwrites saved settings in place.
	overlayFontSize.set(44);
	await fireEvent.click(view.getByRole('button', { name: 'Manage profiles: Lecture hall' }));
	await fireEvent.click(view.getByText('Update with current setup'));
	await waitFor(() =>
		expect(JSON.parse(localStorage.getItem(PROFILES_KEY)!)[0].appearance.fontSize).toBe(44)
	);
	await fireEvent.click(view.getByRole('button', { name: 'Manage profiles: Lecture hall' }));
	await fireEvent.click(view.getByText('Rename'));
	await fireEvent.input(view.getByLabelText('Profile name'), { target: { value: 'Seminar room' } });
	await fireEvent.click(view.getByText('Save name'));
	await waitFor(() =>
		expect(JSON.parse(localStorage.getItem(PROFILES_KEY)!)[0].name).toBe('Seminar room')
	);
	await fireEvent.click(view.getByText('Delete profile'));
	expect(JSON.parse(localStorage.getItem(PROFILES_KEY)!)).toHaveLength(1);
	await fireEvent.click(view.getByText('Delete permanently'));
	await waitFor(() => expect(JSON.parse(localStorage.getItem(PROFILES_KEY)!)).toHaveLength(0));
	view.unmount();
});

// A live region inserted together with its text is often missed (review A1), and a notice
// kept as a finished sentence stayed in the old language (review A2).
it('keeps its status in the DOM from the start and words it in the current language', async () => {
	locale.set('en');
	const view = render(MeetingProfiles, {
		props: { locked: false, onLoaded: vi.fn(), onBusy: vi.fn() },
		context: operatorContextMap({ overlay: createOverlayController() })
	});
	const status = view.getByRole('status');
	expect(status.textContent).toBe('');
	expect(status.matches('.live-slot:empty')).toBe(true);
	await fireEvent.click(view.getByRole('button', { name: 'Save current setup…' }));
	await fireEvent.input(view.getByLabelText('Profile name'), { target: { value: 'Hall' } });
	await fireEvent.click(view.getByText('Save current setup'));
	await waitFor(() => expect(status).toHaveTextContent('Profile saved.'));
	expect(view.getByRole('status')).toBe(status);
	locale.set('fr');
	await waitFor(() => expect(status).toHaveTextContent('Profil enregistré.'));
	locale.set('en');
	view.unmount();
});

// WCAG 2.5.3: the picker's visible label is "Meeting profiles", and it used to be named
// "Choose a profile" instead, so "click Meeting profiles" in voice control found nothing.
it('names the profile picker by its visible label once a profile exists', async () => {
	const view = render(MeetingProfiles, {
		props: { locked: false, onLoaded: vi.fn(), onBusy: vi.fn() },
		context: operatorContextMap({ overlay: createOverlayController() })
	});
	await fireEvent.click(view.getByRole('button', { name: 'Save current setup…' }));
	await fireEvent.input(view.getByLabelText('Profile name'), { target: { value: 'Room A' } });
	await fireEvent.click(view.getByText('Save current setup'));
	await waitFor(() => expect(view.getByRole('combobox')).toHaveAccessibleName(/^Meeting profiles/));
	view.unmount();
});

// D20: the list was read straight from localStorage as the rail mounted, so blocked site data
// threw while the operator window was being built.
it('mounts, and keeps a saved profile for the run, when storage refuses access', async () => {
	const restore = blockStorage();
	try {
		const view = render(MeetingProfiles, {
			props: { locked: false, onLoaded: vi.fn(), onBusy: vi.fn() },
			context: operatorContextMap({ overlay: createOverlayController() })
		});
		await fireEvent.click(view.getByRole('button', { name: 'Save current setup…' }));
		await fireEvent.input(view.getByLabelText('Profile name'), { target: { value: 'Atrium' } });
		await fireEvent.click(view.getByText('Save current setup'));
		await waitFor(() => expect(view.getByText('Profile saved.')).toBeTruthy());
		expect(view.getByRole('option', { name: 'Atrium' })).toBeInTheDocument();
		view.unmount();
	} finally {
		restore();
	}
});
