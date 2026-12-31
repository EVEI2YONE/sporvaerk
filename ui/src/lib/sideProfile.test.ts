import { describe, expect, it } from 'vitest';
import { profileFromSide } from './sideProfile';

/** A wedge 80 mm long, 4 mm thick at one end and 8 mm at the other. */
const side = [
  { x: 0, y: 0 },
  { x: 80, y: 0 },
  { x: 80, y: 8 },
  { x: 0, y: 4 },
];
/** The same tool from above, 100 mm long, lengthways down the page. */
const outline = [
  { x: 0, y: 0 },
  { x: 10, y: 0 },
  { x: 10, y: 100 },
  { x: 0, y: 100 },
];

describe('profileFromSide', () => {
  it('reads each slice of the side outline onto the tool’s own length', () => {
    const p = profileFromSide(side, outline);
    expect(p.axisDeg).toBe(90);
    expect([p.sideLength, p.toolLength]).toEqual([80, 100]);
    expect(p.stations[0]).toEqual({ u: 6.25, thickness_mm: 4.5 });
    expect(p.stations[7]).toEqual({ u: 93.75, thickness_mm: 8 });
  });

  it('swaps the ends on request', () => {
    expect(profileFromSide(side, outline, true).stations[0]).toEqual({ u: 6.25, thickness_mm: 8 });
  });
});
