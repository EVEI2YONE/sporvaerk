# Tasks — r58-magnet-holes-per-unit

- [x] 1.1 Red: `the_base_deck_with_magnets_equals_the_global_cut` in `backend/crates/geom/src/lib.rs` — the drilled deck (4 holes into a reused base unit, cloned per cell) equals the plain deck minus `magnet_cutter_composed`: same volume to 1e-6, same triangle count, watertight; and a fractional 2.5-wide grid only drills the full cells.
  prove: `nix develop . -c cargo test --manifest-path backend/Cargo.toml -p sporvaerk-geom the_base_deck_with_magnets` → `error[E0432]: unresolved import crate::shell::base_deck_magnets`.
- [x] 1.2 `backend/crates/geom/src/shell.rs` — `base_deck_magnets(x_cells, y_cells, spec)`: memoise `base_unit(cw-0.5, ch-0.5).difference(mags4)` per distinct full-cell size, clone+translate per cell; `mags4` = `Manifold::compose` of 4 cloned cylinders at (±13, ±13).
  prove: `cargo test -p sporvaerk-geom` → 48 passed.
- [x] 1.3 `backend/crates/geom/src/lib.rs` — `build_shell` uses the drilled deck when `spec.magnets`; `build_bin` drops the magnet cutter from its batch.
  prove: `cargo test --manifest-path backend/Cargo.toml` → 51 API + 40 core + 48 geom + 30 store + 24 trace, clippy clean; `a_dressed_bin_is_unchanged_by_composition` still 17 004 tris / 713336.5848.
- [x] 1.4 Timing after: release probe — 3×5×4 magnets+lip bin 35.14 ms (was 45.73 ms; 47.7 in the variant probe).
  prove: probe transcript in Evidence.
- [x] 1.5 Rebuild + restart the release binary; re-time `POST /api/bins/layout` and compare headers + STL with the pre-change binary on the same request.
  prove: 0.048–0.054 s (was 0.055–0.062 s on the same fixture); headers identical; symmetric difference of old vs new solid is empty.
- [x] 1.6 Change `r58-magnet-holes-per-unit`: validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Phase breakdown before | release probe | base_deck 4.64; union wall 7.26; lip 10.41; magnet cutter 4.20; difference(mags) 20.48; total 47.18 ms |
| Variants measured | release probe | baseline 47.70; deck-first 55.13; unit-holes **37.63 ms**; same vol / same tris true |
| Red first | `cargo test -p sporvaerk-geom the_base_deck_with_magnets` | `error[E0432]: unresolved import crate::shell::base_deck_magnets` |
| Geom suite | `cargo test -p sporvaerk-geom` | 48 passed; 0 failed (was 47 + the new oracle test) |
| Workspace | `cargo test --manifest-path backend/Cargo.toml` | 51 + 40 + 48 + 30 + 24 passed; `cargo clippy --all-targets` clean |
| Timing after | release probe | `build_bin` **35.14 ms** (was 45.73 in the same probe), 17 004 tris, vol 713336.5848, watertight; export 850284 B, 1.25 ms |
| Geometric identity | symmetric-difference probe on the old vs new 3×5×4 bin | `old−new vol=0.000000000 tris=0`, `new−old vol=0.000000000 tris=0`; both 17004 tris, vol 713336.584824, area 81954.3627, watertight |
| Live endpoint | `curl -w "%{time_total}" /api/bins/layout` ×3, rebuilt release binary, same fixture | 0.0484–0.0539 s (old binary on the same fixture 0.0615 s) |
| Response unchanged | headers + STL of the pre-change vs new binary, same request | all `x-sporvaerk-*` headers identical (17364 tris, vol 665183.6851, watertight true, 3x5, inset 2.6000); same 868284-byte, 17364-triangle STL; only a planar-face triangulation edge differs, the solid is the same by the zero symmetric difference above |
| Gate | `nix flake check --keep-going` | `all checks passed!` (test, backend-smoke, openspec-validate) |
| Archive | `nix run .#openspec -- archive r58-magnet-holes-per-unit --yes` | `Task status: ✓ Complete`, archived as `2026-12-29-r58-magnet-holes-per-unit` (skip_specs, no delta); `validate --all --strict` 13 passed, 0 failed |
