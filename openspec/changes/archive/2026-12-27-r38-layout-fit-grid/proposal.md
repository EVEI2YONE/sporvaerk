# r38 — fit the bin grid to the placed tools

## Why

`POST /api/bins/layout` takes `grid_x`/`grid_y` from the caller. A layout the UI posts has only
the grid the first single-tool answer reported, so a second tool cannot be added to the board:
there is no way to ask the server for the grid the placed pockets actually need. The auto-size
rule already exists in `sporvaerk-core` and the nest route already uses it; the layout route
should use the same rule when the caller does not name a grid.

## What Changes

- `grid_x` and `grid_y` become optional on `POST /api/bins/layout`. Omitted (both) → the grid
  is `core::auto_size` over the placed pockets' bounds (interior inset from
  `bin_interior_inset(wall_thickness, stacking_lip)`, 0 padding — clearance is already inside
  the grown pocket), and the group is centred in that grid. Both given → the caller's grid,
  placements honoured as sent (today's behaviour). Only one given → 409.
- Every layout answer carries `x-sporvaerk-placements: id:x_mm:y_mm:rot,…`, the placements
  after any fit shift, so the caller sees where the pockets landed.
- A fitted grid that does not satisfy `grid_fits` is refused with 409, as the nest route does.

## Out of scope (next steps)

- Multi-placement wiring in the UI (`BinStep`, `LayoutPlane`) — step 3.
- Multi-placement clamp tests in `layout.ts` — step 2.
- Any snap/nudge or layout persistence.
