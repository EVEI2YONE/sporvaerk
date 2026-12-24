# Proposal — r7-nesting

## Why

R5 builds a bin for one tool. A drawer holds many: the legacy pipeline packed several tools
into the smallest bin the auto-size rule allows (`nest_placed_tools`), trying each tool at
the four quarter turns and laying it on the first lattice or contact position that keeps the
grid smallest. That path is now the last piece of the cut pipeline the rebuild lacks.

## What Changes

- **`sporvaerk-geom/src/nest.rs`** (new): `NestTool` (outline, clearance, smoothing, depth,
  profile), `NestResult` (id, quarter turn, pocket), `NestLayout` (results in input order,
  grid), `nest_placed_tools`, `section_of`, `layout_spec`. The pass: largest pocket first;
  four quarter turns; contact positions plus a 2 mm lattice; the grid from the core
  auto-size rule; a 0.1 mm polish; tools never overlap (a candidate is rejected when its
  footprint — the pocket grown by half the padding — intersects a placed footprint); the
  final layout centred in the grid. 5 tests, one against the legacy layout.
- **`sporvaerk-api`**: `POST /api/bins/nest` takes `tool_ids`, `height_units`, `magnets`,
  `stacking_lip`, `cutout_depth`, `clearance`, `padding`, nests the stored tools, builds the
  bin and returns the STL with `x-sporvaerk-grid` and `x-sporvaerk-rotations`; an empty list
  or a tool without an outline is a 409. 2 tests.
- **`checks.backend-smoke`**: nests two stored outlined tools and asserts the 3 × 1 grid and
  rotation 0 for both.

## Impact

A bin can now hold several tools. The legacy packer's oracle is the two-tool case: grid
3 × 1, both at rotation 0, a at x 64.005, b at x 21.995, y 11..31 (the legacy result points
are the outlines; the pockets are those grown by the 1 mm clearance).
