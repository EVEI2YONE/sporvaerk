# Tasks — r5-tool-to-bin

- [x] 1.1 Legacy reference with clearance: 40×20 outline, 1 mm miter, 2×1×4 bin, no magnets,
  no lip → 75346.2938 mm³.
- [x] 1.2 Core: `auto_size`, `grid_fits`, `extent_along`, `fraction_stations`, `placed_axis`,
  `centre_shift`, `effective_depth_override`, `bin_interior_inset` + 5 tests.
- [x] 1.3 Store: migration 2 (outline, profile axis/step), `create_tool` outline,
  `set_profile_meta` + 2 tests (round trip, version-1 migration).
- [x] 1.4 Geom: `bridge.rs` (`offset_rings`, `pocket_for_tool`) + 3 tests (centring/clearance
  bounds, legacy volume, profile fractions).
- [x] 1.5 API: outline on create, `axis_deg` on profile, `POST /api/tools/{id}/bin` + 2 tests.
- [x] 1.6 `backend-smoke`: create a tool with an outline, ask for its bin, assert grid 2×1 and
  volume 75346.2938.
- [x] 1.7 Gate green, archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Legacy oracle with clearance | legacy `PolygonScaler.prepare_for_generation(clearance=1.0, smoothed=False)` + `ManifoldSTLGenerator.generate_bin` | pocket grown to 42×22; volume **75346.2938** mm³ — but the ideal is 75346.2506: the legacy `CrossSection.area()` reports 923.99784 for an exact 42×22 rectangle (float32), so it cuts 0.0432 mm³ short at 20 mm, the same at any footprint and proportional to depth |
| Core rules | `cargo test -p sporvaerk-core` | 15 passed (5 new) |
| Store migration + outline | `cargo test -p sporvaerk-store` | 8 passed (outline round trip; a version-1 db migrates and lists its tools) |
| Geom bridge parity | `cargo test -p sporvaerk-geom` | 10 passed; bridged bin volume 75346.2506 (shell − exact 42×22×20 pocket), watertight; bounds 21…63 × 10…32 for the 40×20 outline with 1 mm clearance |
| Exact cuts | `cargo test -p sporvaerk-geom a_rectangular_pocket_removes_exactly_its_prism` | 42×22 → 18480.000000, ×10 → 9240.000000, ×5 → 4620.000000, 20×10×20 → 4000.000000 (|diff| < 1e-6) |
| API | `cargo test -p sporvaerk-api` | 10 passed (outline stored; tool bin `model/stl`, grid `2x1`, watertight; no-outline tool → 409) |
| Workspace | `cargo test --workspace --locked` | 43 passed (10 api + 15 core + 10 geom + 8 store) |
| R4 pocket tests tightened | `cargo test -p sporvaerk-geom` | the R4 pocket assertions moved from the legacy numbers (±0.05, which hid a 0.0432 mm³ float32 bias) to the exact prisms (±1e-4) |
| R4 pocket tests tightened | `cargo test -p sporvaerk-geom` | the four R4 pocket assertions moved from the legacy numbers (±0.05) to the exact prisms (±1e-4): 77826.250598, 85826.250598, 80226.250598 |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Gate + smoke | `nix flake check --keep-going -L` | `all checks passed!`, openspec 13/13; smoke creates the tool, gets a 2×1 bin (lip+magnets defaults), volume 76453.3414 = 94933.341432 − 18480 |
