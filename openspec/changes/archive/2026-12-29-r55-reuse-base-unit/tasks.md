# Tasks — r55-reuse-base-unit

- [x] 1.1 Red: `the_base_deck_is_the_same_solid_either_way` in `backend/crates/geom/src/lib.rs` — the memoised deck equals a per-cell fresh deck (same triangles, volume to 1e-6) for 3×5; a fractional 2.5-wide grid gets its own partial-cell bucket (max x 52.25, watertight, smaller than a full 3×2 deck).
  prove: `nix develop -c cargo test -p sporvaerk-geom the_base_deck` → `error[E0432]: unresolved import crate::shell::base_deck`.
- [x] 1.2 `backend/crates/geom/src/shell.rs` — `base_deck(x_cells, y_cells)` memoises `base_unit` per `(w, h)` rounded 1e-6 and clones it into each position; `build_shell` calls it; `magnet_cutter_composed` builds one `cylinder` and clones it per hole.
  prove: `cargo test -p sporvaerk-geom` → 46 passed.
- [x] 1.3 Timing after: release probe — 3×5×4 magnets+lip 46.4 ms (was 74.1, was 185.4 before r54), 17 004 tris, volume 713336.5848, watertight; lip-only 21.7 ms (was 49.1).
  prove: probe transcript in Evidence.
- [x] 1.4 Change `r55-reuse-base-unit`: validate, `nix fmt`, stage, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Rebuild is the cost | release probe (before) | 15 `base_unit()` 28.88 ms; 1 + 15 clones 2.08 ms; same num_tri |
| Cylinder rebuild | release probe (before) | 60 `cylinder()` 1.90 ms; 1 + 60 clones 0.87 ms; 9 120 tris |
| Whole bin before | release probe | `build_bin` 73.2–77.8 ms, 17 004 tris, vol 713336.5848 |
| Red first | `cargo test -p sporvaerk-geom the_base_deck` | `error[E0432]: unresolved import crate::shell::base_deck` |
| Geom suite | `cargo test -p sporvaerk-geom` | 46 passed; 0 failed |
| Timing after | release probe | 3×5×4 magnets+lip 46.4–49.9 ms (was 74.1), 17 004 tris, vol 713336.5848, watertight; lip-only 21.7 ms (was 49.1) |
| Live endpoint after | `curl -w "%{time_total}" /api/bins/layout` ×5, rebuilt release binary | 0.058–0.063 s (was 0.195–0.208 s), headers identical (563686.3841 mm³, 17948 tris, 3x5, watertight true) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (clippy, fmt, test, openspec-validate, backend-smoke) |
| Archive | `nix run .#openspec -- archive r55-reuse-base-unit --yes` | `Task status: complete`, archived as `2026-12-29-r55-reuse-base-unit` (skip_specs, no delta) |
