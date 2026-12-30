import type { Point } from './api';

/**
 * Parse the text a user pastes as an outline.
 *
 * Accepts two shapes, because both are what a user actually has to hand:
 *  - JSON: an array of `{x, y}` objects (what the API and the fixtures speak), or an array of
 *    `[x, y]` pairs, or an object with a `points` array;
 *  - plain text: one `x y` pair per line, optionally comma separated (what a caliper list or a
 *    spreadsheet column pair looks like).
 *
 * Returns the points in millimetres in the tool's own frame. Throws with a line number so
 * the form can say which line was wrong.
 */
export function parseOutline(text: string): Point[] {
  const trimmed = text.trim();
  if (trimmed === '') {
    throw new Error('the outline is empty');
  }

  if (trimmed.startsWith('[') || trimmed.startsWith('{')) {
    let parsed: unknown;
    try {
      parsed = JSON.parse(trimmed);
    } catch {
      throw new Error('the outline is not valid JSON');
    }
    const raw = Array.isArray(parsed)
      ? parsed
      : typeof parsed === 'object' && parsed !== null && 'points' in parsed
        ? (parsed as { points: unknown }).points
        : null;
    if (!Array.isArray(raw) || raw.length < 3) {
      throw new Error('the outline needs at least three points');
    }
    return raw.map((item, i) => parsePoint(item, i + 1));
  }

  const lines = trimmed.split(/\r?\n/);
  const points: Point[] = [];
  lines.forEach((line, i) => {
    const t = line.trim();
    if (t === '') return;
    const parts = t.split(/[\s,]+/);
    if (parts.length !== 2) {
      throw new Error(`line ${i + 1}: expected "x y"`);
    }
    const x = Number(parts[0]);
    const y = Number(parts[1]);
    if (!Number.isFinite(x) || !Number.isFinite(y)) {
      throw new Error(`line ${i + 1}: not a number`);
    }
    points.push({ x, y });
  });
  if (points.length < 3) {
    throw new Error('the outline needs at least three points');
  }
  return points;
}

function parsePoint(item: unknown, line: number): Point {
  if (Array.isArray(item) && item.length === 2) {
    const x = Number(item[0]);
    const y = Number(item[1]);
    if (Number.isFinite(x) && Number.isFinite(y)) return { x, y };
    throw new Error(`point ${line}: not a number`);
  }
  if (typeof item === 'object' && item !== null) {
    const o = item as { x?: unknown; y?: unknown };
    const x = Number(o.x);
    const y = Number(o.y);
    if (Number.isFinite(x) && Number.isFinite(y)) return { x, y };
  }
  throw new Error(`point ${line}: expected {x, y}`);
}

/** The outline's bounding box in millimetres: `{width, height}`, or zero when empty. */
export function outlineBox(points: Point[]): { width: number; height: number } {
  if (points.length === 0) return { width: 0, height: 0 };
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const p of points) {
    minX = Math.min(minX, p.x);
    maxX = Math.max(maxX, p.x);
    minY = Math.min(minY, p.y);
    maxY = Math.max(maxY, p.y);
  }
  return { width: maxX - minX, height: maxY - minY };
}

/** The viewBox a trace is drawn in: the outline's bounding box plus a pad of this fraction of
 *  its longer side, so the stroke never clips. Null for an outline with no points. */
export function outlineViewBox(
  points: Point[],
  padFraction = 0.1,
): { x: number; y: number; w: number; h: number } | null {
  if (points.length === 0) return null;
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const p of points) {
    minX = Math.min(minX, p.x);
    minY = Math.min(minY, p.y);
    maxX = Math.max(maxX, p.x);
    maxY = Math.max(maxY, p.y);
  }
  const w = Math.max(maxX - minX, 1e-6);
  const h = Math.max(maxY - minY, 1e-6);
  const pad = Math.max(w, h) * padFraction;
  return { x: minX - pad, y: minY - pad, w: w + pad * 2, h: h + pad * 2 };
}

/** Format the volume and triangle count a generated STL reported, for the status line. */
export function formatBinInfo(volume: number, triangles: number, grid: string | null): string {
  const cells = grid ? ` in a ${grid} grid` : '';
  return `${volume.toFixed(1)} mm³, ${triangles} triangles${cells}`;
}
