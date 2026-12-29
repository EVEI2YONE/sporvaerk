# Tasks — r62-bin-undo

- [x] 1.1 Red (ui): `ui/src/lib/binHistory.test.ts` — record a placement move → undo restores the previous placements, redo re-instates the move; a new record after an undo drops the redo tail; undo of an added channel takes it away; a burst is one entry; `startBoardHistory` has no undo.
  prove: `pnpm test -- binHistory` → `Test Files 1 failed | 19 passed (20)`, `Tests 218 passed (218)` — the module `./binHistory` did not exist.
- [x] 1.2 `ui/src/lib/binHistory.ts` — `BoardState`, `startBoardHistory`, `recordBoard`, `undoBoard`, `redoBoard`, `canUndoBoard`, `canRedoBoard`, `currentBoard`, `sameBoardState` over `lib/history.ts` (50 entries).
  prove: `pnpm test -- binHistory` → `Test Files 20 passed (20)`, `Tests 223 passed (223)`.
- [x] 1.3 `ui/src/components/BinStep.svelte` — history state over the board; `boardState()`/`recordBoardState()`/`applyBoard()`/`resetHistory()`; recorded on the settled board of every `request('keep'|'fit', save=true)` and on `generate()`; Undo/Redo buttons (`data-testid="bin-undo"` / `"bin-redo"`) in the Board bar, disabled at the stack ends; `Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y` outside text fields; `adopt()` and a fresh board seed the history at the loaded board so the first change is undoable.
  prove: `pnpm check` 0 errors / 0 warnings; browser proof below.
- [x] 1.4 Change `r62-bin-undo`: ui spec delta, validate `--strict`, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (ui) | `pnpm test -- binHistory` | `Test Files 1 failed | 19 passed (20)`, 218 tests passed — module missing |
| UI suite | `pnpm test` | `Test Files 20 passed (20)`, `Tests 223 passed (223)` |
| UI check | `pnpm check` | 0 errors, 0 warnings |
| Browser proof (buttons) | Board group: add channel → Undo → Redo | add `74,557,678.9 → 74,555,671.3 mm³` (1 row), Undo → back to `74,557,678.9` (0 rows, Redo enabled), Redo → `74,555,671.3` (1 row) |
| Browser proof (keyboard) | Ctrl+Z dispatched outside a text field | back to `74,557,678.9 mm³`, 0 rows |
| Gate | `nix flake check --keep-going` | `all checks passed!` (openspec-validate, backend-smoke, ui-build, ui-tests, clippy, fmt) |
| Archive | `nix run .#openspec -- archive r62-bin-undo --yes` | archived as `2026-12-29-r62-bin-undo`; +1 added, ~0 modified; `validate --all --strict` 13 passed, 0 failed |
