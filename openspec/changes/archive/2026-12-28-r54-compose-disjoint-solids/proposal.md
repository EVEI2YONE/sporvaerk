# r54-compose-disjoint-solids — disjoint parts are composed, not unioned

## Why

`Manifold::batch_boolean(Add)` runs a full CSG union over every part even when the parts are
disjoint. Measured on this host (release build, `cargo run --release`): one 3×5×4 bin with
magnets and lip spends **92 ms of its 185 ms** unioning 60 magnet cylinders that never touch
each other, and **19 ms** unioning the 15 base units (the rest of `build_shell` is the wall
boolean and the lip). `Manifold::compose` concatenates disjoint parts with no boolean pass:
3 ms for the same 60 cylinders, same 9 120 triangles, same volume, same bounds. The bin
answer was identical in volume (713336.5848 mm³), triangle count (17 004) and watertightness
when the two disjoint batches were composed instead — 30 ms instead of 185 ms for the
geometry after the same shell inputs.

## What Changes

- `backend/crates/geom/src/shell.rs` — `make_magnet_holes` composes the disjoint cylinders
  (`Manifold::compose`) instead of `batch_boolean(Add)`; `build_shell` composes the disjoint
  base units and unions the wall onto that deck (the wall overlaps the units, so that one
  boolean stays).
- `backend/crates/geom/src/lib.rs` — the cutter batch in `build_bin` composes its parts when
  they are pairwise disjoint (magnets never touch a pocket cutter), keeping the `Add` for any
  batch with overlapping parts.
- `openspec/specs/geometry/spec.md` — a requirement that the build composes disjoint parts and
  that the result is unchanged in volume, triangle count and watertightness.

## Out of scope

- The 0.01 mm tessellation tolerance and its 39-segment magnet cylinders are spec-pinned
  (`CRUVE_TOLERANCE_MM`, "Curves are tessellated to a tolerance, not a segment count"); this
  change does not lower them.
- The pocket band builder (`Manifold::batch_boolean(&prisms, Add)` in `pocket.rs`) unions
  slabs that share a face on purpose: they must merge, so they stay a boolean.
- No UI, API or storage change; every route keeps the same headers and STL bytes.
