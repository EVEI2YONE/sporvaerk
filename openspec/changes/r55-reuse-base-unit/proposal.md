# r55-reuse-base-unit — build each distinct base unit once

## Why

A 3×5 bin builds 15 identical 41.5×41.5 mm base units from scratch — 28.9 ms of the
remaining 74 ms per bin — then composes them. Every full cell is the same solid, so it can
be built once and cloned. Measured on this host: 15 `base_unit` calls 28.9 ms vs one call
plus 15 clones 2.1 ms, same triangle count. Behaviour does not change: the mesh is the
same (same triangles, same volume) because a clone is an exact copy.

## What Changes

- `backend/crates/geom/src/shell.rs` — `build_shell` memoises `base_unit` per distinct
  cell size inside one build: the full-cell unit is built once, partial end cells keep
  their own `(cw, ch)` bucket. Same for the magnet cylinder in `magnet_cutter_composed`
  (one cylinder, cloned and translated 4× per cell).
- No spec delta: the geometry is unchanged (pinned by the existing volume / triangle-count /
  watertight tests and by `dressed_bin_is_unchanged_by_composition`).

## Out of scope

- No caching across builds (a map keyed by spec would live in the API layer; the win is
  inside one build and needs no shared state).
- No tessellation change (still `CURVE_TOLERANCE_MM` = 0.01 mm).
