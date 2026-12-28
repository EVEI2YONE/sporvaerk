import { describe, expect, it } from 'vitest';
import { alignedNote, outlineSummary, scaleSummary, traceSummaryLine } from './summary';

describe('scaleSummary', () => {
  it('names the sheet and the rate once a paper scale is set', () => {
    expect(scaleSummary(0.1, 'a4', 'sheet')).toBe('A4 · 0.1000 mm/px');
  });
  it('prints only the rate for a caliper scale', () => {
    expect(scaleSummary(0.05, null, 'reference')).toBe('0.0500 mm/px');
  });
  it('says so in words when nothing is scaled', () => {
    expect(scaleSummary(null, null, null)).toBe('not scaled yet');
  });
});

describe('traceSummaryLine', () => {
  const traced = (n: number) => ({ model: 'birefnet-v2', outlines: Array.from({ length: n }, () => ({})) });
  it('names the model and the candidate count', () => {
    expect(traceSummaryLine(traced(1), true)).toBe('birefnet-v2 · 1 candidate');
    expect(traceSummaryLine(traced(4), true)).toBe('birefnet-v2 · 4 candidates');
  });
  it('says which step is missing before a trace', () => {
    expect(traceSummaryLine(null, true)).toBe('not traced yet');
    expect(traceSummaryLine(null, false)).toBe('scale first');
  });
});

describe('outlineSummary', () => {
  const o = (pts: number) => ({ points: Array.from({ length: pts }, () => ({})), width_mm: 95.2, height_mm: 137.7 });
  it('prints the point count and the size the API returned', () => {
    expect(outlineSummary(o(49), true)).toBe('49 pts · 95.2 × 137.7 mm');
  });
  it('says why there is no outline yet', () => {
    expect(outlineSummary(null, false)).toBe('no outline yet');
    expect(outlineSummary(null, true)).toBe('no candidate');
  });
});

describe('alignedNote', () => {
  it('names the angle when the tracer straightened the ring', () => {
    expect(alignedNote(-3.4)).toBe('long axis straightened by 3.4°');
    expect(alignedNote(12)).toBe('long axis straightened by 12.0°');
  });
  it('says the ring was already plumb below the threshold', () => {
    expect(alignedNote(0)).toBe('long axis already plumb');
    expect(alignedNote(0.04)).toBe('long axis already plumb');
  });
  it('treats a missing angle as plumb', () => {
    expect(alignedNote(undefined)).toBe('long axis already plumb');
    expect(alignedNote(null)).toBe('long axis already plumb');
  });
});
