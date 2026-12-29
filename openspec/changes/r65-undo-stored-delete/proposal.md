# r65-undo-stored-delete: a discarded board can be undone

## Why

**New bin** in the Board group clears the board and deletes the stored row at once, and the
board history (r62) never sees it: `boardState()` needs a grid and a placement, so an empty
board is no snapshot, and the discard is not recorded. A stray press on **New bin** is
therefore the one action in the bin editor that cannot be undone — the exact gap the r62
record noted ("undo of `newBin` (a stored delete)", D34).

## What Changes

- `ui/src/lib/binHistory.ts`: a history entry becomes `BoardState | null`, where `null` is
  the discarded (empty) board; `recordDiscard(h)` appends that entry.
- `ui/src/components/BinStep.svelte`: `newBin` records the discard (one entry) then discards
  through a new `discardBoard()` (delete the row, clear grid, placements, channels, mesh);
  Undo of a discard restores the board (the normal save path stores it again), Redo of it
  discards again; `recordBoardState()` tolerates a `null` current entry.
- Spec delta (ui): a new requirement `A discarded board can be undone` (the r62 requirement
  is left as it is).
- `docs/manual-testing.md` §7: note that a discard is undoable.

## Out of scope

- Restoring the deleted row under its old id (the row is re-created, a new id, same board).
- Undoing a tool's delete/trash (a different resource, its own change).
- The tool editor's history (already shipped).
