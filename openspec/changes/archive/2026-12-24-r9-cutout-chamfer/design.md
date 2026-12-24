# Design — r9-cutout-chamfer

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | The bevel is a **frustum** — `CrossSection::offset(chamfer)` for the top face, `extrude_scaled` from the offset bounds over the section's bounds, translated to `wall_top_z - chamfer` | a constant-width bevel (the legacy tapers by bounds ratio, and the scale_top is what makes the bevel geometry) | the 0.5/0.8/1.0/2.0 mm bevels equal the legacy increments to 1e-3 mm³ (15.846432 / 41.120139 / 64.673246 / 265.286543) |
| 2 | The bevel's width is **clamped per feature** to `pocket_depth - 1`, so a shallow cutout keeps a floor under it | a global chamfer with no clamp (a 2 mm bevel on a 1.6 mm pocket punches through) | `the_chamfer_width_is_clamped_to_the_pocket_floor` (0.8 free, 2.0 on 1.6 → 0.6, 2.0 on 1.0 → 0) and `a_deep_chamfer_is_clamped_to_the_pocket_floor` (30 mm request ≡ 19 mm) |
| 3 | A profiled pocket's bevel floor is its **shallowest band**, not the pocket ceiling | the ceiling (the bevel would cut through the shallow end) | the legacy reads `min(depth for bands)`; recorded in the design, exercised via the band path |
| 4 | A **finger hole** gets the same frustum: its plan outline for the flat shapes, the **dish rim** radius for a ball dish, the hole radius for a drill | the equator radius for a ball dish (the chamfer would sit off the dish's rim) | the r6 dish's 0.8 bevel is 40.847263 mm³ and the r3 drill's 0.8 and 2.0 bevels are 43.788318 and 280.418604 mm³ — the legacy's own |
| 5 | Parity is asserted on the **bevel increment** (`base - beveled`), not the absolute volume | comparing absolute volumes (the legacy pocket baseline is 0.043178 mm³ above the exact one — the float32 bias) | the increments cancel the bias; the 5 mm bevel keeps a 1e-5 relative tolerance for its own 0.0041 mm³ float32 round-join error |

## Out of scope

Finger **channels** (bin-level scoops), and the chamfer of a channel's top edge.
