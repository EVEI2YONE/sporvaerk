// Pure trace-UI math: corner order, overlay paths, and the 3D view's camera numbers.
// No DOM and no three.js here, so vitest settles it in the node environment.
import type { Point, TracedOutline } from './api';

/** The legacy preview's five camera buttons. */
export type ViewName = 'home' | 'top' | 'front' | 'right' | 'fit';

export const VIEWS: { name: ViewName; label: string }[] = [
  { name: 'home', label: 'Home' },
  { name: 'top', label: 'Top' },
  { name: 'front', label: 'Front' },
  { name: 'right', label: 'Right' },
  { name: 'fit', label: 'Fit' },
];

/** Camera vertical field of view, degrees (the legacy <Canvas camera={{ fov: 50 }}>). */
export const FOV_DEG = 50;
/** The margin a fit leaves around the model (the legacy <Bounds margin={1.15}>). */
export const VIEW_MARGIN = 1.15;
/** The angle above which an edge is drawn (the legacy EdgesGeometry(geo, 30)). */
export const EDGE_THRESHOLD_DEG = 30;
/** Grid floor: 10 mm cells, never smaller than the legacy 300 mm helper. */
export const GRID_STEP_MM = 10;
export const GRID_MIN_SIZE_MM = 300;

/** Four corners in the order the API wants: TL, TR, BR, BL. */
export type Quad = [Point, Point, Point, Point];

export function cornersFromPairs(pairs: [number, number][]): Point[] {
  return pairs.map(([x, y]) => ({ x, y }));
}

export function cornersToPairs(corners: Point[]): [number, number][] {
  return corners.map((p) => [p.x, p.y]);
}

/** Keep a dragged handle inside the photo. */
export function clampPoint(p: Point, width: number, height: number): Point {
  return {
    x: Math.min(Math.max(p.x, 0), width),
    y: Math.min(Math.max(p.y, 0), height),
  };
}

/** Order four corners TL, TR, BR, BL: the two highest points are the top edge, left to right. */
export function orderCorners(corners: Point[]): Quad {
  if (corners.length !== 4) throw new Error('a sheet needs exactly four corners');
  const byY = [...corners].sort((a, b) => a.y - b.y || a.x - b.x);
  const top = byY.slice(0, 2).sort((a, b) => a.x - b.x);
  const bottom = byY.slice(2).sort((a, b) => a.x - b.x);
  return [top[0], top[1], bottom[1], bottom[0]];
}

/** A starting quad inset from the photo's edges, for a photo where no sheet was found. */
export function insetQuad(width: number, height: number, inset = 0.12): Quad {
  const x0 = width * inset;
  const x1 = width * (1 - inset);
  const y0 = height * inset;
  const y1 = height * (1 - inset);
  return [
    { x: x0, y: y0 },
    { x: x1, y: y0 },
    { x: x1, y: y1 },
    { x: x0, y: y1 },
  ];
}

function round(v: number): number {
  return Math.round(v * 100) / 100;
}

/** An SVG `points` attribute for a polygon through `points` (image pixels). */
export function polygonPoints(points: Point[]): string {
  return points.map((p) => `${round(p.x)},${round(p.y)}`).join(' ');
}

/** An SVG path through `points`, shifted by `origin` (where the ring sits in the sheet). */
export function ringPath(points: Point[], origin: { x: number; y: number } = { x: 0, y: 0 }): string {
  if (points.length === 0) return '';
  const parts = points.map((p, i) => `${i === 0 ? 'M' : 'L'} ${round(origin.x + p.x)} ${round(origin.y + p.y)}`);
  return `${parts.join(' ')} Z`;
}

/** Every ring of a traced outline (outer ring first, then its holes), in sheet millimetres. */
export function outlinePaths(o: TracedOutline): string[] {
  const origin = { x: o.origin_mm[0], y: o.origin_mm[1] };
  return [ringPath(o.points, origin), ...o.holes.map((h) => ringPath(h, origin))];
}

/** The camera distance at which a sphere of `radius` fills the view with the margin. */
export function fitDistance(radius: number, fovDeg = FOV_DEG, margin = VIEW_MARGIN): number {
  const half = ((fovDeg * Math.PI) / 180) / 2;
  return (radius * margin) / Math.sin(half);
}

/** Orbit limits scaled to the model: close enough to inspect a pocket, far enough to see it whole. */
export function orbitLimits(radius: number): { min: number; max: number } {
  return { min: Math.max(0.4 * radius, 1), max: 8 * radius };
}

/** A grid floor that covers the model: 10 mm cells, at least the legacy 300 mm / 30 divisions. */
export function gridFor(radius: number): { size: number; divisions: number; step: number } {
  const needed = Math.ceil((radius * 4) / GRID_STEP_MM) * GRID_STEP_MM;
  const size = Math.max(GRID_MIN_SIZE_MM, needed);
  return { size, divisions: size / GRID_STEP_MM, step: GRID_STEP_MM };
}

/**
 * Where a view button puts the camera, `d` mm from the origin: the legacy preview's angles.
 * `fit` keeps the current direction and only changes the distance.
 */
export function viewPosition(
  view: ViewName,
  d: number,
  current?: [number, number, number],
): [number, number, number] {
  switch (view) {
    case 'home':
      return [0, d * 0.7, d * 0.7];
    case 'top':
      return [0, d, 0.01];
    case 'front':
      return [0, 0.01, d];
    case 'right':
      return [d, 0.01, 0.01];
    case 'fit': {
      if (!current) return [0, d * 0.7, d * 0.7];
      const len = Math.hypot(current[0], current[1], current[2]);
      if (len < 1e-9) return [0, d * 0.7, d * 0.7];
      return [(current[0] / len) * d, (current[1] / len) * d, (current[2] / len) * d];
    }
  }
}

/**
 * The strongest candidate's index: the largest by bounding-box area, or null when there are none.
 * Keeps a stray speck from being picked over the tool.
 */
export function largestOutline(outlines: TracedOutline[]): number | null {
  if (outlines.length === 0) return null;
  let best = 0;
  let bestArea = -1;
  outlines.forEach((o, i) => {
    const area = o.width_mm * o.height_mm;
    if (area > bestArea) {
      bestArea = area;
      best = i;
    }
  });
  return best;
}

/** A symmetry score (0..1) as the percent the step shows. */
export function symmetryPercent(score: number): string {
  const clamped = Math.min(1, Math.max(0, score));
  return `${Math.round(clamped * 100)}%`;
}

/** "0.50" for a smoothing level in 0..1, clamped to the range the API accepts. */
export function smoothLevelLabel(level: number): string {
  const clamped = Math.min(Math.max(level, 0), 1);
  return clamped.toFixed(2);
}

/** "24.3 s" for a duration in milliseconds. */
export function formatSeconds(ms: number): string {
  return `${(Math.max(ms, 0) / 1000).toFixed(1)} s`;
}
