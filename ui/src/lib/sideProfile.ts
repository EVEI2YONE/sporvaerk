// A thickness profile read from a side photo: the tool lying on its side is traced like any
// other, and the height of each slice of that outline is the tool's thickness there.

import type { Point, Station, Traced } from './api';

export const SIDE_STATIONS = 8;

/** Extra photos of the tool being traced, by view, held until the tool is saved. */
/** A side photo's scale, by its paper's corners or by a length measured with a caliper, in the
 *  photo's own pixels. */
export type Sheet = {
  id: number;
  width: number;
  height: number;
  mode: 'sheet' | 'reference';
  paper: string;
  corners: Point[];
  start: Point;
  end: Point;
  mm: string;
  /** Its photo has been on the left pane at least once, which qualifies it to be traced. */
  seen?: boolean;
};

export type ToolShots = {
  files: Record<string, File>;
  /** Each uploaded photo and how it is to be scaled. */
  sheets?: Record<string, Sheet>;
  /** Why a photo's upload or trace failed. */
  errors?: Record<string, string>;
  /** Each photo that could be traced: its session, and the outline as it now stands. */
  traces?: Record<string, { id: number; traced: Traced }>;
  /** The traced outline of the side photo in `sideView`: it sets the depth. */
  side?: Point[];
  sideView?: string;
  /** How a side photo is shown in the pane. */
  turns?: Record<string, Turn>;
  /** The photo edge each view's tool has its top at (an end photo: its front), where said:
   *  0 up, 1 right, 2 bottom, 3 left. */
  tops?: Record<string, number>;
  /** The step each photo still being read is on, by view; unset when none is. */
  reading?: Record<string, string>;
};

/** A caliper scale needs its length typed; the paper's corners are usable as they are. */
export const hasScale = (s: Sheet) => s.mode === 'sheet' || Number(s.mm) > 0;

/** Where a photo stands: the step it is on or what came of it; `!` until it has been opened. */
export function shotState(s: ToolShots, view: string): string {
  if (!s.files[view]) return '';
  if (s.reading?.[view]) return s.reading[view];
  if (s.errors?.[view]) return 'Failed';
  if (s.traces?.[view]) return 'Done';
  const sheet = s.sheets?.[view];
  if (!sheet) return '';
  if (!sheet.seen) return '!';
  return hasScale(sheet) ? 'Ready' : 'Needs length';
}

/** A photo mirrored left to right, then turned in quarter turns clockwise. */
export type Turn = { quarter: number; mirror: boolean };
export const NO_TURN: Turn = { quarter: 0, mirror: false };

/** A direction on the photo as it shows on screen, and back. */
export function turnVector({ x, y }: Point, t: Turn): Point {
  let [u, v] = [t.mirror ? -x : x, y];
  for (let i = 0; i < t.quarter; i++) [u, v] = [-v, u];
  return { x: u, y: v };
}
export function unturnVector({ x, y }: Point, t: Turn): Point {
  let [u, v] = [x, y];
  for (let i = 0; i < t.quarter; i++) [u, v] = [v, -u];
  return { x: t.mirror ? -u : u, y: v };
}

/** The next turn for each button, as seen on screen. */
export const rotated = (t: Turn): Turn => ({ ...t, quarter: (t.quarter + 1) % 4 });
export const flippedAcross = (t: Turn): Turn => ({ quarter: (4 - t.quarter) % 4, mirror: !t.mirror });
export const flippedDown = (t: Turn): Turn => ({ quarter: (6 - t.quarter) % 4, mirror: !t.mirror });

/** The screen edge a photo's edge shows on. */
export const shownEdge = (edge: number, t: Turn) => ((t.mirror ? (4 - edge) % 4 : edge) + t.quarter) % 4;

/** Where the top is when not said: up for an outline that stands, left for one lying down. */
export function defaultTop(ring: Point[]): number {
  const xs = ring.map((p) => p.x);
  const ys = ring.map((p) => p.y);
  return Math.max(...ys) - Math.min(...ys) >= Math.max(...xs) - Math.min(...xs) ? 0 : 3;
}

/** What Generate traces (looked at, scalable, no outline yet) and why it leaves others out. */
export function generatable(s: ToolShots) {
  const waiting = Object.keys(s.files).filter((v) => s.sheets?.[v] && !s.traces?.[v] && !s.reading?.[v]);
  const ready = waiting.filter((v) => s.sheets![v].seen && hasScale(s.sheets![v]));
  const unseen = waiting.filter((v) => !s.sheets![v].seen).length;
  const unmeasured = waiting.length - ready.length - unseen;
  const left = [unseen && `${unseen} not opened yet`, unmeasured && `${unmeasured} with no caliper length`]
    .filter(Boolean)
    .join(', ');
  let why = '';
  if (left) why = `${ready.length ? 'Skipping' : 'Nothing to generate yet:'} ${left}.`;
  else if (!ready.length && !s.reading) why = 'Every photo has its outline. Regenerate redoes one.';
  return { ready, why };
}

/** A ring as (along, across) pairs on the axis through its top, and its reach along it. `back`
 *  says the top is at the far end. */
function lengthways(ring: Point[], top = defaultTop(ring)) {
  const deg = top % 2 ? 0 : 90;
  const uv = ring.map((p) => (deg === 90 ? { u: p.y, v: p.x } : { u: p.x, v: p.y }));
  const lo = Math.min(...uv.map((p) => p.u));
  return { deg, uv, lo, span: Math.max(...uv.map((p) => p.u)) - lo, back: top === 1 || top === 2 };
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

/** Stations along the tool's outline from its side outline, matched from top to top by fraction
 *  of length. */
export function profileFromSide(side: Point[], outline: Point[], sideTop?: number, frontTop?: number) {
  const from = lengthways(side, sideTop);
  const to = lengthways(outline, frontTop);
  const stations: Station[] = Array.from({ length: SIDE_STATIONS }, (_, k) => {
    const slice = from.span / SIDE_STATIONS;
    const i = from.back ? SIDE_STATIONS - 1 - k : k;
    const thickness = across(from.uv, from.lo + i * slice, from.lo + (i + 1) * slice);
    const f = (k + 0.5) / SIDE_STATIONS;
    return {
      u: to.lo + (to.back ? 1 - f : f) * to.span,
      thickness_mm: Math.round(thickness * 10) / 10,
    };
  })
    .filter((s) => s.thickness_mm > 0)
    .sort((a, b) => a.u - b.u);
  return { stations, axisDeg: to.deg, sideLength: from.span, toolLength: to.span };
}

/** The depth the traced side photo gives the outline, by the tops marked on both. */
export const sideDepth = (s: ToolShots, outline: Point[]) =>
  profileFromSide(s.side!, outline, s.tops?.[s.sideView!], s.tops?.front);
