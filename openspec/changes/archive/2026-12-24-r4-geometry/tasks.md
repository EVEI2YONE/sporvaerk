# Tasks — r4-geometry

- [x] 1.1 Reference volumes from the legacy Python generator for five bins into
  `r4` evidence.
- [x] 1.2 `sporvaerk-core`: `Band`, `depth_bands`, `merge_bands`, `cap_bands` + 4 tests.
- [x] 1.3 `sporvaerk-geom` crate: `shell.rs`, `pocket.rs`, `stl.rs`, `spec.rs`, `lib.rs`.
- [x] 1.4 Parity tests (6): shell, lip+magnets, flat pocket, override, profile bands, STL.
- [x] 1.5 Winding normalisation after the y-mirror (fixes empty pocket sections) + red proof.
- [x] 1.6 `POST /api/bins/generate` + 2 api tests; lockfile regenerated for geom.
- [x] 1.7 `checks.backend-smoke` generates a bin through the packaged binary and asserts
  the legacy volume, watertightness and STL size.
- [x] 1.8 Gate green, archived, committed.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Legacy oracle for the five reference bins | legacy `ManifoldSTLGenerator.generate_bin` on 2×1×4 bins (`/tmp/ref/reference.json`) | shell 93826.2506 (1204 tris); lip+magnets 94933.3414 (5916); flat pocket 77826.2938 (1476); override 85826.2722; profile 80226.2873 (1488). **Note (found in R5):** every legacy pocket volume is 0.0432·(depth/20) mm³ low — its `CrossSection.area()` is float32-biased (923.99784 for an exact 924 rectangle), so the exact ideal prism is the pocket oracle and the legacy number only for the pockets-free shell and lip |
| The Rust port matches the oracle | `cargo test -p sporvaerk-geom` | 7 passed (R5 added the exactness test); shell 93826.250598 and lip+magnets 94933.341432 to 1e-2, pockets exact to 1e-4 (77826.250598, 85826.250598, 80226.250598 — each the exact shell minus the exact prism); shell bbox −41.75…41.75 × −20.75…20.75 × 0…28; watertight |
| The winding fix is load-bearing | normalisation removed, `cargo test -p sporvaerk-geom` | 3 pocket parity tests FAILED; restored → 6 passed |
| Depth bands | `cargo test -p sporvaerk-core` | 10 passed |
| API | `cargo test -p sporvaerk-api` | 8 passed (STL `model/stl`, volume header 77826.2938, watertight header true, `len == 84 + 50·n`; 409 on a zero grid) |
| Workspace | `cargo test --workspace --locked` | 28 tests passed (6 api + 10 core + 6 geom + 6 store) |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Gate | `nix flake check --keep-going -L` | `all checks passed!` (see the smoke PASS line naming the bin STL) |
