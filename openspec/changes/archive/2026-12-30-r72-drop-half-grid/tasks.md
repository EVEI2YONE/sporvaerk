# Tasks — r72-drop-half-grid

- [x] 1.1 Red tests: `grid_fits(2.5, 1.0)` is false (core); `parseGrid('2.5x1')` is null (ui); `POST /api/bins/generate` with `grid_x: 2.5` is 409 (api).
  prove: each failed before the code changed — core assertion `a fractional grid does not fit` FAILED; api 200 vs 409 FAILED; ui `parseGrid('2.5x1')` returned `{x:2.5,y:1}` FAILED.
- [x] 1.2 `core`: `auto_size` drops `half_grid` and snaps to whole cells; `grid_fits` requires whole cells ≥ 1.
  prove: `cargo test -p sporvaerk-core` → 40 passed.
- [x] 1.3 `geom`: `nest_placed_tools`/`score_of` drop `half_grid`; `base_cell_layout` whole equal cells; `base_deck_magnets` drills every cell; fractional-grid test blocks removed.
  prove: `cargo test -p sporvaerk-geom` → 49 passed; the deck and deck-with-magnets oracle tests unchanged.
- [x] 1.4 `api`: call sites drop the flag; fractional `grid_x`/`grid_y` is a 409 naming whole cells on generate, layout, nest, bin-for-tool and stored bins.
  prove: `cargo test -p sporvaerk-api` → 92 passed; clippy clean.
- [x] 1.5 `ui`: `parseGrid` whole numbers only.
  prove: `pnpm test` → 20 files / 260 passed; `pnpm check` 0 errors 0 warnings.
- [x] 1.6 Specs: REMOVED `tools` "A bin is auto-sized from its tool", ADDED "A bin is auto-sized from its tool in whole cells"; ADDED `geometry` "A grid is a whole number of cells". `validate r72-drop-half-grid --strict`.
  prove: validate → `Change 'r72-drop-half-grid' is valid`.
- [x] 1.7 Docs: DECISIONS D41 + D34 + legacy optimise row; `docs/manual-testing.md` §7; `docs/research/tooltrace-vs-tracefinity.md` row 15; `MILESTONES.md` out-of-scope line.
  prove: grep for half-grid/partial bin outside the archive and this change is empty.
- [x] 1.8 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (core) | `cargo test -p sporvaerk-core grid_fits` | FAILED: `a fractional grid does not fit` |
| Red first (api) | `cargo test -p sporvaerk-api fractional_grid` | FAILED: left 200, right 409 |
| Red first (ui) | `pnpm test -- layout` | `Test Files 1 failed \| 19 passed (20)`; `Tests 1 failed \| 259 passed (260)` |
| Core | `cargo test -p sporvaerk-core` | 40 passed, 0 failed |
| Geom | `cargo test -p sporvaerk-geom` | 49 passed, 0 failed |
| API | `cargo test -p sporvaerk-api` | 92 passed, 0 failed |
| Clippy | `cargo clippy --all-targets --locked` | clean |
| UI | `pnpm check`, `pnpm test` | 0 errors 0 warnings; 20 files / 260 passed |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r72-drop-half-grid --yes` | archived as `2026-12-30-r72-drop-half-grid`; +2 added, -1 removed; `validate --all --strict` 14 passed, 0 failed |
| Validate | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Not covered here

- The archived change records under `openspec/changes/archive/` and `main`'s legacy Python
  implementation still name the half grid and partial bins; they record what existed and are
  deliberately left as history.
- The `DECISIONS.md` "Resolved by research" row 77 (the legacy `optimise` route from `main`)
  is a record of a past implementation; its test-name cell mentioned half-grid snapping and
  that phrase is dropped, the rest of the row is unchanged.
