// The 2D layout plane's pure rules: the drawing pitch, the grid header the API reported,
// where a tool sits, how a drag or a quarter turn moves it. No size, inset or clearance rule
// lives here — the backend owns those; this only says where the plane draws things.

import type { Placement, Point } from './api';

export type { Placement };

/** The Gridfinity pitch in millimetres. The plane's viewBox is the grid in millimetres, so
 *  the pitch only scales the drawing. */
export const GRID_PITCH_MM = 42;

export interface Grid {
  x: number;
  y: number;
}

/** The API's `x-sporvaerk-grid` header ("3x4") as numbers, or null when absent or unreadable. */
export function parseGrid(grid: string | null | undefined): Grid | null {
  if (!grid) return null;
  const m = /^\s*([0-9.]+)\s*x\s*([0-9.]+)\s*$/.exec(grid);
  if (!m) return null;
  const x = Number(m[1]);
  const y = Number(m[2]);
  if (!Number.isFinite(x) || !Number.isFinite(y) || x <= 0 || y <= 0) return null;
  return { x, y };
}

/** The bin's size in millimetres on the plane (the grid times its pitch). */
export function gridMm(grid: Grid): { width: number; height: number } {
  return { width: grid.x * GRID_PITCH_MM, height: grid.y * GRID_PITCH_MM };
}

/** The centre of a grid, in millimetres: where a single tool's bin centres its pocket. */
export function gridCentre(grid: Grid): { x: number; y: number } {
  return { x: (grid.x * GRID_PITCH_MM) / 2, y: (grid.y * GRID_PITCH_MM) / 2 };
}

/** A tool outline's bounding box centre in its own frame. */
export function outlineCentre(points: Point[]): { x: number; y: number } {
  if (points.length === 0) return { x: 0, y: 0 };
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
  return { x: (minX + maxX) / 2, y: (minY + maxY) / 2 };
}

/** A tool outline drawn on the plane: rotated by the quarter turn about its own centre and
 *  placed so that centre lands on the placement's centre. */
export function placedPoints(outline: Point[], placement: Placement): Point[] {
  const c = outlineCentre(outline);
  const rad = (placement.rotation_deg * Math.PI) / 180;
  const cos = Math.cos(rad);
  const sin = Math.sin(rad);
  return outline.map((p) => {
    const dx = p.x - c.x;
    const dy = p.y - c.y;
    return {
      x: placement.x_mm + dx * cos - dy * sin,
      y: placement.y_mm + dx * sin + dy * cos,
    };
  });
}

/** A normalised quarter turn in [0, 360). */
export function normaliseDegrees(deg: number): number {
  return ((deg % 360) + 360) % 360;
}

/** Half the drawn bounding box of an outline at a quarter turn: the room a placement needs
 *  around its centre so the whole outline stays on the board. */
export function halfExtent(outline: Point[], rotationDeg: number): { x: number; y: number } {
  if (outline.length === 0) return { x: 0, y: 0 };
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
  const w = (maxX - minX) / 2;
  const h = (maxY - minY) / 2;
  const q = normaliseDegrees(rotationDeg);
  return q === 90 || q === 270 ? { x: h, y: w } : { x: w, y: h };
}

/** Keep a placement on the board: its centre is clamped so the outline, at its quarter turn,
 *  stays inside the grid. A tool larger than the board is centred. */
export function clampPlacement(p: Placement, grid: Grid, outline: Point[] = []): Placement {
  const { width, height } = gridMm(grid);
  const half = halfExtent(outline, p.rotation_deg);
  const loX = Math.min(half.x, width / 2);
  const hiX = Math.max(width - half.x, width / 2);
  const loY = Math.min(half.y, height / 2);
  const hiY = Math.max(height - half.y, height / 2);
  return {
    ...p,
    x_mm: round(Math.min(Math.max(p.x_mm, loX), hiX)),
    y_mm: round(Math.min(Math.max(p.y_mm, loY), hiY)),
  };
}

/** Turn a placement by `delta` degrees (a quarter turn's step is 90), kept on the board. */
export function turnPlacement(
  p: Placement,
  delta = 90,
  grid?: Grid,
  outline: Point[] = [],
): Placement {
  const turned = { ...p, rotation_deg: normaliseDegrees(p.rotation_deg + delta) };
  return grid ? clampPlacement(turned, grid, outline) : turned;
}

/** Move a placement by a drag delta in millimetres, clamped so the outline stays on the
 *  board (the plane never lets a tool be dragged off the grid). */
export function dragPlacement(
  p: Placement,
  dxMm: number,
  dyMm: number,
  grid: Grid,
  outline: Point[] = [],
): Placement {
  return clampPlacement({ ...p, x_mm: p.x_mm + dxMm, y_mm: p.y_mm + dyMm }, grid, outline);
}

function round(v: number): number {
  return Math.round(v * 100) / 100;
}
