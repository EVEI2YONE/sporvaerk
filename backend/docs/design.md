# Backend design

## Boundaries

```
            ┌───────────────────────────────────────────────┐
            │ sporvaerk-api  (axum, HTTP, errors)           │
            └───────┬───────────────┬───────────────┬───────┘
                    │ rules         │ solids        │ rows
                    ▼               ▼               ▼
            ┌──────────────┐ ┌──────────────┐ ┌──────────────────┐
            │ sporvaerk-core│◄│ sporvaerk-geom│ │ sporvaerk-store  │
            │ f64 + serde   │ │ manifold-rust │ │ sqlite + migr.   │
            └──────────────┘ └──────────────┘ └──────────────────┘
```

`geom` depends on `core` for the band/depth rules and on `manifold-rust` (pure Rust, no
native build step) for the solids; `core` depends on neither.

`core` does not know a database exists. `store` does not know a depth exists. `api` is the
only crate that knows both, and it holds no rule of its own: a number in a response comes
from calling `core`.

## One implementation per rule

| Rule | Function | Test |
| --- | --- | --- |
| pocket depth | `core::depth_at` | `the_depth_rule_is_half_the_max_plus_the_station` |
| depth step | `core::quantise_depth_up` | `depths_round_up_to_the_step` |
| floor + clamp | `core::clamp_pocket_depth` | `the_pocket_floor_is_five_millimetres_and_the_bin_maximum_clamps` |
| precedence | `core::resolve_pocket_depth` | `an_override_wins_over_the_measured_thickness_and_the_bin_default` |
| depth bands | `core::depth_bands`, `merge_bands`, `cap_bands` | `a_profile_becomes_bands_between_the_station_midpoints` |
| Gridfinity shell / lip / magnets | `geom::shell` | `the_shell_is_a_closed_solid_of_the_right_extent`, `the_lip_and_magnets_add_material_and_raise_the_top` |
| pocket winding after the y-mirror | `geom::pocket::pocket_section` | `a_flat_pocket_removes_exactly_its_prism` (+ red proof) |
| depth-banded pocket | `geom::pocket::profile_bands`, `pocket_cutter` | `a_profiled_pocket_cuts_to_the_mean_of_its_stations` |
| cut vocabulary + tolerance tessellation | `core::cut` | `the_outline_family_is_one_rounded_rectangle`, `the_tessellation_follows_a_tolerance_not_a_fixed_count` |
| binary STL | `geom::stl::binary_stl` | `the_binary_stl_is_well_formed_and_closed` |

## Smoothing and nesting

Smoothing (`geom/smooth.rs`): Douglas-Peucker at `0.3 + level * 1.2` mm, Chaikin with 2 mm
corner support, three iterations, a 0.05 mm clean. The 40×20 outline smooths to a 16-point
rounded ring, and a smoothed pocket cuts exactly the area of its own polygon × its depth.

Nesting (`geom/nest.rs`) is one greedy pass: largest pocket first, four quarter turns,
contact positions plus a 2 mm lattice, a 0.1 mm polish, no overlap via the footprint grown
by `padding / 2`, the layout centred in the grid. Two 40×20 tools make a 3×1 grid at
rotation 0 each, with pockets at 63.005..105.005 and 20.995..62.995 × 10..32.

## Finger channels

A channel is a bin-level scoop (`BinSpec.channels`, in the bin layout frame): the same
`Cut` type as a finger hole, cut whether or not the bin holds tools, then intersected with
the interior prism so it never breaches the wall. Its top edge is bevelled by
`cutout_chamfer` and clipped again. The nest endpoint clamps each channel's centre into the
wall keep-out (inset + clearance + padding) using the footprint (`Cut::half_extents`: the
radius for a circle or a drill, the rotated box otherwise).

## Top-edge chamfers

`cutout_chamfer` bevels the top of every pocket and finger hole: a frustum from
`CrossSection::offset(chamfer)` at the top face down to the feature's own outline, clamped
per feature to `pocket_depth - 1` (a profiled pocket's bevel floor is its shallowest band).
A cut's bevel is its plan outline, the dish rim radius for a ball dish, or the cut radius
for a drill. The bevel is a frustum whose cutter is exactly the chamfer tall (no overshoot);
it grows with the width and stays under the wedge bound around the feature's perimeter.

## Finger holes

Seven shapes, cut beside the pockets from the one outline primitive: a `circle` is a ball
dish (a sphere of the cut's radius lowered so its bottom sits on the pocket floor, depth
capped at `2r − min(0.5, r)`), `cylinder` is the drill, and square / rectangle / filleted
rectangle / stadium / rounded square are extruded outlines (the filleted rectangle is a
profile extrude along its length, `r = min(w/3, depth/2)`). The depth resolves cut override
→ placement override → bin cutout depth, clamped to `[5, wall_top_z − GF_BASE_HEIGHT − 2]`.
A cut removes the volume of its own outline at that depth: a 10 × 10 square at 20 mm removes
exactly 2000, a 12 × 8 rectangle 1920, a radius-5 drill the inscribed prism of its circle.

## Geometry contract

The geometry is specified on its own terms; the legacy Python generator was only the landing
oracle (its recorded numbers live in `openspec/changes/archive/`).

- **One cut vocabulary** (`sporvaerk_core::Cut`): a `Cut` carries `x`, `y`, `radius`,
  `shape`, `width`, `height`, `rotation`, `corner_radius`, `depth_override`; a `CutShape` is
  circle, cylinder, square, rectangle, filleted_rectangle, stadium or rounded_square. Finger
  holes and bin-level channels are both `Cut`; there is no second shape enum.
- **One outline primitive**: a plan outline is a rounded rectangle
  (`sporvaerk_core::PlanOutline`): a circle is `width = height = 2r, corner_radius = r`;
  a stadium `corner_radius = min(w, h)/2`; a rounded square 20 % of the short side; a square
  zero. `geom/src/cuts.rs` has one `cut_section` and one extrusion for the family. The
  filleted rectangle is the one depth-filleted cutter (an x/z profile).
- **Tolerance tessellation**: every curve is approximated so no chord's sagitta exceeds
  `CURVE_TOLERANCE_MM` (0.01 mm), `n = pi / acos(1 - tol/r)` clamped 8..256. No fixed
  segment count.
- **No overshoot**: a cutter is exactly its depth; its top face is coplanar with the bin's top
  and the difference is exact (a 40 × 20 × 20 pocket removes 16000.000000 mm³, watertight).
- **Depth**: `depth_override` → placement override → bin `cutout_depth`, clamped
  `[5, wall_top_z - GF_BASE_HEIGHT - 2]`.
- **Bevels** (`geom/src/chamfer.rs`): a frustum from `CrossSection::offset(chamfer)` at the
  top face down to the feature's own outline, clamped per feature to `pocket_depth - 1`; a
  profiled pocket's bevel floor is its shallowest band; a finger hole's bevel is its plan
  outline, the dish rim radius for a ball dish, or the cut radius for a drill.
- **Channels** (`geom/src/cut.rs` + `core::channel_centre_bounds`): bin-level `Cut`s, cut
  whether or not the bin holds tools, clipped to the interior prism, bevelled and clipped
  again, with their centres clamped into the wall keep-out (`inset + clearance + padding`).

Reference values in this tree are **measured from the current geometry**, not copied from the
old generator: a 2×1×4 bin (magnets off, lip off, depth 20) is 93806.2671 mm³; the flat 40 × 20
pocket bin 77806.2671; the tool bin with lip + magnets 76437.6417; a radius-3 drill scoop
563.0436; a 2 mm bevel 266.6667; a radius-5 channel 92239.6017.
