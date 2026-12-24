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
| Gridfinity shell / lip / magnets | `geom::shell` | `the_shell_matches_the_legacy_generator`, `the_lip_and_magnets_match_the_legacy_generator` |
| pocket winding after the y-mirror | `geom::pocket::pocket_section` | `a_flat_pocket_matches_the_legacy_generator` (+ red proof) |
| depth-banded pocket | `geom::pocket::profile_bands`, `pocket_cutter` | `a_profiled_pocket_matches_the_legacy_generator` |
| binary STL | `geom::stl::binary_stl` | `the_binary_stl_is_well_formed_and_closed` |

## Smoothing and nesting

Smoothing (`geom/smooth.rs`) is the legacy cutout pipeline: Douglas-Peucker at
`0.3 + level * 1.2` mm, Chaikin with 2 mm corner support, three iterations, a 0.05 mm clean.
The smoothed 40×20 outline is the legacy 16-point ring point for point, and the smoothed
pocket area 920.9128 mm² is why `a_smoothed_tool_produces_the_legacy_smoothed_bin` asserts
76515.085452 mm³ (the legacy 76515.0886 is float32-biased like the flat pockets).

Nesting (`geom/nest.rs`) is the legacy greedy packer: largest pocket first, four quarter
turns, contact positions plus a 2 mm lattice, a 0.1 mm polish, no overlap via the footprint
grown by `padding / 2`, the layout centred in the grid. Two 40×20 tools give the legacy
3×1 grid at rotation 0 each, with pockets at 63.005..105.005 and 20.995..62.995 × 10..32.

## Finger channels

A channel is a bin-level scoop (`BinSpec.channels`, bin-space mm) that joins several
pockets: cut with the same seven cutters as a finger hole, whether or not the bin holds
tools, then intersected with the interior prism so it never breaches the wall. Its top edge
is bevelled by `cutout_chamfer` and clipped again. The nest endpoint clamps each channel's
centre into the wall keep-out (inset + clearance + padding) using the editor footprint (the
radius for a circle or a drill, the rotated box otherwise). Channel volumes match the legacy
generator: 92256.085027 (r5 drill at centre), 93011.178864 (r5 at x = 2, clipped),
89473.336336 (stadium 24×10), 91905.770606 (rectangle 12×8), 92245.640536 (r5, 0.8 mm
bevel), 92927.286859 (ball dish r6).

## Top-edge chamfers

`cutout_chamfer` bevels the top of every pocket and finger hole: a frustum from
`CrossSection::offset(chamfer)` at the top face down to the feature's own outline, clamped
per feature to `pocket_depth - 1` (a profiled pocket's bevel floor is its shallowest band).
A finger hole's bevel is its plan outline, the dish rim radius for a ball dish, or the hole
radius for a drill. Bevel increments match the legacy generator: 15.846432 / 41.120139 /
64.673246 / 265.286543 / 1762.804263 mm³ at 0.5 / 0.8 / 1.0 / 2.0 / 5.0 mm; drill r3 at 0.8
and 2.0 → 43.788318 / 280.418604; dish r6 at 0.8 → 40.847263.

## Finger holes

Seven shapes, cut beside the pockets: a `circle` is a ball dish (a sphere of the hole's
radius lowered so its bottom sits on the pocket floor, depth capped at `2r − min(0.5, r)`),
`cylinder` is the drill, and square / rectangle / filleted rectangle / stadium / rounded
square are extruded outlines (the filleted rectangle is a profile extrude along its length,
`r = min(w/3, depth/2)`). The depth resolves hole override → placement override → bin cutout
depth, clamped to `[5, wall_top_z − GF_BASE_HEIGHT − 2]`. Each shape matches the legacy
generator's cut volume to 1e-3 mm³: circle r10 4175.2661, cylinder r5 1570.1656, square half
5 2000.5, rectangle 12×8 1920.48, stadium 24×10 4352.9143, rounded square 12 2774.1655,
filleted rectangle 12×20 4658.1326.

## Geometry parity

The legacy Python generator's volumes are the oracle. Rust must reproduce them for the same
spec (2×1×4 bin, 40×20 mm pocket at layout (42, 21)):

| Case | Legacy volume (mm³) | Oracle the test asserts | Rust test |
| --- | --- | --- | --- |
| shell, no lip, no magnets | 93826.2506 | the legacy volume (±0.01) | `the_shell_matches_the_legacy_generator` |
| lip + magnets | 94933.3414 | the legacy volume (±0.01) | `the_lip_and_magnets_match_the_legacy_generator` |
| flat pocket, depth 20 | 77826.2938 | exact shell − 16000 = 77826.250598 (±1e-4) | `a_flat_pocket_matches_the_legacy_generator` |
| depth override 10 | 85826.2722 | exact shell − 8000 = 85826.250598 (±1e-4) | `a_depth_override_matches_the_legacy_generator` |
| profile 20→8 mm, step 0.1 | 80226.2873 | exact shell − 40·20·17 = 80226.250598 (±1e-4) | `a_profiled_pocket_matches_the_legacy_generator` |
| tool outline 40×20, clearance 1 | — | exact shell − 42·22·20 = 75346.250598 (±0.01) | `the_bridged_bin_matches_the_legacy_generator_with_clearance` |
| smoothed outline 40×20 (level 0.5) | 76515.0886 | legacy smoothed pocket area 920.9128 mm² → exact shell − area·20 = 76515.085452 (±0.01) | `a_smoothed_tool_produces_the_legacy_smoothed_bin` |

The legacy pocket volumes are all **0.0432 mm³ low at 20 mm depth** (0.0216 at 10, 0.0108 at
5; the same at any footprint): its `CrossSection.area()` reports 923.99784 for an exact
924 mm² rectangle (float32). So the pocket-free shell and lip are matched to the legacy
number, and pocket cuts are matched to the exact prism — a tolerance loose enough to accept
the legacy bias would hide a real error of the same size.

## Errors

One type per layer. `StoreError::{Sqlite, NotFound}` maps to `ApiError::{NotFound, Conflict,
Internal}` in a single `From` impl, so a status code is decided in one place. A missing row
is a 404 with `{"error": "..."}`, never a 500.

## SQLite

A single connection behind a `Mutex`, not a pool: queries are short and synchronous, and a
pool inside an async handler buys contention. `foreign_keys` is enabled on open and the
stations table cascades, so deleting a tool cannot orphan stations.

Migrations are a `&[&str]` slice; each entry runs in its own transaction and bumps
`user_version`. There is no down migration: a released version is moved forward, and a
pre-release database is discardable.

## Nix wiring

`nix/rust.nix` builds the crane library from the flake's own nixpkgs pin (`mkLib pkgs`) and
the fileset; `nix/backend.nix` makes `cargoArtifacts` and the package; `nix/checks.nix`
derives tests, clippy, fmt and the smoke run from the same args + artefacts.

| Attribute | What it is |
| --- | --- |
| `packages.cargoArtifacts` | dependencies, built from a dummy source; changes only with the lockfile |
| `packages.backend` (default) | the workspace built on those artefacts; `doCheck = false` |
| `checks.backend-tests` | `cargo test` on the artefacts |
| `checks.backend-clippy` | `--all-targets -- --deny warnings` |
| `checks.backend-fmt` | `cargo fmt --check` |
| `checks.backend-smoke` | the packaged binary over a real SQLite file |
| `checks.pins` | rustc and openspec versions vs recorded literals |
| `checks.openspec`, `checks.pre-commit`, `checks.treefmt` | repo hygiene |
