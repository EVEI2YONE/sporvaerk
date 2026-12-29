# r58-magnet-holes-per-unit: drill the magnet holes once, not per cell

## Why

A 3×5×4 bin with magnets and lip takes 47.2 ms to build. Of that, the magnet holes are the
largest single phase: the 60-hole cutter over the finished 17 004-triangle body costs
20.5 ms (`difference(mags)` in the phase probe), and building the cutter 4.2 ms more.

Every full cell's four holes are the same four cylinders at (±13, ±13) mm from the cell
centre. Cutting them into the 6 780-triangle deck before the wall and lip is worse
(55.1 ms measured — a bigger boolean target), but cutting them into **one base unit** and
cloning that unit per cell (the r55 pattern, extended to the holes) measures 37.6 ms for the
same bin, with the same 17 004 triangles and the same volume to 1e-6.

## What Changes

- `backend/crates/geom/src/shell.rs` — `base_deck_magnets(x_cells, y_cells, spec)` memoises a
  base unit per distinct cell size with its four magnet holes drilled in (only the full-cell
  size gets holes, matching the existing full-cell-only rule) and clones it into each cell.
- `backend/crates/geom/src/lib.rs` — `build_shell` uses the drilled deck when
  `spec.magnets`; `build_bin` no longer adds the magnet cutter to its cutter batch (the holes
  are already in the shell).
- No spec delta: the geometry is unchanged, pinned by the existing
  `a_dressed_bin_is_unchanged_by_composition` (17 004 tris, volume 713336.5848, watertight)
  and a new oracle test comparing the per-unit drill with the global cutter.

## Out of scope

- No change to the lip union (10.4 ms), the deck-union-wall (7.3 ms) or the pocket cutters.
- No caching of a whole bin across requests.
