# r42 — a bin is stored: placements, grid and options

## Why

A bin exists only in `BinStep`'s memory: a reload, a different tool or a lost tab re-seeds the
board, so the layout a user arranged is gone. r37–r41 built the API and the plane around
placements (centre + quarter turn per tool) and a named grid; what is missing is somewhere to
keep them. This round adds the storage and the routes, backend only.

## What Changes

- **Migration 8 → 9**: one `bins` table — `name, grid_x, grid_y, height_units, magnets,
  stacking_lip, cutout_depth, clearance, cutout_chamfer, placements (JSON), created_at`.
  Placements stay a single JSON column, not a child table: a board is always written and read
  whole.
- **Store**: `BinDraft` (what is written), `Bin` (a row), `StoredPlacement`; `create_bin`,
  `get_bin`, `list_bins(Option<tool_id>)`, `replace_bin`, `delete_bin`. `delete_tool` now drops
  the tool's placement from every bin that holds it and deletes a bin left with no placements.
- **Routes**: `GET|POST /api/bins`, `GET|DELETE|PUT /api/bins/{id}`. Validation is
  `POST /api/bins/layout`'s: a named grid (`grid_x`/`grid_y`) is required, grid and height must
  be positive and fit, placements must not be empty, a rotation must be a whole quarter turn;
  each refusal is 409, an unknown bin id is 404. `GET /api/bins?tool_id=N` lists the bins whose
  board holds that tool.
- **The stored grid is a number, not "fit"**: a fit re-centres the group, so storing the fit
  intent would move a dragged tool on reload. The stored grid is the grid the answer reported.

## Out of scope (r43)

- `BinStep` wiring: save the board (the r36 autosave pattern), load a stored bin for the
  selected tool instead of re-seeding, a "new bin" action.
- Rebuilding the STL for a stored bin from a route: the client already replays a stored bin
  through `POST /api/bins/layout` (pinned by `a_stored_bin_rebuilds_the_same_stl`); a
  `POST /api/bins/{id}/stl` route waits until something needs it.
