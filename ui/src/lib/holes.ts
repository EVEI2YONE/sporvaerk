// A finger notch on a tool's long edge: the legacy pinch-notch rule (44 × 26 mm stadium
// straddling the middle of the long side, rotation 0 for a wide or square tool and 90 for a
// tall one). A hole at the tool's centre is inside the pocket and cuts nothing, so the add
// button posts this notch instead.
//
// The numbers are the legacy app's (M27); no size is computed here beyond the outline's own
// bounding-box edge, and the hole frame is the tool's own frame.
//
// `notchDip` looks for a real notch-shaped concavity on the long edge first: a run of the
// ring that turns inward (reflex against the ring's winding) whose mouth endpoints both lie
// on the long edge line, no wider than the notch, and 5-26 mm deep. A taper or a shallow
// ripple is not a notch (measured on the real traced outlines), so the midpoint rule stands
// when nothing qualifies.

import type { Cut, Point } from './api';

/** The pinch notch's length along the edge and its depth across it, millimetres. */
export const NOTCH_LENGTH_MM = 44;
export const NOTCH_THICKNESS_MM = 26;

/**
 * The notch to add for a tool outline: a stadium centred on the middle of the long edge.
 * Wide or square tools put it on the top edge (rotation 0); tall tools on the left edge
 * (rotation 90). Null when the outline has no measurable edge.
 */
export function notchAtLongEdge(outline: Point[]): Cut | null {
  if (outline.length < 2) return null;
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const p of outline) {
    minX = Math.min(minX, p.x);
    maxX = Math.max(maxX, p.x);
    minY = Math.min(minY, p.y);
    maxY = Math.max(maxY, p.y);
  }
  const w = maxX - minX;
  const h = maxY - minY;
  if (w <= 0 && h <= 0) return null;
  const tall = h > w;
  return {
    x: tall ? minX : (minX + maxX) / 2,
    y: tall ? (minY + maxY) / 2 : minY,
    radius: NOTCH_LENGTH_MM / 2,
    shape: 'stadium',
    width: NOTCH_LENGTH_MM,
    height: NOTCH_THICKNESS_MM,
    rotation: tall ? 90 : 0,
    corner_radius: null,
    depth_override: null,
  };
}

/** The floor for a notch-shaped dip's sagitta (how far the run bellies in), millimetres. */
export const NOTCH_DIP_MIN_MM = 5;
/** The ceiling: a deeper concavity is not a pinch notch. */
export const NOTCH_DIP_MAX_MM = 26;
/** How close a mouth endpoint must be to the long edge line to count as opening onto it. */
export const NOTCH_EDGE_TOL_MM = 1.5;

/** One notch-shaped dip on the outline's long edge. */
export interface NotchDip {
  /** The midpoint of the mouth chord, in the tool's own frame. */
  centre: Point;
  /** How far the run bellies inside the mouth chord, mm. */
  sagitta: number;
  /** The mouth chord's width, mm. */
  mouth: number;
  /** 0 on the top edge (wide/square tool), 90 on the left edge (tall tool). */
  rotation: 0 | 90;
}

interface Bounds {
  minX: number;
  maxX: number;
  minY: number;
  maxY: number;
  w: number;
  h: number;
  tall: boolean;
}

function boundsOf(outline: Point[]): Bounds | null {
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const p of outline) {
    minX = Math.min(minX, p.x);
    maxX = Math.max(maxX, p.x);
    minY = Math.min(minY, p.y);
    maxY = Math.max(maxY, p.y);
  }
  const w = maxX - minX;
  const h = maxY - minY;
  if (w <= 0 && h <= 0) return null;
  return { minX, maxX, minY, maxY, w, h, tall: h > w };
}

function signedArea(outline: Point[]): number {
  let s = 0;
  for (let i = 0; i < outline.length; i++) {
    const a = outline[i];
    const b = outline[(i + 1) % outline.length];
    s += a.x * b.y - b.x * a.y;
  }
  return s;
}

/** The deepest notch-shaped dip on the long edge, or null when nothing qualifies. */
export function notchDip(outline: Point[]): NotchDip | null {
  const n = outline.length;
  if (n < 3) return null;
  const b = boundsOf(outline);
  if (!b) return null;
  const winding = signedArea(outline) >= 0 ? 1 : -1;
  const inward = (p: Point) => (b.tall ? p.x - b.minX : p.y - b.minY);
  const isReflex = (i: number) => {
    const a = outline[(i - 1 + n) % n];
    const p = outline[i];
    const c = outline[(i + 1) % n];
    const cross = (p.x - a.x) * (c.y - p.y) - (p.y - a.y) * (c.x - p.x);
    return cross * winding < 0;
  };

  let best: NotchDip | null = null;
  let i = 0;
  while (i < n) {
    if (!isReflex(i)) {
      i++;
      continue;
    }
    const start = i;
    while (i < n && isReflex(i)) i++;
    const end = i - 1;
    const a = outline[(start - 1 + n) % n];
    const c = outline[(end + 1) % n];
    const mouth = Math.hypot(c.x - a.x, c.y - a.y);
    if (mouth > NOTCH_LENGTH_MM) continue;
    // the run must open onto the long edge line: both mouth endpoints sit on it
    if (inward(a) > NOTCH_EDGE_TOL_MM || inward(c) > NOTCH_EDGE_TOL_MM) continue;
    const len = mouth || 1;
    let sag = 0;
    for (let k = start; k <= end; k++) {
      const p = outline[k];
      const d = Math.abs((c.x - a.x) * (p.y - a.y) - (c.y - a.y) * (p.x - a.x)) / len;
      if (d > sag) sag = d;
    }
    if (sag < NOTCH_DIP_MIN_MM || sag > NOTCH_DIP_MAX_MM) continue;
    if (!best || sag > best.sagitta) {
      best = {
        centre: { x: (a.x + c.x) / 2, y: (a.y + c.y) / 2 },
        sagitta: sag,
        mouth,
        rotation: b.tall ? 90 : 0,
      };
    }
  }
  return best;
}

/** The notch for an outline: at a qualifying dip on the long edge, else at the midpoint. */
export function notchFromOutline(outline: Point[]): Cut | null {
  const dip = notchDip(outline);
  if (!dip) return notchAtLongEdge(outline);
  return {
    x: dip.centre.x,
    y: dip.centre.y,
    radius: NOTCH_LENGTH_MM / 2,
    shape: 'stadium',
    width: NOTCH_LENGTH_MM,
    height: NOTCH_THICKNESS_MM,
    rotation: dip.rotation,
    corner_radius: null,
    depth_override: null,
  };
}
