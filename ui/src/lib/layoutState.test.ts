import { describe, expect, it } from 'vitest';
import type { Placement, Point } from './api';
import {
  addPlacement,
  gridFor,
  modeFor,
  removePlacement,
  seedPlacement,
  upsertPlacement,
} from './layoutState';

const rect = (w: number, h: number): Point[] => [
  { x: -w / 2, y: -h / 2 },
  { x: w / 2, y: -h / 2 },
  { x: w / 2, y: h / 2 },
  { x: -w / 2, y: h / 2 },
];

const p = (id: number, x: number, y: number, rot = 0): Placement => ({
  tool_id: id,
  x_mm: x,
  y_mm: y,
  rotation_deg: rot,
});

describe('upsertPlacement', () => {
  it('appends a tool that is not on the board', () => {
    expect(upsertPlacement([], p(1, 10, 10))).toEqual([p(1, 10, 10)]);
  });

  it('replaces the entry in place, keeping order', () => {
    const list = [p(1, 10, 10), p(2, 20, 20), p(3, 30, 30)];
    const out = upsertPlacement(list, p(2, 55, 66, 90));
    expect(out.map((q) => q.tool_id)).toEqual([1, 2, 3]);
    expect(out[1]).toEqual(p(2, 55, 66, 90));
    expect(list[1]).toEqual(p(2, 20, 20));
  });
});

describe('removePlacement', () => {
  it('drops the tool and leaves the rest in order', () => {
    expect(removePlacement([p(1, 1, 1), p(2, 2, 2)], 1)).toEqual([p(2, 2, 2)]);
  });

  it('removing an absent id leaves the same list', () => {
    const list = [p(1, 1, 1)];
    expect(removePlacement(list, 9)).toEqual(list);
  });
});

describe('seedPlacement', () => {
  it('centres on the grid, clamped to the inset', () => {
    expect(seedPlacement(1, { x: 3, y: 4 }, rect(40, 20), 2.6)).toEqual(p(1, 63, 84));
  });

  it('a tool wider than the interior is centred', () => {
    expect(seedPlacement(1, { x: 3, y: 4 }, rect(200, 20), 2.6).x_mm).toBe(63);
  });

  it('with no grid yet the placement starts at the origin (the fit will centre it)', () => {
    expect(seedPlacement(1, null, rect(40, 20), 2.6)).toEqual(p(1, 0, 0));
  });
});

describe('addPlacement', () => {
  const outlines = new Map<number, Point[]>([
    [1, rect(40, 20)],
    [2, rect(40, 20)],
  ]);

  it('places the first tool on the grid centre', () => {
    expect(addPlacement([], 1, rect(40, 20), outlines, { x: 3, y: 4 }, 2.6)).toEqual([p(1, 63, 84)]);
  });

  it('places the next tool just right of the group', () => {
    // 5 x 4 grid = 210 x 168: tool 1 spans x 43..83, the new one starts at 88 and is 40 wide
    const list = [p(1, 63, 84)];
    const out = addPlacement(list, 2, rect(40, 20), outlines, { x: 5, y: 4 }, 2.6);
    expect(out).toHaveLength(2);
    expect(out[1].x_mm).toBe(108);
    expect(out[1].y_mm).toBe(84);
    expect(out[1].rotation_deg).toBe(0);
  });

  it('does not clamp the new tool back into the old grid: the fit grows it instead', () => {
    // 3 x 4 grid = 126 wide: tool 1 at 63 spans 43..83; the new one goes to 83 + 5 + 20 = 108,
    // past the 123.4 keep-out clamp, so the following fit can widen the bin instead of
    // letting the new tool land on top of tool 1
    const list = [p(1, 63, 84)];
    const out = addPlacement(list, 2, rect(40, 20), outlines, { x: 3, y: 4 }, 2.6);
    expect(out[1].x_mm).toBe(108);
  });

  it('a tool already on the board is a no-op: the same list comes back', () => {
    const list = [p(1, 63, 84)];
    expect(addPlacement(list, 1, rect(40, 20), outlines, { x: 3, y: 4 }, 2.6)).toBe(list);
  });

  it('with no grid yet the first tool starts at the origin', () => {
    expect(addPlacement([], 1, rect(40, 20), outlines, null, 0)).toEqual([p(1, 0, 0)]);
  });
});

describe('gridFor', () => {
  it('a fit names no grid; a keep names the current one', () => {
    expect(gridFor('fit', { x: 3, y: 4 })).toBeNull();
    expect(gridFor('keep', { x: 3, y: 4 })).toEqual({ grid_x: 3, grid_y: 4 });
  });

  it('with no grid yet even a keep names none', () => {
    expect(gridFor('keep', null)).toBeNull();
  });
});

describe('modeFor', () => {
  it('a drag keeps the grid and a turn fits it', () => {
    expect(modeFor(p(1, 10, 10, 0), p(1, 40, 10, 0))).toBe('keep');
    expect(modeFor(p(1, 10, 10, 0), p(1, 10, 10, 90))).toBe('fit');
  });
});
