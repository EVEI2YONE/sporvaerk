# Design - r22-trace-smoothing

## Decision: smooth in the trace, from the stored mask

| # | Option | Rejected because | Falsifier |
| --- | --- | --- | --- |
| 1 | `trace_mask` returns the ring smoothed by the pocket's own pipeline (`smooth_ring`), at a level the caller passes | — (taken) | the owner's pliers trace: today DP 1.0 gives 50 points, median corner turn 35.1°, 17 corners > 60°; `smooth_ring` at 0.5 gives 142 points, 15.0°, 4 corners > 60°, max deviation from the raw mask ring 0.89 mm |
| 2 | Smooth in the UI only (draw a spline through the same points) | the drawn shape would not be the cut shape; the pocket would smooth a second time | double smoothing (0.5 twice) deviates 0.91 mm from a single pass |
| 3 | Blur the mask before thresholding | does not reduce corner count: σ = 1..4 px + DP 1.0 still 63–70 points and 24–32 corners > 60° | measured on the same mask |
| 4 | Re-run the model at a crop for a finer edge | the crop pass agrees with the full-frame mask on 99.91 % of pixels — the noise is not a resolution artefact | measured on the same photo |

The level is a calibration knob, not a model setting: `POST /api/traces/{id}/smooth` re-derives
the ring from the stored mask (already trimmed by `shadow::trim_shadow`, so the shadow rule
does not run again), so moving the slider never re-runs BiRefNet.

## Decision: the smoothing rule moves to `sporvaerk-core`

`geom::smooth` holds the algorithm but depends on manifold-rust (the CAD kernel); `trace` must
not depend on the kernel. So the pure rule — `smooth_epsilon`, `simplify_ring`,
`add_chaikin_support_points`, `chaikin_smooth`, `smooth_ring`, the two constants and the
default level — moves to `sporvaerk-core::smooth` on `Point`. `geom::smooth` keeps its `Vec2`
entry points as one-line converters so the pocket path is unchanged and has one implementation.

## Decision: `smoothed: false` keeps the vertices

`prepare_outline(false, _)` used to run a 0.3 mm Douglas-Peucker, though the `CreateTool`
doc comment already promises "false keeps the traced vertices". On a 142-point smoothed trace
ring that reduction moved points by up to 0.299 mm — a second pass over the drawn shape. The
trace's outline is the shape the user saw and the tool must cut it, so `false` now keeps the
ring exactly and the tool created from a trace is stored `smoothed: false`. (For the legacy
4-point test rectangles nothing changes: rings of 8 points or fewer were never reduced.)

## The ring is smoothed in millimetres

`trace_mask` converts each mask contour to millimetres first (pixel × `mm_per_px`), smooths
the mm ring, then centres it on its bounding box. Tolerance semantics stay absolute
millimetres (0.3 + 1.2·level), as the pocket's rule already is. Measured on the owner's mask,
bounding boxes: raw 57.4 × 200.0 mm; level 0 57.2 × 199.9; level 0.5 57.2 × 199.7; level 1.0
56.7 × 199.5 (the 1 mm corner span rounds the extremes by up to ~0.5 mm). The pocket clearance
of 1 mm still dominates that loss.

## API shape

- `TraceBody { model?, level? }`, `level` default `DEFAULT_SMOOTH_LEVEL` (0.5).
- `Traced { model, mm_per_px, photo_mm, outlines, mask_url?, level }`.
- `POST /api/traces/{id}/smooth { level }` → the same `Traced`, from the stored mask; 409 when
  the level is outside 0..1, the session has no mask, or the mask traces to no outline.
- Store: migration 7 adds `traces.level REAL NOT NULL DEFAULT 0.5`, written with the outline so
  a reloaded session reports the level of the outline it holds.

## Out of scope

- The `GET /api/traces/{id}/trace` wording in the spec that still names the old default model
  is corrected in this change's delta (it was left stale by r21), behaviour unchanged.
