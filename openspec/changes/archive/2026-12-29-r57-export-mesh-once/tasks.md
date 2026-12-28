# Tasks — r57-export-mesh-once

- [x] 1.1 Red: `export_extracts_the_mesh_once_and_agrees_with_both_readers` in `backend/crates/geom/src/lib.rs` — `bin.export()` returns bytes equal to `bin.stl()` and a bool equal to `bin.is_watertight()`, with a well-formed STL header/triangle count.
  prove: `cargo test -p sporvaerk-geom export_extracts` → `error[E0599]: no method named export found for struct Bin`.
- [x] 1.2 `backend/crates/geom/src/stl.rs` — `binary_stl_with_watertight(m) -> Result<(Vec<u8>, bool), StlError>`: one `get_mesh_gl64(-1)`, watertightness on that mesh, bytes written from it; `binary_stl` delegates.
  prove: `cargo test -p sporvaerk-geom` → 47 passed.
- [x] 1.3 `backend/crates/geom/src/lib.rs` — `Bin::export()` returns `(Vec<u8>, bool)` from one extraction; `stl()` and `is_watertight()` kept.
  prove: the new test passes; 47 geom tests pass.
- [x] 1.4 `backend/crates/api/src/lib.rs` — all four STL routes (`generate_bin`, `nest_bin`, `layout_bin`, the tool bin route) call `bin.export()` once; no `bin.stl()`/`bin.is_watertight()` pair left.
  prove: `grep "bin\.stl()\|bin\.is_watertight()" backend/crates/api/src/lib.rs` → none; workspace `cargo test` 46+34+47+29+22 passed; clippy clean.
- [x] 1.5 Timing after: release probe — `export()` 1.24 ms vs the old two-call path 2.37 ms (1.13 ms saved per bin response), same 850284-byte STL, watertight true.
  prove: probe transcript in Evidence.
- [x] 1.6 Change `r57-export-mesh-once`: validate (skip_specs), `nix fmt`, stage, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Double extraction cost | release probe (before) | `is_watertight()` 1.24 ms + `stl()` 0.41 ms; `build_bin` 50.5 ms (shell 12.0, lip 10.1, magnets 3.7, difference 19.4) |
| Red first | `cargo test -p sporvaerk-geom export_extracts` | `error[E0599]: no method named export found for struct Bin` |
| Test green | `cargo test -p sporvaerk-geom export_extracts` | 1 passed |
| Geom suite | `cargo test -p sporvaerk-geom` | 47 passed; 0 failed |
| Workspace | `cargo test` | 46 + 34 + 47 + 29 + 22 passed; 0 failed |
| Lints | `cargo clippy --all-targets` | clean |
| Timing after | release probe | `export()` 1.24–1.30 ms vs two-call path 2.37–2.39 ms (1.13 ms saved); 850284-byte STL both, watertight true |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r57-export-mesh-once --yes` | `Task status: complete`, archived as `2026-12-29-r57-export-mesh-once` (skip_specs, no delta) |
| Live endpoint | `curl -w "%{time_total}" /api/bins/layout` ×5 on the rebuilt release binary | 0.058–0.066 s, same headers (563686.3841 mm³, 17948 tris, watertight true), same 897484-byte STL |
