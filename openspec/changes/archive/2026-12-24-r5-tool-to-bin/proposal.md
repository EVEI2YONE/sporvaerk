# Proposal — r5-tool-to-bin

## Why

R1 stores a tool's name, thickness and thickness profile; R4 turns an explicit `BinSpec` plus
pockets into an STL. Nothing connects them: a stored tool has no outline, no placement rule and
no way to ask for "a bin for this tool". The legacy pipeline did this in the route layer —
clearance offset, auto-sized grid, centring, the profile re-expressed against the outline.

## What Changes

- **`sporvaerk-store`**: migration 2 adds `tools.outline`, `tools.profile_axis_deg`,
  `tools.profile_step_mm`; `create_tool` takes the outline; `set_profile_meta`;
  `Tool` carries outline + profile meta; an older (version 1) database migrates.
- **`sporvaerk-core`**: the placement rules, pure — `GRID_MM`, `AUTOSIZE_MARGIN_MM`,
  `MAX_BIN_GRID_UNITS` 25, `MAX_BIN_GRID_CELLS` 100, `auto_size`, `grid_fits`,
  `extent_along`, `fraction_stations`, `placed_axis`, `effective_depth_override`,
  `centre_shift`, `bin_interior_inset` / `LIP_INSET_MM` 2.6. Five new core tests.
- **`sporvaerk-geom`**: `bridge.rs` — `ToolPocket`, `ToolProfile`, `offset_rings` (miter
  clearance growth, largest component) and `pocket_for_tool` (centre → grow → attach depth
  and fraction-based profile). Three bridge tests, one against the legacy volume.
- **`sporvaerk-api`**: `POST /api/tools` accepts an `outline`; `PUT …/thickness-profile`
  accepts `axis_deg`; **`POST /api/tools/{id}/bin`** auto-sizes the grid from the outline's
  bounding box, centres the tool, grows the pocket by the clearance (default 1 mm) and
  returns the STL with `x-sporvaerk-grid` beside volume/triangles/watertight. Two api tests.
- **`nix/checks.nix`**: `backend-smoke` creates a tool with a 40 × 20 outline, asks for its
  bin, and asserts grid 2×1, watertight and the legacy volume 75346.2938 mm³.

## Impact

A stored tool now yields a printable bin end to end through the API. The legacy route-layer
helper `_build_bin_from_tools` is covered by the new rules; smoothing and multi-tool nesting
are not (see Design).
