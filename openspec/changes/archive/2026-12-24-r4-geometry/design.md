# Design — r4-geometry

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Solid modelling in a new `sporvaerk-geom` crate using **manifold-rust 0.19** (pure Rust port of Manifold) | `manifold3d`/`manifold-csg` C++ bindings (build.rs clones upstream manifold and runs cmake — a fetch inside the Nix build); a hand-written mesh boolean | the crate has no `build.rs` and no native inputs: `grep -c build.rs` is 0; `cargo tree` has no cmake |
| 2 | `sporvaerk-core` stays dependency-pure (`serde` + `thiserror` only); the bands (`depth_bands`, `merge_bands`, `cap_bands`) live there, the solids in `sporvaerk-geom` | putting the geometry in `core` (would break the core purity requirement) | `backend/crates/core/Cargo.toml` deps unchanged; 10 core tests |
| 3 | Parity oracle = the **legacy Python generator's volumes** for the pocket-free bins (shell 93826.2506, lip+magnets 94933.3414) and the **exact prisms** for the pocket cases (93826.250598 − w·h·depth: 77826.250598, 85826.250598, 80226.250598) | "looks right" / triangle counts alone; matching the legacy pocket numbers to 0.05 (they are low by 0.0432·depth/20 mm³ because the legacy `CrossSection.area()` is float32 — 923.99784 for an exact 924 rectangle — and a 0.05 tolerance hid it) | shell and lip matched to 1e-2; pockets exact to 1e-4; a probe measured the legacy cutter area at 923.9978413710933 with exact bounds ±21/±11 |
| 4 | Pocket rings are **winding-normalised after the y-mirror** (outer CCW, holes CW) before `CrossSection::new` (a Positive-fill union) | trusting the input winding | red proof: removing the normalisation fails all three pocket parity tests |
| 5 | `POST /api/bins/generate` returns the STL bytes with volume/triangle/watertight headers rather than writing a file | writing an STL to a data dir and returning a URL (state the store does not need yet) | the api test reads the headers and the STL bytes and checks `len == 84 + 50·n` |
| 6 | STL is **binary** (84 + 50 bytes per triangle), 9-byte header "sporvaerk" | ASCII STL (3× larger, slower to parse) | `the_binary_stl_is_well_formed_and_closed` and the smoke check's size assertion |

## Frame

The solid is modelled centred at the origin with y up (the manifold frame). The API and the
UI speak the layout frame: millimetres from the bin's top-left corner, y down. `layout_to_solid`
is the one conversion (`x − outer_w/2 − 0.25`, `−(y − outer_h/2 − 0.25)`); the depth-profile
axis therefore negates in the solid frame.

## Out of scope this change

Finger holes/channels, chamfers, text labels, partial bins, half-grid base, insert mode,
3MF export. Each is a later change on the same crate; the spec records only what this
change proves.
