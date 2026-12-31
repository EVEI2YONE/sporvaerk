// A thickness profile read from a side photo: the tool lying on its side is traced like any
// other, and the height of each slice of that outline is the tool's thickness there.

import type { Point, Station, Traced } from './api';

export const SIDE_STATIONS = 8;

/** Extra photos of the tool being traced, by view, held until the tool is saved. */
export type ToolShots = {
  files: Record<string, File>;
  /** Each uploaded photo and the sheet corners on it, in its own pixels; `set` once confirmed. */
  sheets?: Record<string, { id: number; width: number; height: number; paper: string; corners: Point[]; set?: boolean }>;
  /** Why a photo's upload or trace failed. */
  errors?: Record<string, string>;
  /** Each photo that could be traced: its session, and the outline as it now stands. */
  traces?: Record<string, { id: number; traced: Traced }>;
  /** The traced outline of the side photo in `sideView`: it sets the depth. */
  side?: Point[];
  sideView?: string;
  flip?: boolean;
  /** The step each photo still being read is on, by view; unset when none is. */
  reading?: Record<string, string>;
};

/** Where a photo stands: the step it is on, or what it waits for. Empty without a photo. */
export function shotState(s: ToolShots, view: string): string {
  if (!s.files[view]) return '';
  if (s.reading?.[view]) return s.reading[view];
  if (s.errors?.[view]) return 'Failed';
  if (s.traces?.[view]) return 'Done';
  return s.sheets?.[view]?.set ? 'Ready to trace' : 'Needs points';
}

/** A ring as (along, across) pairs on its longer side, and its reach along it. */
function lengthways(ring: Point[]) {
  const xs = ring.map((p) => p.x);
  const ys = ring.map((p) => p.y);
  const deg = Math.max(...ys) - Math.min(...ys) >= Math.max(...xs) - Math.min(...xs) ? 90 : 0;
  const uv = ring.map((p) => (deg === 90 ? { u: p.y, v: p.x } : { u: p.x, v: p.y }));
  const lo = Math.min(...uv.map((p) => p.u));
  return { deg, uv, lo, span: Math.max(...uv.map((p) => p.u)) - lo };
}

/** The ring's extent across, within the slice from `a` to `b` along. */
function across(uv: { u: number; v: number }[], a: number, b: number): number {
  const vs: number[] = [];
  uv.forEach((p, i) => {
    const q = uv[(i + 1) % uv.length];
    if (p.u >= a && p.u <= b) vs.push(p.v);
    for (const at of [a, b]) {
      if ((p.u - at) * (q.u - at) < 0) vs.push(p.v + ((q.v - p.v) * (at - p.u)) / (q.u - p.u));
    }
  });
  return vs.length ? Math.max(...vs) - Math.min(...vs) : 0;
}

/** Stations along the tool's outline from its side outline, matched end to end by fraction of
 *  length. `flip` swaps which end of the side photo is which. */
export function profileFromSide(side: Point[], outline: Point[], flip = false) {
  const from = lengthways(side);
  const to = lengthways(outline);
  const stations: Station[] = Array.from({ length: SIDE_STATIONS }, (_, k) => {
    const slice = from.span / SIDE_STATIONS;
    const thickness = across(from.uv, from.lo + k * slice, from.lo + (k + 1) * slice);
    const f = (k + 0.5) / SIDE_STATIONS;
    return {
      u: to.lo + (flip ? 1 - f : f) * to.span,
      thickness_mm: Math.round(thickness * 10) / 10,
    };
  })
    .filter((s) => s.thickness_mm > 0)
    .sort((a, b) => a.u - b.u);
  return { stations, axisDeg: to.deg, sideLength: from.span, toolLength: to.span };
}
