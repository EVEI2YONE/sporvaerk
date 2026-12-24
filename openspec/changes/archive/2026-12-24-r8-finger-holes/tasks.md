# Tasks — r8-finger-holes

- [x] 1.1 Legacy oracle: seven shapes cut on a 2×1×4 carrier (magnets off, lip off, cutout
  depth 20) — cut volumes 4175.2661, 1570.1656, 2000.5, 1920.48, 4352.9143, 2774.1655,
  4658.1326 mm³ against the 93826.250598 shell.
- [x] 1.2 `geom/src/holes.rs`: the seven cutters, `sphere_dish_depth`, `resolve_depth`,
  `make_finger_holes` + 9 tests (7 exact parity, depth resolution, manifold validity).
- [x] 1.3 `spec.rs`: `FingerHole`, `FingerHoleShape`, `Pocket.finger_holes`.
- [x] 1.4 `build_bin`: cut each pocket's finger holes beside the pockets.
- [x] 1.5 `bridge.rs`: `ToolPocket.finger_holes`, shifted with the outline.
- [x] 1.6 Store migration 4 (`finger_holes` JSON), `StoredFingerHole`, `set_finger_holes`
  + 2 tests (round trip, version-3 migration).
- [x] 1.7 API: `POST /api/tools` accepts `finger_holes`; the tool→bin endpoint cuts them
  + 1 test.
- [x] 1.8 `backend-smoke`: a radius-3 cylinder scoop cuts 565.8 mm³, watertight.
- [x] 1.9 Gate green, archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Legacy finger-hole oracle | legacy `ManifoldSTLGenerator.generate_bin` with a carrier polygon carrying one hole each | cut volumes 4175.2661 (circle r10), 1570.1656 (cylinder r5), 2000.5 (square half 5), 1920.48 (rect 12×8), 4352.9143 (stadium 24×10), 2774.1655 (rounded square 12), 4658.1326 (filleted rect 12×20) |
| The port matches every shape | `cargo test -p sporvaerk-geom hole_tests` | 9 passed; each cut equal to the legacy volume to 1e-3 |
| A hole cuts the shell | `cargo test -p sporvaerk-geom a_hole_cuts_the_shell_through_its_own_pocket` | the bin with the hole is smaller and watertight |
| Depth resolution | `cargo test -p sporvaerk-geom a_hole_depth_override_wins_over_the_placement_and_the_bin` | override 12 → 12, placement 9 → 9, none → 20, below the floor → 5, above the cap → capped |
| Store | `cargo test -p sporvaerk-store` | 12 passed (round trip, version-3 store migrates) |
| API | `cargo test -p sporvaerk-api` | 14 passed (a stored cylinder r3 cuts the 128-gon prism, watertight) |
| Workspace | `cargo test --workspace --locked` | 74 passed (14 api + 15 core + 33 geom + 12 store) |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Gate + smoke | `nix flake check --keep-going -L` | `all checks passed!`; smoke cuts the scoop, watertight |
