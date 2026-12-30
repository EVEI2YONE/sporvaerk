import { describe, expect, it } from 'vitest';
import type { Point } from './api';
import { formatBinInfo, outlineBox, outlineViewBox, parseOutline } from './outline';

describe('parseOutline', () => {
  it('reads JSON objects with x and y', () => {
    const pts = parseOutline('[{"x":-20,"y":-10},{"x":20,"y":-10},{"x":20,"y":10}]');
    expect(pts).toHaveLength(3);
    expect(pts[0]).toEqual({ x: -20, y: -10 });
  });

  it('reads JSON [x, y] pairs and a {points: [...]} wrapper', () => {
    expect(parseOutline('[[0,0],[10,0],[10,10]]')).toEqual([
      { x: 0, y: 0 },
      { x: 10, y: 0 },
      { x: 10, y: 10 },
    ]);
    expect(parseOutline('{"points":[[0,0],[10,0],[10,10]]}')).toHaveLength(3);
  });

  it('reads one "x y" per line, spaces or commas', () => {
    expect(parseOutline('0, 0\n10 0\n10,10\n\n')).toEqual([
      { x: 0, y: 0 },
      { x: 10, y: 0 },
      { x: 10, y: 10 },
    ]);
  });

  it('refuses an empty outline, a short one and a bad line', () => {
    expect(() => parseOutline('  ')).toThrow(/empty/);
    expect(() => parseOutline('0 0\n10 0')).toThrow(/at least three/);
    expect(() => parseOutline('0 0\n10 0\nbroken')).toThrow(/line 3/);
    expect(() => parseOutline('[{"x":0,"y":0}]')).toThrow(/at least three/);
  });

  it('names the bad point in a JSON outline', () => {
    expect(() => parseOutline('[{"x":0,"y":0},{"x":1,"y":1},{"x":"no","y":2}]')).toThrow(
      /point 3/,
    );
    expect(() => parseOutline('not json [')).toThrow(/expected "x y"/);
  });
});

describe('outlineBox', () => {
  it('gives the bounding width and height in millimetres', () => {
    const pts: Point[] = [
      { x: -20, y: -10 },
      { x: 20, y: -10 },
      { x: 20, y: 10 },
      { x: -20, y: 10 },
    ];
    expect(outlineBox(pts)).toEqual({ width: 40, height: 20 });
    expect(outlineBox([])).toEqual({ width: 0, height: 0 });
  });
});

describe('outlineViewBox', () => {
  it('is the outline bounding box plus a 10 % pad of its longer side', () => {
    const rect = [
      { x: -20, y: -10 },
      { x: 20, y: -10 },
      { x: 20, y: 10 },
      { x: -20, y: 10 },
    ];
    expect(outlineViewBox(rect)).toEqual({ x: -24, y: -14, w: 48, h: 28 });
  });

  it('is null for an outline with no points', () => {
    expect(outlineViewBox([])).toBeNull();
  });

  it('keeps a degenerate outline a drawable box', () => {
    const b = outlineViewBox([
      { x: 3, y: 4 },
      { x: 3, y: 4 },
      { x: 3, y: 4 },
    ]);
    expect(b).not.toBeNull();
    expect(b!.w).toBeGreaterThan(0);
    expect(b!.h).toBeGreaterThan(0);
  });
});

describe('formatBinInfo', () => {
  it('prints the volume, triangles and grid the backend reported', () => {
    expect(formatBinInfo(76437.6416, 1124, '2x1')).toBe('76437.6 mm³, 1124 triangles in a 2x1 grid');
    expect(formatBinInfo(93806.2671, 1108, null)).toBe('93806.3 mm³, 1108 triangles');
  });
});
