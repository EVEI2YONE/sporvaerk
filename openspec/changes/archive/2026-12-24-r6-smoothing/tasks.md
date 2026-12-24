# Tasks — r6-smoothing

- [x] 1.1 Legacy oracle: `prepare_for_generation(smoothed=True, level=0.5)` on the 40 × 20
  outline → 16 points, area 920.912799 mm², bin 76515.0886 mm³ (lip+magnets defaults).
- [x] 1.2 `geom/src/smooth.rs`: `smooth_epsilon`, `simplify_ring`, support points, Chaikin,
  `smooth_ring`, `simplify_outline`, `normalise_rings`, `ring_section_area`,
  `prepare_outline` + 10 tests.
- [x] 1.3 `bridge.rs`: `ToolPocket.smoothed` / `smooth_level`; prepare before clearance.
- [x] 1.4 Store migration 3 (`smoothed`, `smooth_level`), `set_smoothing`, a version-2
  migration test.
- [x] 1.5 API: `smoothed`/`smooth_level` on create; the tool→bin endpoint passes them.
- [x] 1.6 Tests: the legacy 16-point ring, the smoothed bin volume, the API flag.
- [x] 1.7 Gate green, archived, committed (with r7).

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Legacy smoothed outline | legacy `prepare_for_generation(smoothed=True, level=0.5)` (clearance 1) | 16 points, shoelace 920.912799 mm², bbox ±21/±11 |
| The port matches the legacy ring | `cargo test -p sporvaerk-geom the_smoothed_rectangle_is_the_legacy_sixteen_point_ring` | 16 points; every legacy point within 1e-3, both directions |
| Plain DP is the right ring rule | a scratch DP on the 96-point Chaikin ring, ring closed from index 0 | exact 16-point set match; the split-at-farthest variant was not |
| Smoothed bin volume | `cargo test -p sporvaerk-geom a_smoothed_tool_produces_the_legacy_smoothed_bin` | 76515.085452 (legacy 76515.0886 — the float32 area bias), watertight |
| Smoothing flags | `cargo test -p sporvaerk-store` | default true / 0.5, round trip, version-2 store migrates |
| The flag changes the bin | `cargo test -p sporvaerk-api the_smoothing_flag_changes_the_generated_bin` | sharp 76453.3414, smoothed the legacy smoothed pocket, strictly larger |
| Smoothing rules | `cargo test -p sporvaerk-geom smooth` | 10 passed |
| Workspace | `cargo test --workspace --locked` | 63 passed (13 api + 15 core + 25 geom + 10 store) |
| Gate | `nix flake check --keep-going -L` | `all checks passed!` |
