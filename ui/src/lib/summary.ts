// One-line summaries of what each inspector section resolved, derived from the values the
// API answered only — the UI holds no rule of its own. Pure, so vitest settles them.

/** "A4 · 0.1000 mm/px" for a sheet scale, "0.1000 mm/px" for a caliper, else what is missing. */
export function scaleSummary(
  mmPerPx: number | null,
  sheet: string | null,
  mode: string | null,
): string {
  if (mmPerPx === null) return 'not scaled yet';
  const rate = `${mmPerPx.toFixed(4)} mm/px`;
  return mode === 'sheet' && sheet ? `${sheet.toUpperCase()} · ${rate}` : rate;
}

/** "birefnet-v2 · 1 candidate" once a trace answered, else the step that is still missing. */
export function traceSummaryLine(
  traced: { model: string; outlines: unknown[] } | null,
  scaled: boolean,
): string {
  if (!traced) return scaled ? 'not traced yet' : 'scale first';
  const n = traced.outlines.length;
  return `${traced.model} · ${n} candidate${n === 1 ? '' : 's'}`;
}

/** "49 pts · 95.2 × 137.7 mm" for the picked outline; the reason it is missing otherwise. */
export function outlineSummary(
  outline: { points: unknown[]; width_mm: number; height_mm: number } | null,
  traced: boolean,
): string {
  if (!outline) return traced ? 'no candidate' : 'no outline yet';
  return `${outline.points.length} pts · ${outline.width_mm.toFixed(1)} × ${outline.height_mm.toFixed(1)} mm`;
}

/**
 * The note the Outline section shows for the trace's plumb alignment: the angle when the
 * tracer straightened the ring (>= 0.05 degrees), else "already plumb". The number comes from
 * the API's `aligned_deg`; the UI never measures it.
 */
export function alignedNote(deg: number | null | undefined): string {
  if (deg == null || Math.abs(deg) < 0.05) return 'long axis already plumb';
  return `long axis straightened by ${Math.abs(deg).toFixed(1)}°`;
}
