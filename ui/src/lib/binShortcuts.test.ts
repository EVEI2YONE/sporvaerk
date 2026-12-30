import { describe, expect, it } from 'vitest';
import { BIN_SHORTCUTS, matchBinShortcut } from './binShortcuts';

describe('bin shortcuts', () => {
  it('lists the plane keys in pill order', () => {
    expect(BIN_SHORTCUTS.map((r) => r.id)).toEqual(['select', 'channel', 'snap', 'shortcuts']);
  });

  it('every advertised key fires its own shortcut', () => {
    for (const row of BIN_SHORTCUTS) {
      expect(matchBinShortcut({ key: row.chords[0][0] }), row.id).toBe(row.id);
    }
  });

  it('reads V, C, G and ? whatever the case', () => {
    expect(matchBinShortcut({ key: 'V' })).toBe('select');
    expect(matchBinShortcut({ key: 'c' })).toBe('channel');
    expect(matchBinShortcut({ key: 'G' })).toBe('snap');
    expect(matchBinShortcut({ key: '?' })).toBe('shortcuts');
  });

  it('leaves other keys and modified keys alone', () => {
    expect(matchBinShortcut({ key: 'x' })).toBeNull();
    expect(matchBinShortcut({ key: 'z', ctrlKey: true })).toBeNull();
    expect(matchBinShortcut({ key: 'c', metaKey: true })).toBeNull();
    expect(matchBinShortcut({ key: 'g', altKey: true })).toBeNull();
  });

  it('gives every row a description', () => {
    for (const row of BIN_SHORTCUTS) {
      expect(row.label.length, row.id).toBeGreaterThan(0);
      expect(row.description.length, row.id).toBeGreaterThan(0);
    }
  });
});
