import { describe, expect, it } from 'vitest';
import type { Cut } from './api';
import { cutInToolFrame, cutOnPlane, placedPoints, placementFrame } from './layout';
import { regroup, toggleKey, transformItems, withGroups, type PlaneItems } from './selection';

const hole: Cut = { x: 30, y: 20, radius: 5, shape: 'circle', rotation: 0 };
const items: PlaneItems = {
  placements: [{ tool_id: 1, x_mm: 10, y_mm: 20, rotation_deg: 0 }],
  channels: [hole, { ...hole, pinned_to: 1 }],
  labels: [],
};

describe('grouping', () => {
  const grouped = regroup(items, new Set(['t1', 'c0']), true);

  it('picks the whole group from one member, and drops it again', () => {
    expect([...withGroups(grouped, ['c0'])].sort()).toEqual(['c0', 't1']);
    expect([...toggleKey(grouped, new Set(['t1', 'c0']), 'c0')]).toEqual([]);
  });

  it('ungroups', () => {
    const apart = regroup(grouped, new Set(['t1', 'c0']), false);
    expect([...withGroups(apart, ['c0'])]).toEqual(['c0']);
  });
});

describe('transformItems', () => {
  it('turns and resizes the pick about the centre, taking pinned channels along', () => {
    const out = transformItems(items, new Set(['t1']), { x: 20, y: 20 }, { deg: 180, scale: 2 });
    expect(out.placements[0].x_mm).toBeCloseTo(40, 6);
    expect(out.placements[0].scale).toBe(2);
    expect(out.channels[0]).toBe(items.channels[0]);
    expect(out.channels[1].x).toBeCloseTo(0, 6);
    expect(out.channels[1].radius).toBe(10);
  });
});

describe('a resized placement', () => {
  const outline = [
    { x: 0, y: 0 },
    { x: 10, y: 0 },
    { x: 10, y: 4 },
    { x: 0, y: 4 },
  ];
  const p = { tool_id: 1, x_mm: 50, y_mm: 50, rotation_deg: 0, scale: 2 };

  it('grows about its centre, finger holes with it, and maps a hole back', () => {
    expect(placedPoints(outline, p)[0]).toEqual({ x: 40, y: 46 });
    const frame = placementFrame(outline, p);
    const on = cutOnPlane({ ...hole, x: 5, y: 2 }, frame);
    expect([on.x, on.y, on.radius]).toEqual([50, 50, 10]);
    expect(cutInToolFrame(on, frame).radius).toBe(5);
  });
});
