import { describe, expect, it } from 'vitest';
import { formatDepths, parseAxis, parseStations } from './stations';

describe('parseStations', () => {
  it('reads one "u thickness" pair per line, ignoring blank lines', () => {
    expect(parseStations('0 33\n\n 50 13 ')).toEqual([
      { u: 0, thickness_mm: 33 },
      { u: 50, thickness_mm: 13 },
    ]);
  });

  it('accepts a comma as the separator', () => {
    expect(parseStations('0, 33\n50, 13')).toEqual([
      { u: 0, thickness_mm: 33 },
      { u: 50, thickness_mm: 13 },
    ]);
  });

  it('refuses a line without two values and names the line', () => {
    expect(() => parseStations('0 33\nbroken')).toThrow(/line 2/);
  });

  it('refuses a non-number and a non-positive thickness', () => {
    expect(() => parseStations('0 abc')).toThrow(/numbers/);
    expect(() => parseStations('0 0')).toThrow(/positive/);
  });

  it('reads a blank box as no stations, which clears the saved profile', () => {
    expect(parseStations('   ')).toEqual([]);
  });
});

describe('parseAxis', () => {
  it('reads degrees with a comma decimal and refuses a blank or non-number', () => {
    expect(parseAxis(' 22,5 ')).toBe(22.5);
    expect(() => parseAxis(' ')).toThrow(/degrees/);
    expect(() => parseAxis('up')).toThrow(/degrees/);
  });
});

describe('formatDepths', () => {
  it('prints the API depths in millimetres with one decimal', () => {
    expect(formatDepths([34, 24])).toBe('34.0 / 24.0 mm');
    expect(formatDepths([])).toBe('');
  });
});
