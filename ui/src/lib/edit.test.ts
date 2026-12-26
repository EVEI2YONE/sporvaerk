import { describe, expect, it } from 'vitest';
import type { Point } from './api';
import {
  MIN_OUTLINE_POINTS,
  closestOnSegment,
  deletePoint,
  insertPointOnEdge,
  midpoints,
  movePoint,
  nearestEdge,
  vertexAt,
} from './edit';

const rect: Point[] = [
  { x: 0, y: 0 },
  { x: 10, y: 0 },
  { x: 10, y: 10 },
  { x: 0, y: 10 },
];

describe('movePoint', () => {
  it('moves one vertex and keeps the rest, as a new array', () => {
    const next = movePoint(rect, 1, { x: 12, y: -1 });
    expect(next[1]).toEqual({ x: 12, y: -1 });
    expect(next).toHaveLength(4);
    expect(next[0]).toEqual(rect[0]);
    expect(rect[1]).toEqual({ x: 10, y: 0 });
  });

  it('clamps to the box when one is given', () => {
    const next = movePoint(rect, 2, { x: 99, y: -5 }, { width: 20, height: 15 });
    expect(next[2]).toEqual({ x: 20, y: 0 });
  });

  it('ignores an out-of-range index', () => {
    expect(movePoint(rect, 9, { x: 1, y: 1 })).toEqual(rect);
    expect(movePoint(rect, -1, { x: 1, y: 1 })).toEqual(rect);
  });
});

describe('midpoints', () => {
  it('gives one midpoint per edge, closing the ring', () => {
    const m = midpoints(rect);
    expect(m).toEqual([
      { x: 5, y: 0 },
      { x: 10, y: 5 },
      { x: 5, y: 10 },
      { x: 0, y: 5 },
    ]);
  });

  it('stays a suggestion of the unchanged ring: same count, no mutation', () => {
    const before = JSON.stringify(rect);
    const m = midpoints(rect);
    expect(m).toHaveLength(rect.length);
    expect(JSON.stringify(rect)).toBe(before);
    expect(midpoints([])).toEqual([]);
  });
});

describe('insertPointOnEdge', () => {
  it('inserts after the edge start vertex, so the ring order is kept', () => {
    const next = insertPointOnEdge(rect, 0, { x: 5, y: 0 });
    expect(next).toHaveLength(5);
    expect(next[0]).toEqual({ x: 0, y: 0 });
    expect(next[1]).toEqual({ x: 5, y: 0 });
    expect(next[2]).toEqual({ x: 10, y: 0 });
  });

  it('wraps the closing edge (last vertex to first)', () => {
    const next = insertPointOnEdge(rect, 3, { x: 0, y: 5 });
    expect(next).toHaveLength(5);
    expect(next[4]).toEqual({ x: 0, y: 5 });
    const neg = insertPointOnEdge(rect, -1, { x: 0, y: 5 });
    expect(neg).toEqual(next);
  });

  it('rejects an edge index past the ring', () => {
    const next = insertPointOnEdge(rect, 4, { x: 1, y: 1 });
    expect(next).toHaveLength(5);
    expect(next[1]).toEqual({ x: 1, y: 1 });
  });
});

describe('deletePoint', () => {
  it('removes one vertex', () => {
    const next = deletePoint(rect, 0);
    expect(next).toEqual([
      { x: 10, y: 0 },
      { x: 10, y: 10 },
      { x: 0, y: 10 },
    ]);
  });

  it('refuses to drop below the minimum ring', () => {
    const tri: Point[] = [
      { x: 0, y: 0 },
      { x: 4, y: 0 },
      { x: 0, y: 4 },
    ];
    expect(MIN_OUTLINE_POINTS).toBe(3);
    expect(deletePoint(tri, 0)).toBe(null);
    expect(deletePoint(rect, 9)).toBe(null);
  });
});

describe('closestOnSegment and nearestEdge', () => {
  it('projects a point onto the segment, clamped to its ends', () => {
    expect(closestOnSegment({ x: 0, y: 0 }, { x: 10, y: 0 }, { x: 4, y: 3 })).toEqual({
      point: { x: 4, y: 0 },
      t: 0.4,
    });
    expect(closestOnSegment({ x: 0, y: 0 }, { x: 10, y: 0 }, { x: -5, y: 3 }).point).toEqual({
      x: 0,
      y: 0,
    });
  });

  it('finds the edge nearest to a click, wrapping to the closing edge', () => {
    const hit = nearestEdge(rect, { x: 1, y: 11 });
    expect(hit?.edge).toBe(2);
    expect(hit?.point.x).toBeCloseTo(1, 6);
    expect(hit?.point.y).toBeCloseTo(10, 6);
    expect(hit?.distance).toBeCloseTo(1, 6);
    const closing = nearestEdge(rect, { x: -2, y: 5 });
    expect(closing?.edge).toBe(3);
    expect(closing?.point).toEqual({ x: 0, y: 5 });
  });

  it('is null for an empty ring', () => {
    expect(nearestEdge([], { x: 0, y: 0 })).toBe(null);
  });
});

describe('vertexAt', () => {
  it('finds the vertex within the radius, nearest first, else null', () => {
    expect(vertexAt(rect, { x: 10.5, y: 0.5 }, 2)).toBe(1);
    expect(vertexAt(rect, { x: 5, y: 5 }, 2)).toBe(null);
  });
});
