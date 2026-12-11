import { describe, expect, it } from 'vitest';
import {
	decodePresets,
	MAX_OVERLAY_PRESETS,
	normalizePresetName,
	removePreset,
	upsertPreset,
	type OverlayPreset
} from './overlayPresets';

const RECT_A = { x: 100, y: 800, width: 1200, height: 220 };
const RECT_B = { x: 2000, y: 120, width: 1400, height: 260 };

describe('overlayPresets', () => {
	it('normalizes names and drops malformed stored entries', () => {
		expect(normalizePresetName('   Projector\n  bottom  ')).toBe('Projector bottom');
		expect(decodePresets('not json')).toEqual([]);
		expect(
			decodePresets(
				JSON.stringify([
					{ id: '1', name: 'Projector', placement: RECT_A },
					{ id: '1', name: 'Duplicate id', placement: RECT_B },
					{ id: '2', name: 'projector', placement: RECT_B },
					{ id: '3', name: '   ', placement: RECT_B },
					{ id: '4', name: 'Bad rect', placement: { x: 0 } }
				])
			)
		).toEqual([{ id: '1', name: 'Projector', placement: RECT_A }]);
	});

	it('adds, updates by case-insensitive name, caps at max, and removes presets', () => {
		let list: OverlayPreset[] = [];
		const added = upsertPreset(list, 'Projector bottom', RECT_A, 'p1');
		expect(added?.list).toHaveLength(1);
		list = added!.list;

		const updated = upsertPreset(list, 'projector bottom', RECT_B, 'ignored');
		expect(updated?.list).toEqual([{ id: 'p1', name: 'projector bottom', placement: RECT_B }]);
		list = updated!.list;

		for (let i = 2; i <= MAX_OVERLAY_PRESETS; i++) {
			list = upsertPreset(list, `Preset ${i}`, RECT_A, `p${i}`)!.list;
		}
		expect(list).toHaveLength(MAX_OVERLAY_PRESETS);
		expect(upsertPreset(list, 'One too many', RECT_A)).toBeNull();
		// Updating an existing name still succeeds at capacity.
		expect(upsertPreset(list, 'Preset 2', RECT_B)?.list).toHaveLength(MAX_OVERLAY_PRESETS);

		const remaining = removePreset(list, 'p1');
		expect(remaining).toHaveLength(MAX_OVERLAY_PRESETS - 1);
		expect(remaining.some((p) => p.id === 'p1')).toBe(false);
	});
});
