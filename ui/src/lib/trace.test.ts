import { describe, expect, it } from 'vitest';
import {
  clampPoint,
  formatSeconds,
  largestOutline,
  cornersFromPairs,
  cornersToPairs,
  fitDistance,
  gridFor,
  insetQuad,
  orbitLimits,
  orderCorners,
  outlinePaths,
  polygonPoints,
  ringPath,
  smoothLevelLabel,
  symmetryPercent,
  viewPosition,
} from './trace';
import type { TracedOutline } from './api';

describe('orderCorners', () => {
  it('orders a shuffled quad TL, TR, BR, BL', () => {
    const pts = [
      { x: 200, y: 180 }, // BR
      { x: 10, y: 12 }, // TL
      { x: 12, y: 190 }, // BL
      { x: 210, y: 8 }, // TR
    ];
    expect(orderCorners(pts).map((p) => [p.x, p.y])).toEqual([
      [10, 12],
      [210, 8],
      [200, 180],
      [12, 190],
    ]);
  });

  it('refuses a corner count other than four', () => {
    expect(() => orderCorners([{ x: 0, y: 0 }])).toThrow(/four corners/);
  });

  it('survives a slightly rotated sheet', () => {
    // the top-right corner sits lower than the top-left: the top edge is still those two
    const q = orderCorners([
      { x: 0, y: 40 },
      { x: 300, y: 10 },
      { x: 320, y: 420 },
      { x: 20, y: 450 },
    ]);
    expect(q.map((p) => [p.x, p.y])).toEqual([
      [0, 40],
      [300, 10],
      [320, 420],
      [20, 450],
    ]);
  });
});

describe('clampPoint', () => {
  it('keeps a dragged handle inside the photo', () => {
    expect(clampPoint({ x: -20, y: 30 }, 1000, 800)).toEqual({ x: 0, y: 30 });
    expect(clampPoint({ x: 1200, y: 900 }, 1000, 800)).toEqual({ x: 1000, y: 800 });
    expect(clampPoint({ x: 500, y: 400 }, 1000, 800)).toEqual({ x: 500, y: 400 });
  });
});

describe('polygonPoints', () => {
  it('joins the corners into an SVG points attribute', () => {
    expect(
      polygonPoints([
        { x: 1.005, y: 2 },
        { x: 3, y: 4.444 },
      ]),
    ).toBe('1,2 3,4.44');
  });
});

describe('corner pairs', () => {
  it('round trips the API pair shape', () => {
    const pairs: [number, number][] = [[1, 2], [3, 4], [5, 6], [7, 8]];
    expect(cornersToPairs(cornersFromPairs(pairs))).toEqual(pairs);
  });

  it('insets a default quad inside the photo', () => {
    const q = insetQuad(1000, 800);
    expect(q[0]).toEqual({ x: 120, y: 96 });
    expect(q[2]).toEqual({ x: 880, y: 704 });
  });
});

describe('ringPath', () => {
  it('draws a ring at its origin', () => {
    const d = ringPath([{ x: -5, y: -2 }, { x: 5, y: -2 }, { x: 5, y: 2 }, { x: -5, y: 2 }], { x: 105, y: 143 });
    expect(d).toBe('M 100 141 L 110 141 L 110 145 L 100 145 Z');
  });

  it('returns an empty path for an empty ring', () => {
    expect(ringPath([])).toBe('');
  });

  it('adds the outline origin to the outer ring and every hole', () => {
    const o: TracedOutline = {
      points: [{ x: 0, y: 0 }, { x: 10, y: 0 }, { x: 10, y: 4 }],
      holes: [[{ x: 2, y: 1 }, { x: 4, y: 1 }, { x: 4, y: 3 }]],
      origin_mm: [50, 60],
      width_mm: 10,
      height_mm: 4,
    };
    const paths = outlinePaths(o);
    expect(paths).toHaveLength(2);
    expect(paths[0]).toBe('M 50 60 L 60 60 L 60 64 Z');
    expect(paths[1]).toBe('M 52 61 L 54 61 L 54 63 Z');
  });
});

describe('the 3D view numbers', () => {
  it('places the camera at the legacy angles', () => {
    expect(viewPosition('home', 100)).toEqual([0, 70, 70]);
    expect(viewPosition('top', 100)).toEqual([0, 100, 0.01]);
    expect(viewPosition('front', 100)).toEqual([0, 0.01, 100]);
    expect(viewPosition('right', 100)).toEqual([100, 0.01, 0.01]);
  });

  it('fits from any direction at the fit distance', () => {
    const p = viewPosition('fit', 300, [100, 200, 200]);
    const len = Math.hypot(p[0], p[1], p[2]);
    expect(len).toBeCloseTo(300, 6);
    expect(p[1] / p[2]).toBeCloseTo(1, 6);
  });

  it('fits a model of radius 100 at 272.1 mm for a 50 degree view', () => {
    expect(fitDistance(100)).toBeCloseTo(272.11, 2);
    expect(fitDistance(0)).toBe(0);
  });

  it('scales the orbit limits with the model', () => {
    expect(orbitLimits(100)).toEqual({ min: 40, max: 800 });
    expect(orbitLimits(0.0001)).toEqual({ min: 1, max: 0.0008 });
  });

  it('keeps the legacy 300 mm floor for a small bin and grows for a large one', () => {
    expect(gridFor(50)).toEqual({ size: 300, divisions: 30, step: 10 });
    expect(gridFor(100)).toEqual({ size: 400, divisions: 40, step: 10 });
    expect(gridFor(1000).size).toBeGreaterThanOrEqual(4000);
    expect(gridFor(1000).divisions).toBe(gridFor(1000).size / 10);
  });
});

describe('choosing a candidate and timing a trace', () => {
  it('picks the largest candidate, not the first', () => {
    const o = (w: number, h: number): TracedOutline => ({
      points: [],
      holes: [],
      origin_mm: [0, 0],
      width_mm: w,
      height_mm: h,
    });
    expect(largestOutline([o(7.7, 7.7), o(96.1, 138.2), o(20, 20)])).toBe(1);
    expect(largestOutline([o(10, 10)])).toBe(0);
    expect(largestOutline([])).toBe(null);
  });

  it('formats a duration in seconds to one decimal', () => {
    expect(formatSeconds(24300)).toBe('24.3 s');
    expect(formatSeconds(0)).toBe('0.0 s');
    expect(formatSeconds(-5)).toBe('0.0 s');
  });
});

describe('smoothLevelLabel', () => {
  it('formats the level to two decimals and clamps to the API range', () => {
    expect(smoothLevelLabel(0.5)).toBe('0.50');
    expect(smoothLevelLabel(0.8)).toBe('0.80');
    expect(smoothLevelLabel(0)).toBe('0.00');
    expect(smoothLevelLabel(1)).toBe('1.00');
    expect(smoothLevelLabel(1.5)).toBe('1.00');
    expect(smoothLevelLabel(-0.2)).toBe('0.00');
  });
});

describe('symmetryPercent', () => {
  it('shows the score as a whole percent, clamped to 0..100', () => {
    expect(symmetryPercent(0.9465)).toBe('95%');
    expect(symmetryPercent(1)).toBe('100%');
    expect(symmetryPercent(0)).toBe('0%');
    expect(symmetryPercent(0.001)).toBe('0%');
    expect(symmetryPercent(1.5)).toBe('100%');
    expect(symmetryPercent(-0.3)).toBe('0%');
  });
});
