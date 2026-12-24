# Proposal — r8-finger-holes

## Why

A pocket that holds a tool flush gives a finger nothing to grip. The legacy generator cut
*finger holes* on each polygon — a ball dish, a drill, or one of five flat outlines — at the
hole's own depth (else the placement's, else the bin's cutout depth). That cut is the last
feature of the legacy cutter the rebuild lacks.

## What Changes

- **`sporvaerk-geom/src/holes.rs`** (new): `FingerHoleShape` (circle, cylinder, square,
  rectangle, filleted_rectangle, stadium, rounded_square), `FingerHole`, `sphere_dish_depth`,
  `sphere_rim_radius`, `rounded_rect_pts`, `stadium_pts`, `rounded_square_radius`,
  `finger_hole_cutter`, `resolve_depth`, `make_finger_holes`; the batch union is cut in
  `build_bin` beside the pockets. 9 tests, seven of them against the legacy generator's
  exact cut volumes.
- **`sporvaerk-geom/src/spec.rs`**: `Pocket` gains `finger_holes` (the holes that ride on a
  placement); `FingerHole`/`FingerHoleShape` live here beside the other spec types.
- **`sporvaerk-geom/src/bridge.rs`**: `ToolPocket` gains `finger_holes`; the holes shift into
  the bin frame with the pocket outline (the same centre shift).
- **`sporvaerk-store`**: migration 4 adds `tools.finger_holes` (JSON, the tool's own frame);
  `StoredFingerHole`; `create_tool` takes the holes; `set_finger_holes`; a version-3 database
  migrates.
- **`sporvaerk-api`**: `POST /api/tools` accepts `finger_holes`; the tool→bin endpoint maps
  the stored shapes to the geometry shapes and cuts them.
- **`checks.backend-smoke`**: a stored radius-3 cylinder finger hole cuts a 565.8 mm³ scoop
  and the bin stays watertight.

## Impact

A bin can now carry finger scoops. All seven shapes match the legacy generator to 1e-3 mm³.
