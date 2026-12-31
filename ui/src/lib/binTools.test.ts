import { describe, expect, it } from 'vitest';
import type { Placement, Point } from './api';
import {
  activeForPlacements,
  addToolToBoard,
  buildToolRows,
  flushBinWrites,
  hasOutline,
  isToolInBin,
  queueBinWrite,
  removeToolFromBoard,
  seedNewBinPlacements,
  startFromNewBin,
  startFromSavedBin,
  toolFromTemplate,
} from './binTools';

const rect = (w: number, h: number): Point[] => [
  { x: -w / 2, y: -h / 2 },
  { x: w / 2, y: -h / 2 },
  { x: w / 2, y: h / 2 },
  { x: -w / 2, y: h / 2 },
];

const p = (tool_id: number, x_mm = 42, y_mm = 42, rotation_deg = 0): Placement => ({
  tool_id,
  x_mm,
  y_mm,
  rotation_deg,
});

const outlines = new Map<number, Point[]>([
  [1, rect(40, 20)],
  [2, rect(50, 24)],
  [3, rect(30, 18)],
  [4, [{ x: 0, y: 0 }]],
]);

const tools = [
  { id: 1, name: 'pliers', outline: rect(40, 20) },
  { id: 2, name: 'driver', outline: rect(50, 24) },
  { id: 3, name: 'knife', outline: rect(30, 18) },
  { id: 4, name: 'bare', outline: [] as Point[] },
];

const grid = { x: 3, y: 4 };

describe('Tools section rows', () => {
  it('lists only outlined tools and separates placed from active state', () => {
    expect(hasOutline(tools[0])).toBe(true);
    expect(hasOutline(tools[3])).toBe(false);
    expect(
      buildToolRows(tools, [p(1), p(2)], 2).map((r) => ({
        id: r.tool.id,
        placed: r.placed,
        active: r.active,
      })),
    ).toEqual([
      { id: 1, placed: true, active: false },
      { id: 2, placed: true, active: true },
      { id: 3, placed: false, active: false },
    ]);
  });

  it.each([
    ['tick unplaced keeps active', [p(1, 63, 84)], 2, 1, grid, false, 'fit', [1, 2], 1],
    ['tick onto empty activates', [], 2, 1, null, false, 'fit', [2], 2],
    ['tick placed is noop', [p(1, 40, 84)], 1, 1, grid, false, 'noop', [1], 1],
    ['click placed activates only', [p(1, 40, 84), p(2, 95, 84)], 2, 1, grid, true, 'activate', [1, 2], 2],
    ['click unplaced fits and activates', [p(1, 40, 84)], 3, 1, grid, true, 'fit', [1, 3], 3],
    ['tick bare tool is noop', [p(1, 40, 84)], 4, 1, grid, false, 'noop', [1], 1],
    ['click bare tool is noop', [p(1, 40, 84)], 4, 1, grid, true, 'noop', [1], 1],
  ] as const)(
    'addToolToBoard: %s',
    (_label, current, toolId, activeId, g, activate, kind, expectedIds, expectedActive) => {
      const res = addToolToBoard([...current], toolId, activeId, outlines, g, 2.6, activate);
      expect(res.kind).toBe(kind);
      expect(res.placements.map((q) => q.tool_id)).toEqual(expectedIds);
      expect(res.activeId).toBe(expectedActive);
      if (kind === 'activate') expect(res.placements).toEqual(current);
    },
  );
});

