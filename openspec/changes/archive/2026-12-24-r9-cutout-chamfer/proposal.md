# Proposal — r9-cutout-chamfer

## Why

A pocket with a square top edge catches a fingernail; the legacy generator's `cutout_chamfer`
bevels the top of every pocket and finger hole. It is the third of the three cut features the
rebuild was missing (chamfers now, channels last).

## What Changes

- **`sporvaerk-geom/src/chamfer.rs`** (new): `effective_chamfer` (the `pocket_depth - 1`
  clamp), `pocket_chamfer`, `finger_hole_chamfers`, `hole_section`; the bevel is a frustum
  (`extrude_scaled` from the offset bounds over the section bounds) cut from the top face
  down to the section's own outline.
- **`sporvaerk-geom/src/spec.rs`**: `BinSpec.cutout_chamfer` (0 = no bevel).
- **`sporvaerk-geom/src/lib.rs`**: `build_bin` cuts the pocket and finger-hole bevels beside
  the pockets; a profiled pocket's bevel floor is its shallowest band.
- **`sporvaerk-api`**: `cutout_chamfer` on the bin query, the nest request and the generate
  body.
- **`checks.backend-smoke`**: a 2 mm bevel removes 265.286543 mm³ and the bin stays watertight.

## Impact

A bin can bevel its pocket and finger-hole tops. Bevel volumes match the legacy generator to
1e-5 relative, and every bevel is clamped to its pocket floor.
