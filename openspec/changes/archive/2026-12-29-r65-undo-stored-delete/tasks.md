# Tasks — r65-undo-stored-delete

- [x] 1.1 Red (ui): `ui/src/lib/binHistory.test.ts` — `recordDiscard` appends a `null` entry (Undo enabled, Redo off); `undoBoard` returns to the board; `redoBoard` returns to the discard; a record after an undone discard drops the redo tail.
  prove: `pnpm test -- binHistory` → `Test Files 1 failed | 19 passed (20)`, `Tests 3 failed | 231 passed (234)`.
- [x] 1.2 `ui/src/lib/binHistory.ts` — entry type `BoardState | null`, `recordDiscard`, `currentBoard` nullable.
  prove: `pnpm test` → 20 files / 234 passed; `pnpm check` 0/0.
- [x] 1.3 UI: `BinStep.svelte` — `discardBoard()` clears grid/placements/channels/binResult and deletes the row; `newBin` records the discard then calls it; `applyBoard(null)` discards; `recordBoardState` tolerates a null current entry; Undo/Redo buttons moved out of the `placements.length > 0` guard so they exist on an empty board.
  prove: `pnpm check` 0/0; browser proof below.
- [x] 1.4 Change `r65-undo-stored-delete`: ui spec delta, docs §7, validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (ui) | `pnpm test -- binHistory` | 3 failed / 231 passed; `recordDiscard is not a function` |
| UI suite | `pnpm test`, `pnpm check` | 20 files / 234 passed; 0 errors 0 warnings |
| Browser proof (discard) | bin 7 (332,220.1 mm³, 2×4) → **New bin** | board empty, 1 → 0 placed, Undo enabled, Redo disabled |
| Browser proof (undo) | **Undo** | board returns: `332,220.1 mm³, 9788 triangles in a 2x4 grid`, 1 placed, Redo enabled; `/api/bins` shows the re-created row (id 7, 2×4, tool 4) |
| Browser proof (redo) | **Redo** | board empty again, 0 placed, no `bin-info` |
| Recovery note | New bin on the WSL dev db deleted row 3 (2×5, tools 4+5) | re-created through `POST /api/bins` as id 8 with the captured JSON; ids now 4, 7, 8 |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r65-undo-stored-delete --yes` | archived as `2026-12-29-r65-undo-stored-delete`; +1 added, ~0 modified |
