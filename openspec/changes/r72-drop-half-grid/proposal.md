# r72-drop-half-grid: half-grid bases and partial bins are removed

## Why

The owner does not want half-grid bases (a 21 mm cell step) or partial/fractional grids at
all. Half grid was never exposed: `auto_size` and `nest_placed_tools` take a `half_grid` flag,
but every API caller passes `false`, and the only remaining traces are dead plumbing and the
fractional-cell branches in the deck builder. A fractional grid (e.g. `grid_x: 2.5`) is still
accepted by `grid_fits`, by the bin routes and by `parseGrid` in the UI. Remove both features
entirely: the flag, the fractional branches, the tolerance for a fractional grid, and every
scope/doc reference to them.

## What Changes

- `sporvaerk-core`: `auto_size` drops the `half_grid` parameter and always snaps to whole
  cells; `grid_fits` requires whole cells (`fract() == 0`, at least 1) as well as the existing
  limits.
- `sporvaerk-geom`: `nest_placed_tools` and `score_of` drop `half_grid`; `base_cell_layout`
  lays out equal whole cells (no partial end cell); `base_deck_magnets` drills every cell;
  the fractional-grid tests are removed.
- `sporvaerk-api`: the `auto_size`/`nest_placed_tools` call sites drop the flag; a fractional
  `grid_x`/`grid_y` on any bin route answers 409 naming whole cells.
- `ui/src/lib/layout.ts`: `parseGrid` accepts whole numbers only.
- Specs: MODIFIED `tools` auto-size requirement (whole cells); ADDED `geometry` requirement
  "A grid is a whole number of cells".
- Docs: `DECISIONS.md` (D34 drops the two items; D41 records the removal),
  `docs/manual-testing.md` §7, `docs/research/tooltrace-vs-tracefinity.md` row 15,
  `MILESTONES.md` out-of-scope line.

## Out of scope

- The archived change records and `main`'s legacy implementation (kept as history).
- Any other grid change (auto-size limits, 42 mm cell pitch).
