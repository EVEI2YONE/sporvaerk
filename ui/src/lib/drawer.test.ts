import { describe, expect, it } from 'vitest';
import {
  CLEARANCE_PRESETS,
  activeClearancePreset,
  baseSummary,
  boardSummary,
  cutoutSummary,
  dimensionsSummary,
  toolSummary,
} from './drawer';

describe('dimensions summary', () => {
  it('names the height and the grid with its millimetre size', () => {
    expect(dimensionsSummary(4, { x: 2, y: 5 }, true)).toBe('4 u · 2×5 · 84 × 210 mm');
  });

  it('says the grid is not fitted yet', () => {
    expect(dimensionsSummary(4, null, true)).toBe('4 u · grid fits on generate');
  });

  it('says there is no tool', () => {
    expect(dimensionsSummary(4, null, false)).toBe('no tool');
  });
});

describe('cutout summary', () => {
  it('reads depth, clearance and chamfer', () => {
    expect(cutoutSummary(20, 1, 0)).toBe('20 mm deep · clearance 1 mm · no chamfer');
    expect(cutoutSummary(12.5, 0.5, 3)).toBe('12.5 mm deep · clearance 0.5 mm · chamfer 3 mm');
  });
});

describe('base summary', () => {
  it('names the enabled base features', () => {
    expect(baseSummary(true, true)).toBe('stacking lip · magnets');
    expect(baseSummary(true, false)).toBe('stacking lip · no magnets');
    expect(baseSummary(false, true)).toBe('no lip · magnets');
    expect(baseSummary(false, false)).toBe('no lip · no magnets');
  });
});

describe('board summary', () => {
  it('reads the placed count, snap step and save state', () => {
    expect(boardSummary(2, 0, 'idle')).toBe('2 tools · snap off');
    expect(boardSummary(1, 1, 'saved')).toBe('1 tool · snap 1 mm · saved');
    expect(boardSummary(3, 5, 'saving')).toBe('3 tools · snap 5 mm · saving…');
    expect(boardSummary(2, 0, 'failed')).toBe('2 tools · snap off · not saved');
  });
});

describe('tool summary', () => {
  it('reads the measured thickness and station count', () => {
    expect(toolSummary({ thickness_mm: 20, stations: [{ u: 0, thickness_mm: 20 }] })).toBe(
      'thickness 20 mm · 1 station',
    );
    expect(toolSummary({ thickness_mm: null, stations: [] })).toBe('no thickness profile');
    expect(
      toolSummary({
        thickness_mm: null,
        stations: [
          { u: 0, thickness_mm: 30 },
          { u: 50, thickness_mm: 12 },
        ],
      }),
    ).toBe('2 stations');
  });
});

describe('clearance presets', () => {
  it('offers the four named chips in millimetre order', () => {
    expect(CLEARANCE_PRESETS.map((p) => [p.name, p.mm])).toEqual([
      ['Snug', 0.5],
      ['Standard', 1],
      ['Loose', 2],
      ['Roomy', 3],
    ]);
  });

  it('marks the chip whose value matches within 0.05 mm', () => {
    expect(activeClearancePreset(1)).toBe('Standard');
    expect(activeClearancePreset(0.5)).toBe('Snug');
    expect(activeClearancePreset(2.02)).toBe('Loose');
    expect(activeClearancePreset(3)).toBe('Roomy');
    expect(activeClearancePreset(1.3)).toBeNull();
    expect(activeClearancePreset(1.06)).toBeNull();
  });
});
