// The bin view's side drawer: pure summaries for its collapsible sections and the named
// clearance chips. Every value shown comes from what the API or the user typed — no rule
// of the bin lives here.

import { GRID_PITCH_MM, type Grid } from './layout';

/** The named clearance presets the panel offers under the clearance field (mm). */
export const CLEARANCE_PRESETS: readonly { name: string; mm: number }[] = [
  { name: 'Snug', mm: 0.5 },
  { name: 'Standard', mm: 1 },
  { name: 'Loose', mm: 2 },
  { name: 'Roomy', mm: 3 },
];

/** The chip whose value matches within 0.05 mm, or null for an in-between value. */
export function activeClearancePreset(mm: number): string | null {
  const hit = CLEARANCE_PRESETS.find((p) => Math.abs(p.mm - mm) <= 0.05);
  return hit ? hit.name : null;
}

function mm(v: number): string {
  return Number.isInteger(v) ? String(v) : v.toFixed(1);
}

/** Dimensions section summary: height units and the grid with its millimetre size. */
export function dimensionsSummary(heightUnits: number, grid: Grid | null, hasTool: boolean): string {
  if (!hasTool) return 'no tool';
  const h = Number.isFinite(heightUnits) ? `${mm(heightUnits)} u` : 'height ?';
  if (!grid) return `${h} · grid fits on generate`;
  const w = grid.x * GRID_PITCH_MM;
  const d = grid.y * GRID_PITCH_MM;
  return `${h} · ${grid.x}×${grid.y} · ${mm(w)} × ${mm(d)} mm`;
}

/** Cutout section summary: depth, clearance and the top chamfer. */
export function cutoutSummary(depth: number, clearance: number, chamfer: number): string {
  const d = Number.isFinite(depth) ? `${mm(depth)} mm deep` : 'depth ?';
  const c = Number.isFinite(clearance) ? `clearance ${mm(clearance)} mm` : 'clearance ?';
  const ch = !Number.isFinite(chamfer) || chamfer <= 0 ? 'no chamfer' : `chamfer ${mm(chamfer)} mm`;
  return `${d} · ${c} · ${ch}`;
}

/** Base section summary: the stacking lip and the magnets. */
export function baseSummary(lip: boolean, magnets: boolean): string {
  return `${lip ? 'stacking lip' : 'no lip'} · ${magnets ? 'magnets' : 'no magnets'}`;
}

/** Board section summary: placed tools, snap step and the save state. */
export function boardSummary(count: number, snapStep: number, saveState: string): string {
  const tools = `${count} ${count === 1 ? 'tool' : 'tools'}`;
  const snap = snapStep > 0 ? `snap ${snapStep} mm` : 'snap off';
  const save =
    saveState === 'saving' ? 'saving…' : saveState === 'saved' ? 'saved' : saveState === 'failed' ? 'not saved' : '';
  return save ? `${tools} · ${snap} · ${save}` : `${tools} · ${snap}`;
}

/** Tool section summary: the measured thickness and the profile's station count. */
export function toolSummary(tool: {
  thickness_mm: number | null;
  stations: unknown[];
}): string {
  if (tool.thickness_mm === null && tool.stations.length === 0) return 'no thickness profile';
  const parts: string[] = [];
  if (tool.thickness_mm !== null) parts.push(`thickness ${mm(tool.thickness_mm)} mm`);
  if (tool.stations.length > 0) {
    parts.push(`${tool.stations.length} station${tool.stations.length === 1 ? '' : 's'}`);
  }
  return parts.join(' · ');
}
