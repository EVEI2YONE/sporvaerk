# Tasks — r54-compose-disjoint-solids

- [x] 1.1 Red: `a_dressed_bin_is_unchanged_by_composition` in `backend/crates/geom/src/lib.rs` — a 3×5×4 bin with magnets and lip is watertight, status `NoError`, volume 713336.5848 mm³ ± 1e-3, 17 004 triangles; the composed magnet cutter equals the unioned one triangle-for-triangle; the composed shell is watertight to the wall top.
  prove: `nix develop -c cargo test -p sporvaerk-geom a_dressed_bin` → failed to compile: `cannot find function magnet_cutter_composed in module crate::shell`.
- [x] 1.2 `backend/crates/geom/src/shell.rs` — `make_magnet_holes` composes its disjoint cylinders (`Manifold::compose`) and is exposed as `magnet_cutter_composed`; `build_shell` composes the disjoint base units into a deck and unions the wall onto it.
  prove: `nix develop -c cargo test -p sporvaerk-geom a_dressed_bin` → 1 passed.
- [x] 1.3 `backend/crates/geom/src/lib.rs` — `pairwise_disjoint` (bounding-box test) chooses between `Manifold::compose(&cutters)` and `batch_boolean(Add)`; the doc states composing overlapping parts is non-manifold.
  prove: `nix develop -c cargo test -p sporvaerk-geom` → 45 passed; `cargo test` workspace → 46 + 34 + 45 + 28 + 22 passed; clippy clean.
- [x] 1.4 Timing: release probe after the change — 3×5×4 magnets+lip 74.1 ms (was 185.4 ms), 17 004 triangles, volume 713336.5848 unchanged, watertight; lip-only 49.1 ms (was 69.0 ms).
  prove: release probe transcript in Evidence.
- [x] 1.5 Change `r54-compose-disjoint-solids`: validate, `nix fmt`, stage by name, gate, commit, archive, `validate --all --strict`.
  prove: `nix run .#openspec -- validate r54-compose-disjoint-solids --strict`; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Hot spot identified | release probe (`cargo run --release -p sporvaerk-geom --example perfprobe2`) | `build_shell` 61 ms (7 076 tris); `make_magnet_holes` 100.7 ms (9 120 tris); `build_bin` magnets=false lip=false 58.1 ms, lip=true 69.0 ms, magnets=true lip=true 192.1 ms |
| Magnet union is the cost | perfprobe3 | 1 cylinder 112 µs; 60 clones 813 µs; `batch_boolean Add` of 60 **105.0 ms** (9 120 tris); sequential union 104.6 ms |
| Compose is equivalent | perfprobe4 | compose 60 cylinders **3.36 ms**, same 9 120 tris, same volume 4053.9139, same bounds; 15 base units compose 2.3 ms vs boolean 19.8 ms |
| Candidate identical | perfprobe5 | BASE 185.4 ms / 17 004 tris / vol 713336.5848; CAND 30.1 ms / 17 004 tris / vol 713336.5848 (diff 0.000000) / watertight / NoError |
| Red first | `cargo test -p sporvaerk-geom a_dressed_bin` | failed to compile: `cannot find function magnet_cutter_composed in module crate::shell` |
| Test green | `cargo test -p sporvaerk-geom a_dressed_bin` | 1 passed |
| Geom suite | `cargo test -p sporvaerk-geom` | 45 passed; 0 failed |
| Whole workspace | `cargo test` (release via nix develop) | 46 + 34 + 45 + 28 + 22 passed; 0 failed |
| Lints | `cargo clippy --all-targets` | clean, no warnings in geom |
| Timing after | release probe perfprobe6 | 3×5×4 magnets+lip 74.1 ms (was 185.4), 17 004 tris, vol 713336.5848, watertight; lip-only 49.1 ms (was 69.0) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (rebuilt sporvaerk, clippy, fmt, test, openspec-validate, backend-smoke) |
| Archive | `nix run .#openspec -- archive r54-compose-disjoint-solids --yes` | `+ 1 added`, `Totals: + 1, ~ 0, - 0`; archived as `2026-12-28-r54-compose-disjoint-solids` |
| Specs after archive | `nix run .#openspec -- validate --all --strict` | 13 passed, 1 failed (14 items): spec/geometry valid; the unrelated open change `r50-plumb-trace` (empty delta, present before this change) |
