# r95-constant-width-chamfer: the top chamfer is the same width all the way round

## Why

The top chamfer was a frustum whose top was the outline's cross-section *scaled* affinely to
the offset's bounding box — not offset. On the Bahco snipe nose plier (a 42 × 142 mm outline
at a 2 mm chamfer) that gave a bevel 0.01 mm wide along the long sides and 2.47 mm at the
ends: the chamfer appeared to cover only part of the edge. Measured on the STL: bevel width
per outline vertex min 0.01, max 2.47, mean 1.05 mm; bevel area 380.6 mm2 where a 2 mm bevel
around the 438 mm perimeter is 876 mm2.

## What Changes

- `sporvaerk-geom`: `chamfer::bevel(cs, chamfer, wall_top_z)` — the bevel is a stack of thin
  slabs, each the cross-section offset at its own depth, at most `BEVEL_STEP_MM` (0.1 mm)
  apart; `pocket_chamfer` and `cuts::cut_chamfer` both use it.
- Specs: MODIFIED `geometry` "A pocket and its finger holes are bevelled at the top face"
  (same width all the way round) with a scenario on an L outline.

## Out of scope

- A true loft (no stair): the stair is 0.1 mm, under a print layer.
- The chamfer is still not drawn on the 2D plane.
