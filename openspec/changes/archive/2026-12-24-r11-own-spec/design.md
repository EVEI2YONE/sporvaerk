# Design — r11-own-spec

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | **One cut vocabulary in `core`**: `CutShape`/`Cut`/`PlanOutline`; no `FingerHole`/`FingerHoleShape` in `geom` or the API, no `ChannelShape` in `core` | keeping the shape enums per module (the classification then has no owner; measured: `FilletedRectangle` was restated in 4 modules) | `cut_tests::the_outline_family_is_one_rounded_rectangle` and the API/store compile with no second enum; `sporvaerk_core::Cut` is the only shape type |
| 2 | **One outline primitive**: a plan outline is always a rounded rectangle; circle/square/stadium/rounded square are it with different radii and footprints | the two builders plus a stadium special case (measured: `circle r5` and `rounded_rect(10,10,5)` emit the same 48 vertices and area 78.3157; `square` and `rounded_rect(r=0)` the same 4 and 100.0000) | `a_cylinder_square_and_rectangle_match_the_legacy_generator`'s successor asserts the outline area from the same `rounded_rect_pts` the cutter uses |
| 3 | **Tolerance, not a segment count**: `CURVE_TOLERANCE_MM = 0.01` mm sagitta, `n = pi / acos(1 - tol/r)`, clamped 8..256 | a fixed 48/128 (measured: 128 segs on an r3 sphere is 8192 triangles for a 0.0009 mm chord error; 32 segs is 512 triangles at 0.014 mm) | `cut_tests::a_drill_removes_the_inscribed_prism_of_its_radius` and `core`'s `the_tessellation_follows_a_tolerance_not_a_fixed_count`: the sagitta of every emitted arc is ≤ the tolerance |
| 4 | **No overshoot**: a cutter is exactly its depth; the top face is coplanar with the bin's top | a 0.01 mm overshoot (measured: a coplanar cut is exact — 40 × 20 × 20 removes 16000.000000 mm³, `NoError`, watertight) | `a_flat_pocket_removes_exactly_its_prism` asserts 1e-6 on the cut; the same for the override, the prism at four footprints, the squares and the rectangles |
| 5 | **The cut family is not seven branches**: `cut_section` + one extrusion handles square/rectangle/stadium/rounded square; the filleted rectangle is the one depth-filleted cutter | seven `match` arms per module | `cut_tests::all_seven_shapes_build_a_valid_manifold` still covers all seven end to end |
| 6 | **Tests state properties**: cut equals the feature's own prism (or its own outline's area), a ball dish is its sphere cap within 1 %, the outline chord error holds the tolerance, a bevel is bounded by the wedge around its perimeter | the legacy volume as the assertion (measured: the legacy pocket oracle sits 0.043178 mm³ above the exact prism — a float32 bias, so absolute parity would defend the bias) | `cargo test --workspace --locked` → 94 passed; no test named `*_legacy*` |
| 7 | **The legacy oracle record stays in the archive** | deleting it in this change (that is the last step of option 3 — drop it when nothing reads it) | `openspec/changes/archive/` still carries the r4–r10 parity records; the tree's tests do not read them |

## Out of scope

Dropping the archive; the UI; partial bins, inserts and text labels.
