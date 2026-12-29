import { describe, expect, it } from 'vitest';
import { notchAtLongEdge } from './holes';

const rect = (w: number, h: number) => [
  { x: -w / 2, y: -h / 2 },
  { x: w / 2, y: -h / 2 },
  { x: w / 2, y: h / 2 },
  { x: -w / 2, y: h / 2 },
];

describe('notchAtLongEdge', () => {
  it('puts a wide notch on the top edge of a wide tool', () => {
    const cut = notchAtLongEdge(rect(100, 40));
    expect(cut).not.toBeNull();
    if (!cut) return;
    expect(cut.shape).toBe('stadium');
    expect(cut.width).toBe(44);
    expect(cut.height).toBe(26);
    expect(cut.rotation).toBe(0);
    // straddling the long edge: centre at the middle of the top edge (y = -20)
    expect(cut.x).toBeCloseTo(0, 6);
    expect(cut.y).toBeCloseTo(-20, 6);
  });

  it('turns the notch on a tall tool', () => {
    const cut = notchAtLongEdge(rect(40, 100));
    expect(cut).not.toBeNull();
    if (!cut) return;
    expect(cut.rotation).toBe(90);
    expect(cut.x).toBeCloseTo(-20, 6);
    expect(cut.y).toBeCloseTo(0, 6);
  });

  it('treats a square as wide', () => {
    const cut = notchAtLongEdge(rect(60, 60));
    expect(cut).not.toBeNull();
    if (!cut) return;
    expect(cut.rotation).toBe(0);
    expect(cut.y).toBeCloseTo(-30, 6);
  });

  it('returns null for an outline that has no edge', () => {
    expect(notchAtLongEdge([])).toBeNull();
    expect(notchAtLongEdge([{ x: 0, y: 0 }])).toBeNull();
  });
});
