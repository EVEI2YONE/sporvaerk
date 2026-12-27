# Tasks — r43-stored-board-ui

- [x] 1.1 Red: `layoutState.test.ts` gains `samePlacements`, `sameBoard`, `binBody` tests (5 new) — failed with `samePlacements is not a function` before the helpers existed.
  prove: `nix develop -c bash -lc 'cd ui && pnpm test -- layoutState'` → 5 failed, old tests passed.
- [x] 1.2 `layoutState.ts`: `BoardSnapshot`, `samePlacements` (0.01 mm tolerance), `sameBoard`, `binBody`; `api.ts`: `BinSaveBody`, `SavedBin`, `listBins`, `createBin`, `updateBin`, `deleteBin` (204-safe).
  prove: `pnpm test` → 14 files, **153 passed**; `pnpm check` → 0/0.
- [x] 1.3 `BinStep.svelte`: `loadTool` (GET `/api/bins?tool_id=`, adopt row or seed fresh, nothing written on load), `queueSave`/`flushSave`/`saveNow` (POST first, PUT after, 400 ms debounce, `writeSeq` guard, unchanged board skipped), `adopt`, `newBin`, DELETE on empty board, board-bar save hint, `New bin` button.
  prove: browser transcripts below.
- [x] 1.4 Browser proof (5173): load with no row (GET then layout POST, no write), drag → POST `/api/bins`, reload → same board read-only, drag after reload → `PUT /api/bins/2`, add tool → PUT, remove all → DELETE, two-tool reload restored.
  prove: see Evidence rows.
- [x] 1.5 Docs + nix: `docs/manual-testing.md` §4 (select opens its stored bin; `· saved` hint; New bin), `ui/docs/design.md` (`layoutState.ts` + `api.ts` lines), `nix/ui.nix` PASS literal adds `sameBoard, binBody`.
  prove: grep of both docs; gate's ui-tests.
- [x] 1.6 Change `r43-stored-board-ui`: MODIFIED "Several tools share the layout plane" (three scenario names kept), ADDED three requirements, all prose under 500 chars — measured before archiving.
  prove: `openspec validate r43-stored-board-ui --strict` → valid.
- [x] 1.7 `nix fmt`, `nix flake check --keep-going`, commit (named files only — not `m7a-scan-handoff`), archive, `validate --all --strict` → 13 passed, rebuild `ui/dist`, restart 8787, bundle carries `New bin`.
  prove: gate `all checks passed!`; served bundle grep.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| UI suite | `pnpm test` | 14 files, 153 passed |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Load, no row | browser | `GET /api/bins?tool_id=3` → `POST /api/bins/layout`; no write |
| Drag → save | browser | `POST /api/bins/layout` → `POST /api/bins`; bar `· saved`; pocket `73.6, 84.0 mm` |
| Reload | browser | `GET /api/bins?tool_id=3` → layout POST with grid `3x4` named; pocket back at `73.6, 84.0`; no write |
| Drag after reload | browser | `POST /api/bins/layout` → `PUT /api/bins/2` |
| Add tool | browser | fit POST → `PUT /api/bins/2`; grid 4×5; `774833.4 mm³, 22956 triangles` |
| Remove all | browser | `PUT` then `DELETE /api/bins/2`; `GET /api/bins` → `[]`; placeholder |
| Two-tool reload | browser | both pockets back at `52.7, 105.0` and `134.1, 105.0`; same 4×5 grid; read-only on load |
