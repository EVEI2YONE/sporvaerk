# r59-lip-union-order: unite the lip with the wall before the deck

## Why

A 3×5×4 magnets+lip bin takes 35.1 ms to build after r58. Of that, the two upper unions cost
most: ~11.5 ms to unite the wall onto the composed deck (deck.union(wall)) and ~12.8 ms for
the lip (notch build 3.9, lip_solid−notch 1.35, lip_ring into the 16k-triangle body 8.5).

The lip and the wall are both small solids (wall 172 triangles, lip ring ~732). Uniting
the two of them first (a ~1 700-triangle result) and then uniting that once onto the deck
measures 27.7–29.5 ms against 33.7–39.2 ms for the current order, and gives the same solid:
same 17 004 triangles, same volume to 1e-6, watertight, symmetric difference zero both ways.

## What Changes

- `backend/crates/geom/src/shell.rs` — `lip_ring(...)` holds the lip block minus its notch
  (the same construction `add_lip_features` did); `add_lip_features` delegates to it;
  `build_shell_with_lip(spec)` unites the wall with the lip ring first, then that upper body
  onto the deck.
- `backend/crates/geom/src/lib.rs` — `build_bin` calls `build_shell_with_lip(spec)` instead of
  `build_shell(spec)` followed by `add_lip_features(...)`.
- No spec delta: the geometry is unchanged, pinned by the new oracle test
  `the_lip_united_with_the_wall_first_is_the_same_solid` (old order as oracle), by
  `a_dressed_bin_is_unchanged_by_composition` (17 004 tris, 713336.5848, watertight) and by
  the zero symmetric difference.

## Out of scope

- The `Manifold::cube`-clip variant (one tall extrusion, notch clipped to z ≥ wall top) is
  0.5 ms faster but changes the triangle count to 16 916: rejected, the mesh must stay the same.
- No change to the deck build (r58) or the pocket cutters.
