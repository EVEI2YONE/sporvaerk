// The home page's stage machine: one drop of a photo runs sheet → scale → trace on its own.
// Pure, so vitest settles the order and the wording in the node environment.
import type { Uploaded, Traced } from './api';

/** What the uploader is doing right now, in the order it happens. */
export type Stage = 'idle' | 'reading' | 'sheet' | 'scale' | 'trace' | 'done';

export const STAGES: { id: Stage; label: string; hint: string }[] = [
  { id: 'reading', label: 'Reading the photo', hint: 'Decoding it and looking for a sheet of paper.' },
  { id: 'sheet', label: 'Finding the sheet', hint: 'The four paper corners the detector sees.' },
  { id: 'scale', label: 'Scaling it', hint: 'Warping the sheet top-down at 0.1 mm per pixel.' },
  { id: 'trace', label: 'Tracing the tool', hint: 'The model runs here — a few seconds on CPU.' },
  { id: 'done', label: 'Done', hint: 'The outline is ready to check and save.' },
];

/** The stages the page is past while `stage` is the one in progress. */
export function stageIndex(stage: Stage): number {
  if (stage === 'idle') return -1;
  return STAGES.findIndex((s) => s.id === stage);
}

/**
 * What the upload needs next, decided from the API's own answers — no rule of our own:
 * the sheet is only auto-applied when the detector found one, and only a scaled session
 * can be traced.
 */
export function uploadPath(uploaded: Uploaded): {
  /** The detected sheet's name, when there is one to use without asking. */
  paper: string | null;
  corners: [number, number][] | null;
  /** Whether a sheet was detected at all (false → the user places the corners by hand). */
  detected: boolean;
  /** Whether the photo can be scaled and traced with no input. */
  automatic: boolean;
} {
  const corners = uploaded.trace.corners && uploaded.paper ? (uploaded.trace.corners as [number, number][]) : null;
  const detected = corners !== null;
  return {
    paper: uploaded.paper,
    corners,
    detected,
    automatic: detected,
  };
}

/** The one-line summary of what a finished trace found, for the toast and the card. */
export function traceSummary(traced: Traced): { count: number; widthMm: number; heightMm: number; points: number } {
  const largest = traced.outlines.reduce(
    (best, o) => (o.width_mm * o.height_mm > best.width_mm * best.height_mm ? o : best),
    traced.outlines[0] ?? { width_mm: 0, height_mm: 0, points: [] },
  );
  return {
    count: traced.outlines.length,
    widthMm: largest.width_mm,
    heightMm: largest.height_mm,
    points: largest.points.length,
  };
}

/** "56.8 × 198.5 mm" for an outline's bounding box. */
export function sizeLabel(tool: { outline: { x: number; y: number }[] }): string {
  if (tool.outline.length === 0) return 'no outline';
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const p of tool.outline) {
    minX = Math.min(minX, p.x);
    maxX = Math.max(maxX, p.x);
    minY = Math.min(minY, p.y);
    maxY = Math.max(maxY, p.y);
  }
  return `${(maxX - minX).toFixed(1)} × ${(maxY - minY).toFixed(1)} mm`;
}

/** The hint under a card's name: size, points and thickness, in that order. */
export function toolCardMeta(tool: {
  outline: { x: number; y: number }[];
  thickness_mm: number | null;
}): string {
  const parts = [sizeLabel(tool)];
  if (tool.outline.length > 0) parts.push(`${tool.outline.length} pts`);
  parts.push(tool.thickness_mm === null ? 'no thickness' : `${tool.thickness_mm} mm thick`);
  return parts.join(' · ');
}

/** "Just now" / "3 h ago" / "2 days ago" — relative enough to scan a list of recent tools. */
export function whenLabel(ms: number, now: number = Date.now()): string {
  const s = Math.max(0, Math.round((now - ms) / 1000));
  if (s < 45) return 'just now';
  if (s < 3600) return `${Math.round(s / 60)} min ago`;
  if (s < 86400) return `${Math.round(s / 3600)} h ago`;
  return `${Math.round(s / 86400)} d ago`;
}

/** Filter tools by a free-text name query, case-insensitively. */
export function filterTools<T extends { name: string }>(tools: T[], query: string): T[] {
  const q = query.trim().toLowerCase();
  if (q === '') return tools;
  return tools.filter((t) => t.name.toLowerCase().includes(q));
}
