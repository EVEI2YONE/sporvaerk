import { describe, expect, it } from 'vitest';
import { cutHeight, cutWidth, shapeLabel, sizedByRadius } from './holeShape';

describe('sizedByRadius', () => {
  it('is true for a drill, a dish and a square', () => {
    expect(sizedByRadius('circle')).toBe(true);
    expect(sizedByRadius('cylinder')).toBe(true);
    expect(sizedByRadius('square')).toBe(true);
  });

  it('is false for a stadium or rectangle, which are sized by width and height', () => {
    expect(sizedByRadius('stadium')).toBe(false);
    expect(sizedByRadius('rectangle')).toBe(false);
    expect(sizedByRadius('rounded_square')).toBe(false);
  });
});

describe('cutWidth/cutHeight', () => {
  it('prefers the explicit side and falls back to twice the radius', () => {
    const cut = { x: 0, y: 0, radius: 5, shape: 'stadium' as const, width: 44, height: 26, rotation: 0 };
    expect(cutWidth(cut)).toBe(44);
    expect(cutHeight(cut)).toBe(26);
  });

  it('falls back when a side is absent', () => {
    const cut = { x: 0, y: 0, radius: 6, shape: 'square' as const, rotation: 0 };
    expect(cutWidth(cut)).toBe(12);
    expect(cutHeight(cut)).toBe(12);
  });
});

describe('shapeLabel', () => {
  it('reads a shape name plainly', () => {
    expect(shapeLabel('rounded_square')).toBe('rounded square');
    expect(shapeLabel('stadium')).toBe('stadium');
  });
});

import { HOLE_SHAPES, cutWithShape } from './holeShape';

const cut = (over: Partial<import('./api').Cut> = {}): import('./api').Cut => ({
  x: 0,
  y: -13,
  radius: 6,
  shape: 'stadium',
  width: 44,
  height: 26,
  rotation: 0,
  corner_radius: null,
  depth_override: null,
  ...over,
});

describe('HOLE_SHAPES', () => {
  it('lists the seven cut shapes', () => {
    expect(HOLE_SHAPES).toEqual([
      'circle',
      'cylinder',
      'square',
      'rectangle',
      'stadium',
      'rounded_square',
      'filleted_rectangle',
    ]);
  });
});

describe('cutWithShape', () => {
  it('switching a stadium to a circle keeps the radius and clears the sides', () => {
    const next = cutWithShape(cut({ shape: 'stadium', width: 44, height: 26, radius: 6 }), 'circle');
    expect(next.shape).toBe('circle');
    expect(next.radius).toBe(6);
    expect(next.width).toBeNull();
    expect(next.height).toBeNull();
    expect(next.corner_radius).toBe(6);
  });

  it('switching a circle to a stadium sets the sides to twice the radius', () => {
    const next = cutWithShape(cut({ shape: 'circle', radius: 5, width: null, height: null }), 'stadium');
    expect(next.shape).toBe('stadium');
    expect(next.width).toBe(10);
    expect(next.height).toBe(10);
    expect(next.corner_radius).toBe(5);
  });

  it('a square has no corner radius', () => {
    const next = cutWithShape(cut({ shape: 'stadium' }), 'square');
    expect(next.corner_radius).toBe(0);
    expect(next.width).toBeNull();
  });

  it('keeps the depth override', () => {
    const next = cutWithShape(cut({ depth_override: 10 }), 'rectangle');
    expect(next.depth_override).toBe(10);
  });
});
