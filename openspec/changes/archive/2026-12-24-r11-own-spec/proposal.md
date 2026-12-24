# Proposal — r11-own-spec

## Why

The rewrite has been landed against the legacy Python generator as an **oracle**: parity
proved the port. That was the right landing contract and the wrong steady state. The old
generator's numbers carry its accidents — a 0.01 mm overshoot on every cutter, a fixed 128
segments regardless of radius, a size of shape vocabulary restated in four modules, a
float32 bias in its volume oracle — and a test named `*_matches_the_legacy_generator` makes
the old implementation the requirement. The rebuild is specified on its own terms instead.

## What Changes

- **One cut vocabulary in core** (`core/src/cut.rs`): `CutShape`, `PlanOutline`, `Cut`,
  `resolve_depth`'s vocabulary, `sphere_dish_depth`/`sphere_rim_radius`, and a
  tolerance-driven tessellation (`CURVE_TOLERANCE_MM = 0.01`, `arc_segments`,
  `corner_segments`, clamped 8..256). `FingerHole`, `FingerHoleShape` and core's duplicate
  `ChannelShape` are gone; holes and channels are one type (`Cut`).
- **One outline primitive**: an outline is a rounded rectangle — a circle, square, stadium
  and rounded square are that vehicle with different footprints and corner radii. The seven
  `holes.rs`/`chamfer.rs` shape branches collapse into `cuts::cut_section` + one extrusion;
  the filleted rectangle is the one depth-filleted case.
- **No legacy accidents**: the 0.01 mm cutter overshoot is removed from pockets, cuts, magnet
  holes and bevels (measured: a coplanar top cuts exactly — a 40 × 20 × 20 pocket removes
  16000.000000 mm³, watertight). The fixed 48/128 segment counts are replaced by the
  tolerance (a 2 mm arc gets 20 segments, a 25 mm arc 157). `ChannelShape`/`channel_half_extents`
  move onto `CutShape`/`Cut::half_extents`.
- **Tests are properties, not parity**: the 16 `*_matches_the_legacy_generator` tests become
  volume-against-own-prism, watertightness, clamp and tessellation-tolerance assertions. The
  legacy numbers stay in `openspec/changes/archive/` as the record of how the landing was
  proved; nothing in the tree names the old generator as the authority.
- **Store**: `StoredFingerHole` is gone; the `finger_holes` JSON column is `Cut` (a row
  written with the old string shape still loads — tested).
- **Smoke**: every expectation is the new geometry's measured value (shell 93806.2671,
  pocket bin 77806.2671, tool bin 76437.6416, hole 563.0436, bevel 266.6667, channel
  92239.6017).

## Impact

The contract is now the shape, not the old implementation's number. A future change to the
kernel or the tolerance is a spec change, not a failed parity test.

## Out of scope (the rest of option 3)

Dropping the legacy oracle record from `openspec/changes/archive/` — the archive stays for
now as the receipt; it is deleted when the last reference has no reader.