describe('Removal and undo active selection', () => {
  it.each([
    ['remove active shifts to remaining', [p(1, 40, 84), p(2, 95, 84), p(3, 140, 84)], 2, 2, 'fit', [1, 3], 1],
    ['remove non-active keeps active', [p(1, 40, 84), p(2, 95, 84)], 1, 2, 'fit', [2], 2],
    ['remove last discards board', [p(2, 42, 42)], 2, 2, 'discard', [], 2],
    ['remove unplaced is noop', [p(1, 40, 84)], 3, 1, 'noop', [1], 1],
  ] as const)(
    'removeToolFromBoard: %s',
    (_label, current, toolId, activeId, kind, expectedIds, expectedActive) => {
      const res = removeToolFromBoard([...current], toolId, activeId);
      expect(res.kind).toBe(kind);
      expect(res.placements.map((q) => q.tool_id)).toEqual(expectedIds);
      expect(res.activeId).toBe(expectedActive);
      if (kind === 'fit') expect(isToolInBin(res.placements, res.activeId!)).toBe(true);
    },
  );

  it.each([
    [[p(1), p(2)], 2, 2],
    [[p(1)], 2, 1],
    [[], 2, 2],
  ] as const)('activeForPlacements(%j, %s) -> %s', (placed, activeId, expected) => {
    expect(activeForPlacements([...placed], activeId)).toBe(expected);
  });
});

describe('Home entry and write queue', () => {
  it.each([
    [[2, 3], tools, { kind: 'new', toolIds: [2, 3], activeId: 2 }],
    [[1], tools, { kind: 'new', toolIds: [1], activeId: 1 }],
    [[], tools, { kind: 'new', toolIds: [], activeId: 1 }],
    [[4], tools, { kind: 'new', toolIds: [], activeId: 1 }],
    [[], [], null],
  ] as const)('startFromNewBin(%j)', (picked, list, expected) => {
    expect(startFromNewBin([...picked], [...list])).toEqual(expected);
  });

  it.each([
    [[], []],
    [[1], [1]],
    [[1, 2], [1, 2]],
    [[4, 2], [2]],
  ] as const)('seedNewBinPlacements(%j)', (ids, expected) => {
    expect(seedNewBinPlacements([...ids], outlines, 2.6).map((q) => q.tool_id)).toEqual(expected);
  });

  it.each([
    [{ id: 9, placements: [p(4), p(2), p(3)] }, [{ id: 2 }, { id: 3 }], { kind: 'saved', binId: 9, toolId: 2 }],
    [{ id: 9, placements: [p(99)] }, [{ id: 2 }], null],
  ] as const)('startFromSavedBin', (bin, list, expected) => {
    expect(startFromSavedBin({ id: bin.id, placements: [...bin.placements] }, [...list])).toEqual(
      expected,
    );
  });

  it('serialises bin writes and lets readers await in-flight flushes across mounts', async () => {
    const events: string[] = [];
    let releaseFirst!: () => void;
    const gate = new Promise<void>((resolve) => {
      releaseFirst = resolve;
    });
    const w1 = queueBinWrite(async () => {
      events.push('w1:start');
      await gate;
      events.push('w1:done');
    });
    const w2 = queueBinWrite(async () => {
      events.push('w2:done');
    });
    const reader = flushBinWrites().then(() => {
      events.push('read');
    });
    releaseFirst();
    await Promise.all([w1, w2, reader]);
    expect(events).toEqual(['w1:start', 'w1:done', 'w2:done', 'read']);
  });
});

describe('toolFromTemplate', () => {
  const knife = {
    id: 1,
    name: 'knife',
    thickness_mm: 4,
    stations: [{ u: 10, thickness_mm: 4 }],
    outline: [{ x: 1, y: 2 }],
    smoothed: false,
    smooth_level: 0.5,
    finger_holes: [{ x: 2, y: 0, radius: 5, shape: 'circle' as const, rotation: 0 }],
  };

  it('resizes the shape, not the thickness, and picks a free name', () => {
    const small = toolFromTemplate(knife, 0.5, [knife, { name: 'Knife 50%' }]);
    expect(small.name).toBe('knife 50% 2');
    expect(small.outline).toEqual([{ x: 0.5, y: 1 }]);
    expect(small.stations).toEqual([{ u: 5, thickness_mm: 4 }]);
    expect([small.finger_holes[0].x, small.finger_holes[0].radius, small.thickness_mm]).toEqual([1, 2.5, 4]);
    expect(toolFromTemplate(knife, 1, [knife]).name).toBe('knife copy');
  });
});
