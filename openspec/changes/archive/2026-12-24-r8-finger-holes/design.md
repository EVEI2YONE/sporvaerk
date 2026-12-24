# Design — r8-finger-holes

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Finger holes are **their own module** in `geom` and cut in `build_bin` beside the pockets, batched into the same difference | folding them into `pocket.rs` (seven shapes would bury the pocket code) | 7 parity tests in `hole_tests`, each within 1e-3 of the legacy cut |
| 2 | A `circle` is a **ball dish**, not a drill: a sphere lowered so its bottom sits on the pocket floor, capped at `2r − min(0.5, r)` so the ball never becomes tangent to the surface | cutting a straight cylinder (the legacy `circle` is a scoop; `cylinder` is the drill — both exist) | the r10 ball dish cuts 4175.2661 mm³, exactly the legacy value (the 128-segment sphere, not the ideal 4181.07) |
| 3 | The depth is resolved **hole override → placement override → bin cutout depth**, floored at 5 mm and capped at `wall_top_z − GF_BASE_HEIGHT − 2` | always using the bin's cutout depth | `a_hole_depth_override_wins_over_the_placement_and_the_bin` (all five branches) |
| 4 | Flat shapes are **extruded outlines** built at 48 segments (rounded rectangle, stadium) or as a cube (square, rectangle); the filleted rectangle is a **profile extrude** along its length with `r = min(w/3, depth/2)` | a single rounded-rectangle shortcut for the rectangular family (the bottom fillet is in the z plane, not the plan) | each shape's cut equals the legacy volume to 1e-3: 2000.5, 1920.48, 4352.9143, 2774.1655, 4658.1326 |
| 5 | The cutters are cut at `depth + 0.01` (cubes, prisms) and the ball at its exact radius — whatever the legacy did, so the oracle holds | compensating with a "clean" depth (the 0.01 is what makes a 10 × 10 cube cut 2000.5, not 2000.0) | the legacy cube cut is 2000.5, and so is the port's |
| 6 | The finger holes live on the **pocket placement** (`Pocket.finger_holes`) and the bridge shifts them with the outline's centre shift | a separate bin-level hole list (a hole belongs to the tool it lifts) | `a_hole_cuts_the_shell_through_its_own_pocket` and the API test (a hole on a 40 × 8 tool cuts ~565.8 mm³) |
| 7 | The store keeps the holes as **JSON on the tool row** (migration 4) | a `tool_finger_holes` table (a small list per tool) | `finger_holes_round_trip_through_the_store`; a version-3 database migrates |

## Out of scope this change

Finger **channels** (bin-level scoops joining pockets, `config.channels` in the legacy) and
the finger-hole top-edge chamfers (`cutout_chamfer`) are not ported; the packer does not yet
count a hole's footprint as part of the tool's shape.
