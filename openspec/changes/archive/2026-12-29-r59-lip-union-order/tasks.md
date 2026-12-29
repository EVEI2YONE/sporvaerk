# Tasks — r59-lip-union-order

- [x] 1.1 Red: `the_lip_united_with_the_wall_first_is_the_same_solid` in `backend/crates/geom/src/lib.rs` — the new order (wall ∪ lip ring, then ∪ deck) equals the current `add_lip_features` build: 17 004 triangles, volume 713336.5848 to 1e-6, watertight, symmetric difference zero both ways.
  prove: `nix develop . -c cargo test --manifest-path backend/Cargo.toml -p sporvaerk-geom the_lip_united_with_the_wall_first` → `error[E0425]: cannot find function build_shell_with_lip in module crate::shell`.
- [x] 1.2 `backend/crates/geom/src/shell.rs` — `lip_ring(outer_w, outer_h, wall_top_z)` (lip block minus its notch); `add_lip_features` delegates to it; `build_shell_with_lip(spec)` unites wall with the lip ring, then onto the deck.
  prove: `cargo test -p sporvaerk-geom` → 49 passed.
- [x] 1.3 `backend/crates/geom/src/lib.rs` — `build_bin` calls `build_shell_with_lip`.
  prove: workspace tests + clippy clean; `a_dressed_bin_is_unchanged_by_composition` still 17 004 tris / 713336.5848.
- [x] 1.4 Timing after: release probe — 3×5×4 magnets+lip bin **28.70 ms** (was 35.14 after r58, 45.73 before r58).
  prove: probe transcript in Evidence.
- [x] 1.5 Rebuild + restart the release binary; re-time `POST /api/bins/layout`, compare headers and STL with the pre-r59 binary on the same request.
  prove: 0.0411–0.0454 s (old binary 0.0495–0.0523 s); headers identical; STL bytes identical (sha256 8dcc0df2…).
- [x] 1.6 Change `r59-lip-union-order`: validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Phases after r58 | release probe | union(deck,wall) 11.2–11.8; notch build 3.9–4.1; lip_solid−notch 1.3–1.4; body+lipring 8.5–9.4 ms |
| Variants | release probe | current 33.7–39.2; wall∪lip-first **27.7–29.5**; tall-clipped 27.3–27.7 (16916 tris, rejected — the mesh must not change); unclipped tall 617 815 mm³ (rejected — the notch hollowed the wall) |
| Red first | `cargo test -p sporvaerk-geom the_lip_united_with_the_wall_first` | `error[E0425]: cannot find function build_shell_with_lip in module crate::shell` |
| Geom suite | `cargo test -p sporvaerk-geom` | 49 passed; 0 failed (48 + the new oracle test) |
| Workspace | `cargo test --manifest-path backend/Cargo.toml` | 51 + 40 + 49 + 30 + 24 passed; `cargo clippy --all-targets` clean |
| Timing after | release probe | `build_bin` **28.70 ms** (35.14 after r58), 17 004 tris, vol 713336.5848, watertight; export 850 284 B, 1.26 ms |
| Live endpoint | `curl -w "%{time_total}" /api/bins/layout` ×3, same fixture | new 0.0411–0.0454 s, old binary 0.0495–0.0523 s |
| Response unchanged | headers + STL of the pre-r59 vs new binary, same request | all `x-sporvaerk-*` headers identical (17364 tris, vol 665183.6851, watertight true, 3x5, inset 2.6000); **STL bytes identical**, sha256 8dcc0df2d02328868d875d4b6ee6252b1be52a6dc25358faa8f28037c3f60328 on both |
| Geom identity | oracle test | wall∪lip-first vs old order: 17 004 tris, vol 713336.584824, zero symmetric difference both ways, watertight |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r59-lip-union-order --yes` | Task status: ✓ Complete; archived (skip_specs, no delta); `validate --all --strict` all pass |
