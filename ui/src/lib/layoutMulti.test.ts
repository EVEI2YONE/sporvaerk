import { describe, expect, it } from 'vitest';
import {
  clampPlacement,
  clampPlacements,
  dragPlacement,
  interiorBounds,
  parseInset,
  parsePlacements,
  turnPlacement,
  type Placement,
} from './layout';

const rect = (w: number, h: number) => [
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

const grid = { x: 3, y: 4 }; // 126 x 168 mm

describe('interiorBounds', () => {
  it('is the grid shrunk by the inset on every side', () => {
    expect(interiorBounds(grid, 2.6)).toEqual({ minX: 2.6, minY: 2.6, maxX: 123.4, maxY: 165.4 });
    expect(interiorBounds({ x: 1, y: 1 }, 0)).toEqual({ minX: 0, minY: 0, maxX: 42, maxY: 42 });
  });
});

describe('clampPlacement with the interior inset', () => {
  const o = rect(40, 20);

  it('keeps the outline inside the interior', () => {
    expect(clampPlacement(p(1, 0, 0), grid, o, 2.6)).toMatchObject({ x_mm: 22.6, y_mm: 12.6 });
    expect(clampPlacement(p(1, 999, 999), grid, o, 2.6)).toMatchObject({ x_mm: 103.4, y_mm: 155.4 });
  });

  it('an inset of 0 keeps the r37 board clamp', () => {
    expect(clampPlacement(p(1, 0, 0), grid, o)).toMatchObject({ x_mm: 20, y_mm: 10 });
    expect(clampPlacement(p(1, 999, 999), grid, o)).toMatchObject({ x_mm: 106, y_mm: 158 });
  });

  it('a tool wider than the interior is centred, not inverted', () => {
    const wide = rect(200, 20);
    expect(clampPlacement(p(1, 10, 10), grid, wide, 2.6)).toMatchObject({ x_mm: 63 });
  });

  it('drag and turn carry the inset', () => {
    expect(dragPlacement(p(1, 50, 21), -100, 0, grid, o, 2.6).x_mm).toBe(22.6);
    // a 40 x 20 outline turned 90 is 20 wide x 40 tall: its centre must stay 20 in from the top
    const t = turnPlacement(p(1, 60, 5), 90, grid, o, 2.6);
    expect(t.rotation_deg).toBe(90);
    expect(t.y_mm).toBe(22.6);
  });
});

describe('clampPlacements', () => {
  const outlines = new Map([
    [1, rect(40, 20)],
    [2, rect(40, 20)],
  ]);

  it('clamps every placement one at a time and leaves a fitting one identical', () => {
    const input = [p(1, 200, 21), p(2, 60, 84)];
    const out = clampPlacements(input, grid, outlines, 2.6);
    expect(out[0]).toMatchObject({ x_mm: 103.4, y_mm: 21 });
    expect(out[1]).toStrictEqual(input[1]);
    // pure: the input list is untouched
    expect(input[0].x_mm).toBe(200);
  });

  it('keeps the output length and order', () => {
    const out = clampPlacements([p(2, 0, 0), p(1, 0, 0)], grid, outlines, 2.6);
    expect(out.map((q) => q.tool_id)).toEqual([2, 1]);
  });

  it('turns the far-right tool back inside the interior', () => {
    const placed = clampPlacements([p(1, 103.4, 84)], grid, outlines, 2.6);
    const turned = clampPlacements(
      placed.map((q) => ({ ...q, rotation_deg: 90 })),
      grid,
      outlines,
      2.6,
    );
    expect(turned[0].x_mm).toBeLessThanOrEqual(123.4 - 10);
    expect(turned[0].y_mm).toBe(84);
  });
});

describe('parseInset', () => {
  it('reads the header as a non-negative number', () => {
    expect(parseInset('2.6000')).toBe(2.6);
    expect(parseInset('0')).toBe(0);
  });

  it('refuses what is not an inset', () => {
    expect(parseInset(null)).toBeNull();
    expect(parseInset('')).toBeNull();
    expect(parseInset('abc')).toBeNull();
    expect(parseInset('-1')).toBeNull();
  });
});

describe('parsePlacements', () => {
  it('reads id:x:y:rot rows in input order', () => {
    expect(parsePlacements('3:71.4273:105.0000:0,4:115.4273:105.0000:90')).toEqual([
      { tool_id: 3, x_mm: 71.4273, y_mm: 105, rotation_deg: 0 },
      { tool_id: 4, x_mm: 115.4273, y_mm: 105, rotation_deg: 90 },
    ]);
  });

  it('refuses an empty or malformed header rather than returning an empty list', () => {
    expect(parsePlacements(null)).toBeNull();
    expect(parsePlacements('')).toBeNull();
    expect(parsePlacements('garbage')).toBeNull();
    expect(parsePlacements('3:1:2')).toBeNull();
  });
});
