// Pure outline point editing: move, insert and remove vertices of a closed ring, and the
// nearest-edge lookup the "add a point" click uses. No DOM, so vitest settles it in node.
import type { Point } from './api';

/** The fewest vertices a ring may keep: two points are a segment, not an outline. */
export const MIN_OUTLINE_POINTS = 3;

/** A copy of `points` with vertex `index` moved to `to` (clamped to the box when given). */
export function movePoint(
  points: Point[],
  index: number,
  to: Point,
  box?: { width: number; height: number },
): Point[] {
  if (index < 0 || index >= points.length) return points.slice();
  const p = box
    ? {
        x: Math.min(Math.max(to.x, 0), box.width),
        y: Math.min(Math.max(to.y, 0), box.height),
      }
    : { x: to.x, y: to.y };
  const next = points.slice();
  next[index] = p;
  return next;
}

/** Insert `at` on edge `edge` (vertex `edge` → vertex `edge + 1`, wrapping), as the new vertex. */
export function insertPointOnEdge(points: Point[], edge: number, at: Point): Point[] {
  const n = points.length;
  if (n === 0) return [at];
  const e = ((edge % n) + n) % n;
  const next = points.slice();
  next.splice(e + 1, 0, { x: at.x, y: at.y });
  return next;
}

/** Remove vertex `index`: null when the ring would fall below `MIN_OUTLINE_POINTS`. */
export function deletePoint(points: Point[], index: number): Point[] | null {
  if (points.length <= MIN_OUTLINE_POINTS) return null;
  if (index < 0 || index >= points.length) return null;
  const next = points.slice();
  next.splice(index, 1);
  return next;
}

/** The closest point on segment `a`→`b` to `p`, and its parameter t in 0..1. */
export function closestOnSegment(a: Point, b: Point, p: Point): { point: Point; t: number } {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const len2 = dx * dx + dy * dy;
  const t = len2 === 0 ? 0 : Math.min(1, Math.max(0, ((p.x - a.x) * dx + (p.y - a.y) * dy) / len2));
  return { point: { x: a.x + dx * t, y: a.y + dy * t }, t };
}

/**
 * The edge of the closed ring closest to `at`: the edge index (vertex `edge` → `edge + 1`),
 * the point on that edge and the distance to it. Null for an empty ring.
 */
export function nearestEdge(
  points: Point[],
  at: Point,
): { edge: number; point: Point; distance: number } | null {
  if (points.length === 0) return null;
  let best: { edge: number; point: Point; distance: number } | null = null;
  for (let i = 0; i < points.length; i += 1) {
    const a = points[i];
    const b = points[(i + 1) % points.length];
    const { point } = closestOnSegment(a, b, at);
    const distance = Math.hypot(point.x - at.x, point.y - at.y);
    if (best === null || distance < best.distance) best = { edge: i, point, distance };
  }
  return best;
}

/** Smallest index whose vertex lies within `radius` of `at`, or null. */
export function vertexAt(points: Point[], at: Point, radius: number): number | null {
  let best: number | null = null;
  let bestDistance = radius;
  points.forEach((p, i) => {
    const d = Math.hypot(p.x - at.x, p.y - at.y);
    if (d <= bestDistance) {
      best = i;
      bestDistance = d;
    }
  });
  return best;
}

/**
 * What a press on the ring means. A vertex within `vertexReach` always wins (moving the point
 * you pressed is the reversible intent), so a dense ring never inserts a neighbour when you
 * meant to grab. Otherwise the nearest edge within `edgeReach` takes an insert at the closest
 * point on it. Away from the ring → null (the view pans).
 */
export type PressTarget =
  | { kind: 'vertex'; index: number }
  | { kind: 'edge'; index: number; at: Point };

export function pressTarget(
  points: Point[],
  at: Point,
  vertexReach: number,
  edgeReach: number,
): PressTarget | null {
  const v = vertexAt(points, at, vertexReach);
  if (v !== null) return { kind: 'vertex', index: v };
  const e = nearestEdge(points, at);
  if (!e || e.distance > edgeReach) return null;
  return { kind: 'edge', index: e.edge, at: e.point };
}
