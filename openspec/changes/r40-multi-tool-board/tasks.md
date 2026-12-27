# Tasks — r40-multi-tool-board

- [x] 1.1 Red: `ui/src/lib/layoutState.test.ts` for `upsertPlacement`, `removePlacement`, `seedPlacement`, `addPlacement`, `gridFor`, `modeFor` — failed on the missing module.
  prove: `nix develop -c bash -lc 'cd ui && pnpm test -- layoutState'` → `Cannot find module './layoutState'`.
- [x] 1.2 `ui/src/lib/layoutState.ts`: the board's pure transitions plus the fit-vs-keep rule (`gridFor`, `modeFor`).
  prove: `pnpm test` → 14 files, 137 passed.
- [x] 1.3 `LayoutPlane.svelte`: `insetMm` prop (clamps drags/turns via `clampPlacements`' bounds), dashed interior keep-out, remove handle (`onremove`), handles re-anchored to the tool's own bounding box (25 % / 75 % down its right edge).
  prove: browser — handles at cx 657 / 772 next to their own pocket edges 647 / 763; `keepout` rect present.
- [x] 1.4 `BinStep.svelte`: `placements: Placement[]`, `tools` prop, board bar (`N tools on the board`, `+ name` per unplaced tool, `Fit grid`), add/remove/place/fit, adopt `x-sporvaerk-placements` + `-grid`, `parseInset` for clamping, sequence-number guard, empty board posts nothing.
  prove: browser — add/remove post a fit, drag posts the named grid, turn posts a fit, remove-last posts nothing.
- [x] 1.5 `ui/src/lib/api.ts` `layoutBin(grid | null, …)`; `App.svelte` passes `{tools}`.
  prove: `pnpm check` → 0 errors 0 warnings.
- [x] 1.6 Defect found in the browser and fixed: an added tool was clamped back into the old grid and overlapped the placed one; `addPlacement` no longer clamps, the fit grows the grid.
  prove: test `does not clamp the new tool back into the old grid`; browser `overlap: false`, tool 4 at x 144.37, grid 4×5.
- [x] 1.7 Defect found in the browser and fixed: a quarter turn kept the named grid, so the turned pocket hung outside the floor (x −5.8); a turn now fits (`modeFor`).
  prove: test `a drag keeps the grid and a turn fits it`; browser turn → grid 4×5, `inside: true`.
- [x] 1.8 Docs + nix: `ui/docs/design.md` (`layoutState.ts` line), `docs/manual-testing.md` (board bar, add/remove, fit), `nix/ui.nix` PASS literal adds `gridFor, addPlacement`.
  prove: `nix fmt` done; `ui-build` in the gate.
- [x] 1.9 Change `r40-multi-tool-board` (ui: four ADDED requirements, each under 500 chars), validate, gate, commit, archive, `validate --all --strict`.
  prove: `openspec validate r40-multi-tool-board --strict` → valid; `nix flake check --keep-going` → all checks passed!; `validate --all --strict` → 13 passed; tree clean.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI suite | `pnpm test` | 14 files, 137 passed |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Open on one tool | browser | 1 pocket, `487233.3 mm³ … 3x4 grid`; bar `1 tool on the board + tool 2 + tool 3 Fit grid` |
| Add → fit | browser | one POST with no grid; grid 4×5; no overlap; `774833.4 mm³, 22956 triangles` |
| Drag → keep | browser | one POST with `grid_x: 3, grid_y: 5`; only the dragged tool moved |
| Turn → fit | browser | one POST with no grid; `rotation_deg: 90`; both pockets inside the 2.6 inset |
| Remove | browser | fit POST → 1 tool, grid 4×3; last removal → no POST, placeholder |
| Handles | browser | cx 657 / 772 against pocket edges 647 / 763 |
