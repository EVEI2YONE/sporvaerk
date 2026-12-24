# Tasks — r11-own-spec

- [x] 1.1 Measure before choosing: the seven shapes collapse (circle r5 ≡ rounded_rect(10,10,5),
     48 verts, area 78.3157; square ≡ rounded_rect(r=0), 4 verts, 100.0000); 128 segments on
     r3 = 8192 triangles at 0.0009 mm, 32 = 512 at 0.014 mm; a coplanar cut is exact
     (16000.000000 mm³, watertight).
- [x] 1.2 `core/src/cut.rs`: `CutShape`, `PlanOutline`, `Cut`, `sphere_dish_depth`,
      `sphere_rim_radius`, `CURVE_TOLERANCE_MM`, `arc_segments`, `corner_segments`, 3 tests.
- [x] 1.3 Delete `FingerHole`/`FingerHoleShape` (spec.rs) and `ChannelShape` /
      `channel_half_extents` (core); re-point `geom`, `store`, `api` at `Cut`.
- [x] 1.4 `geom/src/cuts.rs`: one `cut_cutter`, one `cut_section`, `cut_chamfer`,
      `make_cuts`, `make_cut_chamfers`; `holes.rs` deleted.
- [x] 1.5 Remove the 0.01 overshoot (pocket, cut, magnet, bevel); replace the fixed 48/128
      with the tolerance in `shell::rounded_rect` and the cutters.
- [x] 1.6 Rewrite the 16 parity tests as property tests; rename the two remaining
      legacy-named tests; clean the comments that named the old generator as authority.
- [x] 1.7 Store: `finger_holes` is `Vec<Cut>`; a row written with the old string shape
      still loads (test).
- [x] 1.8 Re-measure every smoke expectation; the smoke passes.
- [x] 1.9 Gate green, archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| One vocabulary | `grep -rn "enum .*Shape" backend/crates` | one: `sporvaerk_core::cut::CutShape` |
| A cut removes its own prism | `cargo test -p sporvaerk-geom --locked` | 46 passed (flat 16000.000000 at 1e-6; override, profiles, four footprints, square, rectangle) |
| Tolerance holds | `cargo test -p sporvaerk-core` | 19 passed (sagitta ≤ 0.01 for r 0.5..25; floor 8, ceiling 256) |
| No legacy test names | `grep -rn "fn .*legacy" backend/crates` | none |
| Workspace | `cargo test --workspace --locked` | 94 passed (16 api + 19 core + 46 geom + 13 store) |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Gate + smoke | `nix flake check --keep-going -L` | `all checks passed!`; smoke numbers re-measured |
