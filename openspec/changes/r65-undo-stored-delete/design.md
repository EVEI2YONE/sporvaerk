# Design — r65-undo-stored-delete

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | A history entry is `BoardState \| null`; `null` means the discarded (empty) board, recorded by `recordDiscard` | a sentinel BoardState with grid 0 and no placements (would look like a real board to `sameBoardState` / `applyBoard`); a tagged union with a `discarded` key (more shape for one state) | vitest: `recordDiscard` → `currentBoard` null, the entry before it is the board, redo returns null |
| 2 | Undo of a discard restores the board through the normal save path (`savedBinId` is null after a discard, so the next save POSTs a new row) | re-creating the row under its old id (the API has no id-preserving create; DELETE removed it) | browser: row count 0 after New bin; Undo → row count 1 with the same volume; the id is a new one |
| 3 | Redo of a restored discard discards again through the same `discardBoard()` | deleting the row without clearing the board (would leave a board with no row) | browser: Redo → board empty, row gone |
| 4 | `discardBoard()` clears `channels` too | leaving the bin-level channels on an empty board (the next `add(tool)` would post them into a brand-new bin — the old code did) | browser: channel present → New bin → add the tool → the bin has no channel (volume equals the no-channel bin) |
| 5 | `newBin` records the discard only when a history exists (a board was loaded or recorded) | recording a discard on a null history (nothing to undo to) | vitest: `recordDiscard` on a started history; the component calls it only when `boardHistory` is non-null |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- binHistory` | see tasks |
