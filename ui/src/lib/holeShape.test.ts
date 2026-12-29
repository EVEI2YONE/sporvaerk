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
