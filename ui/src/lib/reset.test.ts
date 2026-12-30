import { describe, expect, it } from 'vitest';
import { forget, prune, rememberMove, rememberNudge } from './reset';

describe('rememberMove', () => {
  it('remembers where the element was before the move', () => {
    const prev = rememberMove({}, 4, { x: 42, y: 21 });
    expect(prev).toEqual({ 4: { x: 42, y: 21 } });
  });

  it('the latest move replaces the remembered position', () => {
    const a = rememberMove({}, 4, { x: 1, y: 1 });
    const b = rememberMove(a, 4, { x: 2, y: 2 });
    expect(b).toEqual({ 4: { x: 2, y: 2 } });
    expect(a).toEqual({ 4: { x: 1, y: 1 } });
  });

  it('keeps other elements untouched', () => {
    const prev = rememberMove({ 4: { x: 1, y: 1 } }, 5, { x: 9, y: 9 });
    expect(prev).toEqual({ 4: { x: 1, y: 1 }, 5: { x: 9, y: 9 } });
  });
});

describe('rememberNudge', () => {
  it('the first nudge of a burst remembers where the burst started', () => {
    const prev = rememberNudge({}, 2, { x: 0, y: 0 }, null);
    expect(prev).toEqual({ 2: { x: 0, y: 0 } });
  });

  it('the rest of the burst keeps the first position', () => {
    const a = rememberNudge({}, 2, { x: 0, y: 0 }, null);
    const b = rememberNudge(a, 2, { x: 0.5, y: 0 }, 200);
    expect(b).toEqual({ 2: { x: 0, y: 0 } });
    expect(b).toBe(a);
  });

  it('a new burst after the gap remembers the new start', () => {
    const a = rememberNudge({}, 2, { x: 0, y: 0 }, null);
    const b = rememberNudge(a, 2, { x: 3, y: 0 }, 5000);
    expect(b).toEqual({ 2: { x: 3, y: 0 } });
  });

  it('a burst after a drag remembers the dragged position', () => {
    const dragged = rememberMove({}, 2, { x: 1, y: 1 });
    const nudged = rememberNudge(dragged, 2, { x: 10, y: 10 }, null);
    expect(nudged).toEqual({ 2: { x: 10, y: 10 } });
  });
});

describe('forget and prune', () => {
  it('forget drops one element and leaves the rest', () => {
    expect(forget({ 1: 'a', 2: 'b' }, 1)).toEqual({ 2: 'b' });
  });

  it('forget on an unknown element returns the same object', () => {
    const prev = { 1: 'a' };
    expect(forget(prev, 9)).toBe(prev);
  });

  it('prune keeps only the elements still on the board', () => {
    const prev = { 1: 'a', 2: 'b', 3: 'c' };
    expect(prune(prev, [1, 3])).toEqual({ 1: 'a', 3: 'c' });
  });

  it('prune returns the same object when nothing is dropped', () => {
    const prev = { 1: 'a' };
    expect(prune(prev, [1, 2])).toBe(prev);
  });
});
