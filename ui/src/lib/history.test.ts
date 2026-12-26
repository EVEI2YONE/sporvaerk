import { describe, expect, it } from 'vitest';
import {
  MAX_HISTORY,
  canRedo,
  canUndo,
  current,
  record,
  redo,
  startHistory,
  undo,
} from './history';

describe('outline history', () => {
  it('starts on the one entry it was given, with nothing to undo or redo', () => {
    const h = startHistory(['a']);
    expect(current(h)).toEqual(['a']);
    expect(canUndo(h)).toBe(false);
    expect(canRedo(h)).toBe(false);
    expect(undo(h)).toBe(null);
    expect(redo(h)).toBe(null);
  });

  it('records a new state and steps back and forward through it', () => {
    let h = startHistory(['a']);
    h = record(h, ['b']);
    h = record(h, ['c']);
    expect(current(h)).toEqual(['c']);
    expect(h.index).toBe(2);
    const back = undo(h);
    expect(back && current(back)).toEqual(['b']);
    const forward = back ? redo(back) : null;
    expect(forward && current(forward)).toEqual(['c']);
  });

  it('drops the redo tail when a new state is recorded after an undo', () => {
    let h = startHistory(['a']);
    h = record(h, ['b']);
    h = record(h, ['c']);
    h = undo(h)!;
    expect(canRedo(h)).toBe(true);
    h = record(h, ['d']);
    expect(canRedo(h)).toBe(false);
    expect(h.entries).toEqual([['a'], ['b'], ['d']]);
    expect(current(h)).toEqual(['d']);
  });

  it('keeps at most MAX_HISTORY entries, dropping the oldest', () => {
    expect(MAX_HISTORY).toBe(50);
    let h = startHistory(0);
    for (let i = 1; i <= 60; i += 1) h = record(h, i);
    expect(h.entries).toHaveLength(50);
    expect(h.entries[0]).toBe(11);
    expect(current(h)).toBe(60);
    let back = h;
    for (let i = 0; i < 49; i += 1) back = undo(back)!;
    expect(current(back)).toBe(11);
    expect(canUndo(back)).toBe(false);
  });

  it('takes a custom depth', () => {
    let h = startHistory(0);
    for (let i = 1; i <= 3; i += 1) h = record(h, i, 3);
    expect(h.entries).toEqual([1, 2, 3]);
  });
});
