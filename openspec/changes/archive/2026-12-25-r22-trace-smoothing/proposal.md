# Smooth the traced outline: one smoothing pass, and a level to calibrate it

## Why

The outline the trace step draws is the raw mask contour reduced by a single 1.0 mm
Douglas–Peucker pass. On the owner's pliers photo (corrected 2100×2970, the stored trimmed
mask) that returns 50 points whose median corner turn is 35° and where 17 corners turn more
than 60°: the tool silhouette renders as a faceted polygon. tooltrace.ai's editor shows the
same mask as a smooth spline. The jaggedness is in the drawn outline, not the mask: the
pocket later smooths the same ring with `geom::smooth::smooth_ring` (DP at 0.3 + level·1.2 mm,
Chaikin with a 2 mm corner span, a 0.05 mm clean), a pipeline the trace step never calls.

The owner wants the traced outline smoothed, "calibrated a bit": a smoothing level in 0..1
that re-derives the displayed outline from the stored mask without re-running the model.

## What Changes

- **`sporvaerk-trace` smooths the ring it returns.** `trace_mask` reduces the mask contour with
  `smooth_ring` (the same rule the pocket uses) at a caller's level instead of the single 1.0 mm
  pass. Level 0 gives 0.3 mm DP, level 1 gives 1.5 mm; the default is 0.5.
- **`POST /api/traces/{id}/smooth {level}` re-derives the outlines** from the stored mask at a
  new level, stores the new outline, and answers the same `Traced` shape. The model is not
  re-run. `POST /api/traces/{id}/trace` accepts `level` in its body (default 0.5) and answers it
  back as `level` on the trace result.
- **The trace step gains a smoothing slider** (0..1, step 0.05) that re-requests the stored
  mask's smoothing. The session's outline follows the slider, so the tool created in Step 3
  cuts the drawn shape.
- **A tool made from a trace is stored `smoothed: false`** (`to_tool`), because its outline is
  already the smoothed ring: the pocket cuts the drawn shape without a second pass.
- The trace step's point-count text and the API's default change with it; the old single
  1.0 mm `SIMPLIFY_TOLERANCE_MM` constant is removed.

## Capabilities

### Modified Capabilities

- `backend`: outline smoothing on trace; the `smooth` route and the `level` fields.
- `ui`: the smoothing slider in the trace step.

## Impact

- `backend/crates/trace/src/{contours.rs,lib.rs}`, `backend/crates/api/src/{trace_api.rs,lib.rs}`,
  `backend/crates/store/src/lib.rs` (no new column: the mask is already stored),
  `ui/src/{App.svelte,components/TraceStep.svelte,lib/api.ts,lib/trace.ts}`, the ui-build check's
  strings, `openspec/specs/{backend,ui}/spec.md`.

## Out of scope

- Re-running the model from the slider: the mask is the model's output and is stored, so the
  level changes only the contour, not the saliency.
- Making the smoothing a per-tool pocket setting: `tools.smoothed`/`smooth_level` stay as they
  are for manually attached outlines.
