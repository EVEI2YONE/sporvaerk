// The board's pure transitions: adding, updating and removing a placed tool, seeding the
// first one, and which requests omit the grid (a fit) versus keep it. Pinned by vitest so the
// fit-vs-keep rule is not buried in a component.

import type { Placement, Point } from './api';
import { clampPlacement, gridCentre, halfExtent, type Grid } from './layout';

/** Replace the placement for that tool, or append it when the tool is not on the board. */
export function upsertPlacement(list: Placement[], p: Placement): Placement[] {
  const i = list.findIndex((q) => q.tool_id === p.tool_id);
  if (i < 0) return [...list, p];
  return list.map((q, k) => (k === i ? p : q));
}

/** Drop a tool from the board; an absent id leaves the list as is. */
export function removePlacement(list: Placement[], toolId: number): Placement[] {
  return list.filter((p) => p.tool_id !== toolId);
}

/** A placement at the grid's centre, clamped to the inset the API reported. With no grid yet
 *  it starts at the origin — a fit request will centre it. */
export function seedPlacement(
  toolId: number,
  grid: Grid | null,
  outline: Point[],
  insetMm: number,
): Placement {
  if (!grid) return { tool_id: toolId, x_mm: 0, y_mm: 0, rotation_deg: 0 };
  const c = gridCentre(grid);
  return clampPlacement(
    { tool_id: toolId, x_mm: c.x, y_mm: c.y, rotation_deg: 0 },
    grid,
    outline,
    insetMm,
  );
}

/** Add a tool to the board. Already placed → the same list back. Alone → the grid's centre.
 *  Otherwise just right of everything already placed (5 mm gap). The caller follows an add
 *  with a fit, which grows the grid to hold the group — clamping to the old grid here would
 *  pull the new tool back on top of the placed one. */
export function addPlacement(
  list: Placement[],
  toolId: number,
  outline: Point[],
  outlines: Map<number, Point[]>,
  grid: Grid | null,
  insetMm: number,
): Placement[] {
  if (list.some((p) => p.tool_id === toolId)) return list;
  if (list.length === 0 || !grid) {
    return [...list, seedPlacement(toolId, grid, outline, insetMm)];
  }
  let right = -Infinity;
  let cy = 0;
  for (const p of list) {
    const half = halfExtent(outlines.get(p.tool_id) ?? [], p.rotation_deg);
    right = Math.max(right, p.x_mm + half.x);
    cy += p.y_mm;
  }
  cy /= list.length;
  const half = halfExtent(outline, 0);
  const next: Placement = {
    tool_id: toolId,
    x_mm: right + 5 + half.x,
    y_mm: cy,
    rotation_deg: 0,
  };
  return [...list, next];
}

/**
 * Which grid a request names. `fit` omits it (the API sizes the grid to the placed pockets and
 * centres the group); `keep` sends the current grid so the placements are honoured exactly as
 * sent. Fitting re-centres the group, so it belongs to add / remove / Fit — never to a drag or
 * a turn, which would bounce the tool.
 */
export type RequestMode = 'fit' | 'keep';

export function gridFor(
  mode: RequestMode,
  grid: Grid | null,
): { grid_x: number; grid_y: number } | null {
  if (mode === 'fit' || !grid) return null;
  return { grid_x: grid.x, grid_y: grid.y };
}

/** A drag keeps the grid (the group is not re-centred under the pointer); a turn changes the
 *  room the pocket needs, so it fits — a pocket turned 90 degrees can be wider than the bin. */
export function modeFor(prev: Placement, next: Placement): RequestMode {
  return prev.rotation_deg === next.rotation_deg ? 'keep' : 'fit';
}
