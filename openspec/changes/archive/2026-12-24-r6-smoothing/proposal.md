# Proposal — r6-smoothing

## Why

R5 bridged a stored outline to a pocket, but cut it exactly as traced: every vertex of a
photo-traced outline becomes a pocket corner. The legacy generator smoothed first — a
Douglas-Peucker reduction at a tolerance set by the camera's resolution, Chaikin corner
cutting with the corner influence bounded to 2 mm, then a 0.05 mm clean — and applied the
clearance last, so the pocket is the previewed shape grown by the clearance.

## What Changes

- **`sporvaerk-geom/src/smooth.rs`** (new): `smooth_epsilon(level) = 0.3 + level * 1.2`,
  `simplify_ring` (Douglas-Peucker; a ring of 8 points or fewer is left alone),
  `add_chaikin_support_points` (2 mm span), `chaikin_smooth` (3 iterations), `smooth_ring`
  (simplify → support → subdivide → clean at 0.05 mm), `simplify_outline`,
  `normalise_rings`, `ring_section_area`, `prepare_outline` (smooth or simplify; the
  clearance stays the caller's). 10 tests.
- **`sporvaerk-geom/src/bridge.rs`**: `ToolPocket` gains `smoothed` and `smooth_level`;
  `pocket_for_tool` prepares the outline before it centres and grows it.
- **`sporvaerk-store`**: migration 3 adds `tools.smoothed` (default 1) and
  `tools.smooth_level` (default 0.5); `Tool` carries both; `set_smoothing`; a version-2
  database migrates.
- **`sporvaerk-api`**: `POST /api/tools` accepts `smoothed` (default true) and
  `smooth_level` (default 0.5); the tool→bin endpoint passes them on.
- **Tests**: the smoothed 40 × 20 outline reproduces the legacy 16-point ring point for
  point; the smoothed bin is 76515.085452 mm³ (the legacy 76515.0886, 0.003 apart — the
  same float32 bias as the flat pockets, not a geometry difference).

## Impact

A stored outline now produces the pocket the preview showed. The legacy `simplify` used
`preserve_topology=True`; the port reduces the ring closed from index 0, which was verified
to give the legacy generator's exact 16 points for the smoothed rectangle.
