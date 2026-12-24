# Tasks — r9-cutout-chamfer

- [x] 1.1 Legacy oracle: a 2×1×4 bin (magnets off, lip off, cutout depth 20) with a 42×24
  pocket at layout (21..63, 10..32): pocket 75346.293778; chamfered 0.5 → 75330.447346,
  0.8 → 75305.173639, 1.0 → 75281.620532, 2.0 → 75081.007235, 5.0 → 73583.489515.
- [x] 1.2 `geom/src/chamfer.rs`: `effective_chamfer`, `pocket_chamfer`,
  `finger_hole_chamfers`, `hole_section`.
- [x] 1.3 `spec.rs`: `BinSpec.cutout_chamfer`.
- [x] 1.4 `build_bin`: cut the pocket and finger-hole bevels (band-aware floor).
- [x] 1.5 7 chamfer tests: clamp, pocket parity, no-pocket no-op, finger hole, dish rim,
  deep-chamfer clamp, valid manifolds.
- [x] 1.6 API: `cutout_chamfer` on the bin query, nest request and generate body + 1 test.
- [x] 1.7 `backend-smoke`: a 2 mm bevel removes 265.29 mm³, watertight.
- [x] 1.8 Gate green, archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Legacy chamfer oracle | legacy `ManifoldSTLGenerator.generate_bin` with `cutout_chamfer` 0.5/0.8/1.0/2.0/5.0 | the five bevel increments 15.846432 / 41.120139 / 64.673246 / 265.286543 / 1762.804263 mm³ |
| Pocket bevel parity | `cargo test -p sporvaerk-geom chamfer_tests` | 7 passed; increments within 1e-3 (0.5..2.0) and 1e-5 relative (5.0); all watertight |
| Finger-hole bevels | same module | drill 0.8 → 43.788318, 2.0 → 280.418604; dish 0.8 → 40.847263 on the 4.90 mm rim |
| Clamp | `the_chamfer_width_is_clamped_to_the_pocket_floor`, `a_deep_chamfer_is_clamped_to_the_pocket_floor` | 30 mm request ≡ 19 mm on a 20 mm pocket |
| API | `cargo test -p sporvaerk-api` | 15 passed (a 2 mm query bevel cuts material and stays watertight) |
| Workspace | `cargo test --workspace --locked` | 82 passed (15 api + 15 core + 40 geom + 12 store) |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Gate + smoke | `nix flake check --keep-going -L` | `all checks passed!`; the 2 mm bevel removes 265.29 mm³ |
