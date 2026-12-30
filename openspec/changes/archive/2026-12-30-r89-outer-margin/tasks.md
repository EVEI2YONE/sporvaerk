# Tasks — r89-outer-margin

- [x] 1.1 core/geom/api/store: `interior_inset`, `BinSpec.margin_mm`, route options, clamp, migration.
  prove: red then green below.
- [x] 1.2 ui: Outer margin slider, `insetMm` from the margin, clamp on change, store round trip.
  prove: `pnpm test`, `pnpm check`, browser below.
- [x] 1.3 specs + docs; gate; commit; archive; `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (core) | `cargo test -p sporvaerk-core the_outer_margin_raises` | `error[E0425]: cannot find value DEFAULT_MARGIN_MM` / `cannot find function interior_inset` |
| Red (geom) | `cargo test -p sporvaerk-geom the_outer_margin` | `error[E0560]: struct spec::BinSpec has no field named margin_mm` |
| Red (store) | `cargo test -p sporvaerk-store a_stored_bin_keeps_its_outer_margin` | `BinDraft has no field named margin_mm`; `no field margin_mm on type Bin` |
| Red (api) | `cargo test -p sporvaerk-api a_placement_outside_the_margin` | left `1:2.0000:21.0000:0`, right `1:26.0000:21.0000:0` |
| Red (ui) | `pnpm test` | 3 failed: dimensionsSummary margin, sameBoard margin, binBody `margin_mm` undefined |
| Green (rust) | `cargo test -p sporvaerk-core -p sporvaerk-geom -p sporvaerk-store -p sporvaerk-api` | core 47, geom 50, store 31, api 103 passed |
| Green (ui) | `pnpm test`; `pnpm check`; `pnpm build` | 295 passed; svelte-check 0/0; built |
| Slider on load | browser, Wera bin | `margin` 5; summary `4 u · margin 5 mm · 2×5 · 84 × 210 mm`; keep-out rect x 5, y 5, 74 × 200 |
| Raise to 12 | slider set to 12 | one `/api/bins/layout` + `PUT /api/bins/4`; keep-out x 12, y 12, 60 × 186; summary `4 u · margin 12 mm · 2×5 · 84 × 210 mm` |
| Stored margin | `GET /api/bins/4` after the change | `margin_mm: 12.0` |
| Placement pulled in | `POST /api/bins/layout` margin 12, tool 5 at x 2 | `x-sporvaerk-placements: 5:33.1814:105.0000:0`, `x-sporvaerk-inset-mm: 12.0000` |
| Default margin | same call without `margin_mm` | `5:26.1814:105.0000:0`, `x-sporvaerk-inset-mm: 5.0000` |
| Negative margin | same call with `margin_mm: -1` | 409 |
| Restored | slider back to 5 | keep-out 5, 5, 74 × 200; board `saved`; bin row `margin_mm: 5.0` |
| Validate | `nix run .#openspec -- validate r89-outer-margin --strict` | `Change 'r89-outer-margin' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` (after dropping a trailing space and `clippy::cloned_ref_to_slice_refs`) |
| Archive | `nix run .#openspec -- archive r89-outer-margin --yes` | archived as `2026-12-30-r89-outer-margin`; geometry ~1 modified + 1 added, backend +1, ui +1 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Known consequence

The Wera bin is 2 × 5 (84 × 210 mm) for a 201.8 mm tool: the pocket needs 203.8 mm with
clearance, the 5 mm interior is 200 mm, so the cut is 2 mm short at each end (the plane still
draws the pocket full size). Fit grid (auto_size with the margin) gives 2 × 6; a smaller
margin restores the pocket.
