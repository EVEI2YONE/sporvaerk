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

/** One-line hints for the drawer's parameters, shown as the labels' title text. */
export const PARAM_HINTS = {
  height_units: 'Each unit is 7 mm: 4 units make a 28 mm wall.',
  cutout_depth: "How deep each pocket is cut; the bin's height caps it.",
  chamfer: "Bevel on the pocket's top edge; 0 leaves it sharp.",
  clearance: 'Gap around each pocket so a tool drops in and lifts out.',
  padding: 'Material kept between pockets and to the wall.',
  lip: 'The lip that lets a bin stack on another.',
  magnets: 'Magnet pockets in the base.',
} as const;

/** The chip whose value matches within 0.05 mm, or null for an in-between value. */
export function activeClearancePreset(mm: number): string | null {
  const hit = CLEARANCE_PRESETS.find((p) => Math.abs(p.mm - mm) <= 0.05);
  return hit ? hit.name : null;
}

/** Height units slider: whole Gridfinity units, 1 to the tray generator's 20-unit ceiling. */
export const HEIGHT_UNITS_RANGE = { min: 1, max: 20, step: 1 } as const;

/** Clearance slider: 0 to 5 mm in 0.05 mm steps (the chips sit at 0.5..3). */
export const CLEARANCE_RANGE = { min: 0, max: 5, step: 0.05 } as const;

/** Top chamfer slider: 0 to 5 mm in 0.25 mm steps. */
export const CHAMFER_RANGE = { min: 0, max: 5, step: 0.25 } as const;

/** Padding slider: material kept around the pockets, 0 to 10 mm in 0.5 mm steps (the
 *  legacy sidebar's range). */
export const PADDING_RANGE = { min: 0, max: 10, step: 0.5 } as const;

/** The pocket depth ceiling the API reported (x-sporvaerk-max-depth-mm), mm, or null. */
export function parseMaxDepth(raw: string | null | undefined): number | null {
  if (raw === null || raw === undefined || raw.trim() === '') return null;
  const n = Number(raw);
  return Number.isFinite(n) && n > 0 ? n : null;
}

/** The cutout depth slider: the API's 5 mm floor up to the ceiling its answer reported.
 *  Until an answer names the ceiling it spans the default 20 mm depth. */
export function depthSlider(ceiling: number | null): { min: number; max: number; step: number } {
  const max = ceiling ?? 20;
  return { min: Math.min(5, max), max, step: 0.25 };
}

/** A field's text as the number a range input shows: clamped into the span, else its min. */
export function sliderValue(text: string | number, span: { min: number; max: number }): number {
  const n = typeof text === 'number' ? text : Number(text);
  if (!Number.isFinite(n)) return span.min;
  return Math.min(span.max, Math.max(span.min, n));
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

/** Cutout section summary: depth, clearance, the top chamfer and any padding. */
export function cutoutSummary(
  depth: number,
  clearance: number,
  chamfer: number,
  padding = 0,
): string {
  const d = Number.isFinite(depth) ? `${mm(depth)} mm deep` : 'depth ?';
  const c = Number.isFinite(clearance) ? `clearance ${mm(clearance)} mm` : 'clearance ?';
  const ch = !Number.isFinite(chamfer) || chamfer <= 0 ? 'no chamfer' : `chamfer ${mm(chamfer)} mm`;
  const pad = !Number.isFinite(padding) || padding <= 0 ? '' : ` · padding ${mm(padding)} mm`;
  return `${d} · ${c} · ${ch}${pad}`;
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
