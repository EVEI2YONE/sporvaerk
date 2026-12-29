# Tasks — r60-tool-finger-holes

- [x] 1.1 Red (api): `setting_finger_holes_changes_the_bin_volume` and `finger_holes_are_validated` — `POST /api/tools/{id}/finger-holes` replaces the list (a radius-3 cylinder loses the inscribed 20 mm prism), radius 0 / non-numeric is refused, `[]` clears, a missing tool is 404.
  prove: `cargo test -p sporvaerk-api setting_finger_holes` → `set holes: null` (404) before the route.
- [x] 1.2 `backend/crates/api/src/lib.rs` — `SetFingerHoles`, `set_finger_holes`, the route next to `/outline`.
  prove: `cargo test -p sporvaerk-api` → 53 passed (2 new).
- [x] 1.3 Red (ui): `ui/src/lib/holes.test.ts` — `notchAtLongEdge` wide (0, minY) rot 0 44×26, tall (minX, 0) rot 90, square rot 0.
  prove: `pnpm test -- holes` → module `./holes` not found (18th file failed).
- [x] 1.4 `ui/src/lib/holes.ts`, `ui/src/lib/holeShape.ts`, `ui/src/lib/api.ts` (`setFingerHoles`) — the notch rule, the shape-aware field rule, the client call.
  prove: `pnpm test` → 19 files / 213 passed; `pnpm check` 0/0.
- [x] 1.5 `ui/src/components/BinStep.svelte` — the Tool group's `Finger holes` list (shape label, radius or width/height by shape, remove, `+ Add notch`, `Clear holes`); a change posts, calls `onupdated`, re-requests the board.
  prove: browser proof — add notch 74,557,678.9 → 74,553,049.4 mm³ (1 row, stadium 44 × 26), width 60 → 74,550,267.5, remove → back to 74,557,678.9.
- [x] 1.6 Change `r60-tool-finger-holes`: spec deltas (geometry + ui), validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (api) | `cargo test -p sporvaerk-api setting_finger_holes` | FAILED: `set holes: null` (no route yet) |
| Red (ui) | `pnpm test -- holes` | `Test Files 1 failed \| 17 passed (18)` — `./holes` cannot be resolved |
| API suite | `cargo test --manifest-path backend/Cargo.toml` | 53 api + 40 core + 49 geom + 30 store + 24 trace passed |
| UI suite | `pnpm test`, `pnpm check` | 19 files / 213 passed; svelte-check 0 errors 0 warnings |
| Browser proof (add) | dev build, Wera bin 2×5, Tool group | 74,557,678.9 → 74,553,049.4 mm³ (4 629.5 mm³ cut), 1 hole row, stadium 44 × 26, no radius field |
| Browser proof (width) | width 44 → 60 | 74,550,267.5 mm³ (2 781.9 more removed) |
| Browser proof (remove) | Remove | back to 74,557,678.9 mm³, 0 rows, "No finger holes yet" |
| Gate | `nix flake check --keep-going` | `all checks passed!` (openspec-validate, backend-smoke, ui-build, ui-tests, clippy, fmt) |
| Archive | `nix run .#openspec -- archive r60-tool-finger-holes --yes` | archived as `2026-12-29-r60-tool-finger-holes`; +0 added, ~2 modified; `validate --all --strict` 13 passed, 0 failed |
