import { describe, expect, it } from 'vitest';
import { notchAtLongEdge, notchDip, notchFromOutline } from './holes';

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

// A wide outline (100 x 40) whose top edge (y = -20) has a notch: points go round the
// boundary clockwise starting at the top-left corner, so the top edge runs left->right and
// a dent is a run that dips downwards (into the tool) and comes back.
const wideDented = (x0: number, halfWidth: number, depth: number, y = -20) => [
  { x: -50, y: -20 },
  { x: x0 - halfWidth, y },
  { x: x0, y: y + depth },
  { x: x0 + halfWidth, y },
  { x: 50, y: -20 },
  { x: 50, y: 20 },
  { x: -50, y: 20 },
];

const tallDented = (y0: number, halfHeight: number, depth: number) => [
  { x: 20, y: -50 },
  { x: 20, y: 50 },
  { x: -20, y: 50 },
  { x: -20, y: y0 + halfHeight },
  { x: -20 + depth, y: y0 },
  { x: -20, y: y0 - halfHeight },
  { x: -20, y: -50 },
];

describe('notchDip', () => {
  it('finds a dent on the top edge of a wide outline', () => {
    const o = wideDented(0, 20, 18); // mouth 40 mm, sagitta 18 mm, centred at x = 0
    const d = notchDip(o);
    expect(d).not.toBeNull();
    if (!d) return;
    expect(d.rotation).toBe(0);
    expect(d.centre.x).toBeCloseTo(0, 6);
    expect(d.centre.y).toBeCloseTo(-20, 6);
    expect(d.mouth).toBeCloseTo(40, 6);
    expect(d.sagitta).toBeCloseTo(18, 6);
  });

  it('returns null for a plain rectangle (no concavity)', () => {
    expect(notchDip(rect(100, 40))).toBeNull();
  });

  it('ignores a deep taper (the jaw tip of pliers)', () => {
    // a monotone narrowing to a tip: no reflex run at all, so no notch
    const taper = [
      { x: -20, y: -50 }, { x: 10, y: -50 }, { x: 2, y: 0 }, { x: 10, y: 50 }, { x: -20, y: 50 },
    ];
    expect(notchDip(taper)).toBeNull();
  });

  it('ignores a shallow ripple', () => {
    const ripple = [
      { x: -50, y: -20 }, { x: -10, y: -20 }, { x: -8, y: -18 }, { x: 8, y: -18 },
      { x: 10, y: -20 }, { x: 50, y: -20 }, { x: 50, y: 20 }, { x: -50, y: 20 },
    ]; // 2 mm deep -> below the 5 mm floor
    expect(notchDip(ripple)).toBeNull();
  });

  it('ignores a concavity that does not open onto the long edge', () => {
    // a small rectangular gap in the middle of the tool (mouth 20 mm, depth 8 mm)
    const gap = [
      { x: -50, y: -20 }, { x: 50, y: -20 }, { x: 50, y: 20 }, { x: 10, y: 20 },
      { x: 10, y: 12 }, { x: -10, y: 12 }, { x: -10, y: 20 }, { x: -50, y: 20 },
    ];
    expect(notchDip(gap)).toBeNull();
  });

  it('picks the deeper of two dents', () => {
    const two = [
      { x: -50, y: -20 }, { x: -30, y: -20 }, { x: -25, y: -14 }, { x: -20, y: -20 },
      { x: 10, y: -20 }, { x: 20, y: -2 }, { x: 30, y: -20 },
      { x: 50, y: -20 }, { x: 50, y: 20 }, { x: -50, y: 20 },
    ];
    const d = notchDip(two);
    expect(d).not.toBeNull();
    if (!d) return;
    expect(d.centre.x).toBeCloseTo(20, 6);
  });

  it('reads a tall outline on its left edge, rotated 90', () => {
    const d = notchDip(tallDented(0, 20, 18));
    expect(d).not.toBeNull();
    if (!d) return;
    expect(d.rotation).toBe(90);
    expect(d.centre.x).toBeCloseTo(-20, 6);
    expect(d.centre.y).toBeCloseTo(0, 6);
  });
});

describe('notchFromOutline', () => {
  it('places the notch at the dent when one qualifies', () => {
    const cut = notchFromOutline(wideDented(0, 20, 18));
    expect(cut).not.toBeNull();
    if (!cut) return;
    expect(cut.shape).toBe('stadium');
    expect(cut.width).toBe(44);
    expect(cut.height).toBe(26);
    expect(cut.rotation).toBe(0);
    expect(cut.x).toBeCloseTo(0, 6);
    expect(cut.y).toBeCloseTo(-20, 6);
  });

  it('falls back to the midpoint on a plain rectangle', () => {
    const cut = notchFromOutline(rect(100, 40));
    expect(cut).not.toBeNull();
    if (!cut) return;
    expect(cut.x).toBeCloseTo(0, 6);
    expect(cut.y).toBeCloseTo(-20, 6);
    expect(cut.rotation).toBe(0);
  });

  it('is null with no outline', () => {
    expect(notchFromOutline([])).toBeNull();
  });
});
