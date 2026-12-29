import { describe, expect, it } from 'vitest';
import {
  GRID_PITCH_MM,
  clampPlacement,
  dragPlacement,
  gridCentre,
  gridMm,
  halfExtent,
  normaliseDegrees,
  outlineCentre,
  parseGrid,
  placedPoints,
  planeCursor,
  turnPlacement,
  type Placement,
} from './layout';

const rect = (w: number, h: number) => [
  { x: -w / 2, y: -h / 2 },
  { x: w / 2, y: -h / 2 },
  { x: w / 2, y: h / 2 },
  { x: -w / 2, y: h / 2 },
];

describe('parseGrid', () => {
  it('reads the API header as two numbers', () => {
    expect(parseGrid('3x4')).toEqual({ x: 3, y: 4 });
    expect(parseGrid(' 2x1 ')).toEqual({ x: 2, y: 1 });
  });

  it('refuses what is not a grid', () => {
    expect(parseGrid(null)).toBeNull();
    expect(parseGrid('')).toBeNull();
    expect(parseGrid('abc')).toBeNull();
    expect(parseGrid('0x3')).toBeNull();
  });
});

describe('gridMm and gridCentre', () => {
  it('sizes the plane from the grid and the pitch', () => {
    expect(GRID_PITCH_MM).toBe(42);
    expect(gridMm({ x: 3, y: 4 })).toEqual({ width: 126, height: 168 });
    expect(gridCentre({ x: 3, y: 4 })).toEqual({ x: 63, y: 84 });
  });
});

describe('placedPoints', () => {
  const p: Placement = { tool_id: 1, x_mm: 63, y_mm: 84, rotation_deg: 0 };

  it('places an outline centred on the placement', () => {
    const pts = placedPoints(rect(40, 20), p);
    const c = outlineCentre(pts);
    expect(c.x).toBeCloseTo(63, 6);
    expect(c.y).toBeCloseTo(84, 6);
    expect(Math.max(...pts.map((q) => q.x)) - Math.min(...pts.map((q) => q.x))).toBeCloseTo(40, 6);
    expect(Math.max(...pts.map((q) => q.y)) - Math.min(...pts.map((q) => q.y))).toBeCloseTo(20, 6);
  });

  it('a quarter turn swaps the drawn extents and keeps the centre', () => {
    const pts = placedPoints(rect(40, 20), { ...p, rotation_deg: 90 });
    const c = outlineCentre(pts);
    expect(c.x).toBeCloseTo(63, 6);
    expect(c.y).toBeCloseTo(84, 6);
    expect(Math.max(...pts.map((q) => q.x)) - Math.min(...pts.map((q) => q.x))).toBeCloseTo(20, 6);
    expect(Math.max(...pts.map((q) => q.y)) - Math.min(...pts.map((q) => q.y))).toBeCloseTo(40, 6);
  });
});

describe('turns and drags', () => {
  const p: Placement = { tool_id: 1, x_mm: 42, y_mm: 21, rotation_deg: 0 };

  it('a turn adds a quarter and wraps at 360', () => {
    expect(turnPlacement(p).rotation_deg).toBe(90);
    expect(turnPlacement({ ...p, rotation_deg: 270 }).rotation_deg).toBe(0);
    expect(normaliseDegrees(-90)).toBe(270);
  });

  it('a drag moves the centre and clamps the outline on the board', () => {
    const g = { x: 2, y: 1 };
    // no outline: the centre itself stays inside the grid
    expect(dragPlacement(p, 10, 0, g)).toMatchObject({ x_mm: 52, y_mm: 21 });
    expect(dragPlacement(p, -100, 0, g).x_mm).toBe(0);
    expect(dragPlacement(p, 0, 100, g).y_mm).toBe(42);
    // a 40 x 20 outline at 0 deg: its half extents keep the whole outline inside
    const o = rect(40, 20);
    expect(dragPlacement(p, 10, 0, g, o)).toMatchObject({ x_mm: 52, y_mm: 21 });
    expect(dragPlacement(p, 100, 0, g, o).x_mm).toBe(84 - 20);
    expect(dragPlacement(p, 0, -50, g, o).y_mm).toBe(10);
  });

  it('a drag rounds to 0.01 mm so the posted payload is stable', () => {
    expect(dragPlacement(p, 0.123456, 0, { x: 2, y: 1 }).x_mm).toBe(42.12);
  });

  it('a turn keeps the turned outline on the board', () => {
    const g = { x: 2, y: 1 };
    const o = rect(40, 20);
    // placed at the far right; after a turn the outline is 20 wide x 40 tall — still fits
    const at = clampPlacement({ ...p, x_mm: 60, y_mm: 21 }, g, o);
    const turned = turnPlacement(at, 90, g, o);
    expect(turned.rotation_deg).toBe(90);
    expect(turned.x_mm).toBeLessThanOrEqual(84 - 10);
    // a 40 x 20 outline turned 90 is 40 tall, taller than a 42 mm row: it stays centred
    expect(turned.y_mm).toBe(21);
  });

  it('halfExtent swaps the extents for a quarter turn', () => {
    expect(halfExtent(rect(40, 20), 0)).toEqual({ x: 20, y: 10 });
    expect(halfExtent(rect(40, 20), 90)).toEqual({ x: 10, y: 20 });
    expect(halfExtent(rect(40, 20), 270)).toEqual({ x: 10, y: 20 });
    expect(halfExtent([], 0)).toEqual({ x: 0, y: 0 });
  });
});

describe('planeCursor', () => {
  it('names the gesture a press over each element would do', () => {
    expect(planeCursor('pocket', false, false)).toBe('grab');
    expect(planeCursor('rotate', false, false)).toBe('pointer');
    expect(planeCursor('remove', false, false)).toBe('pointer');
    expect(planeCursor(null, false, false)).toBe('default');
  });

  it('closes the hand while dragging, wherever the pointer is', () => {
    expect(planeCursor('pocket', true, false)).toBe('grabbing');
    expect(planeCursor('rotate', true, false)).toBe('grabbing');
    expect(planeCursor(null, true, false)).toBe('grabbing');
  });

  it('promises nothing while the bin generates', () => {
    expect(planeCursor('pocket', false, true)).toBe('default');
    expect(planeCursor('rotate', false, true)).toBe('default');
    expect(planeCursor(null, false, true)).toBe('default');
  });

  it('a drag wins over busy', () => {
    expect(planeCursor('pocket', true, true)).toBe('grabbing');
  });
});
