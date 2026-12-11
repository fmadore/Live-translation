// Named overlay placement presets: one-click positions for an operator who moves captions
// between a projector, a laptop display, or top/bottom layouts during an event.
//
// Kept in localStorage like `overlayGeometry.ts` and `profiles.ts`: the core owns display
// clamping (`set_overlay_placement`) and current coordinates (`get_overlay_placement`), while
// the interface stores the operator's named positions.

import { writable } from 'svelte/store';
import { readStored, writeStored } from './persisted';
import { decodePlacement, type Placement } from './profiles';

export const OVERLAY_PRESETS_KEY = 'overlay.presets';
export const MAX_OVERLAY_PRESETS = 6;
export const MAX_PRESET_NAME_LENGTH = 40;

export interface OverlayPreset {
	id: string;
	name: string;
	placement: Placement;
}

/** Sanitize a preset label: single-line, trimmed, capped in length. */
export function normalizePresetName(raw: string): string {
	return raw.replace(/\s+/g, ' ').trim().slice(0, MAX_PRESET_NAME_LENGTH);
}

/** Decode stored presets defensively, dropping any malformed entry. */
export function decodePresets(raw: string | null): OverlayPreset[] {
	let data: unknown;
	try {
		data = JSON.parse(raw ?? '[]');
	} catch {
		return [];
	}
	if (!Array.isArray(data)) return [];
	const seenIds = new Set<string>();
	const seenNames = new Set<string>();
	const list: OverlayPreset[] = [];
	for (const entry of data) {
		if (!entry || typeof entry !== 'object') continue;
		const { id, name, placement } = entry as Record<string, unknown>;
		if (typeof id !== 'string' || !id || seenIds.has(id)) continue;
		if (typeof name !== 'string') continue;
		const cleanName = normalizePresetName(name);
		const rect = decodePlacement(placement);
		if (!cleanName || !rect) continue;
		const lower = cleanName.toLowerCase();
		if (seenNames.has(lower)) continue;
		seenIds.add(id);
		seenNames.add(lower);
		list.push({ id, name: cleanName, placement: rect });
	}
	return list.slice(0, MAX_OVERLAY_PRESETS);
}

/** Add a preset, or update an existing one with the same name (case-insensitively).
 *  Returns `null` when the name is empty or the list is already at capacity. */
export function upsertPreset(
	list: readonly OverlayPreset[],
	rawName: string,
	placement: Placement,
	id: string = crypto.randomUUID()
): { list: OverlayPreset[]; preset: OverlayPreset } | null {
	const name = normalizePresetName(rawName);
	if (!name) return null;
	const lower = name.toLowerCase();
	const existing = list.find((item) => item.name.toLowerCase() === lower);
	if (existing) {
		const updated: OverlayPreset = { ...existing, name, placement };
		return {
			preset: updated,
			list: list.map((item) => (item.id === existing.id ? updated : item))
		};
	}
	if (list.length >= MAX_OVERLAY_PRESETS) return null;
	const preset: OverlayPreset = { id, name, placement };
	return { preset, list: [...list, preset] };
}

export function removePreset(list: readonly OverlayPreset[], id: string): OverlayPreset[] {
	return list.filter((item) => item.id !== id);
}

function loadOverlayPresets(): OverlayPreset[] {
	return decodePresets(readStored(OVERLAY_PRESETS_KEY));
}

export function saveOverlayPresets(list: readonly OverlayPreset[]): void {
	writeStored(OVERLAY_PRESETS_KEY, JSON.stringify(list));
}

/** Shared across the live rail and Settings › Captions so both stay in sync. */
export const overlayPresets = writable<OverlayPreset[]>(loadOverlayPresets());
