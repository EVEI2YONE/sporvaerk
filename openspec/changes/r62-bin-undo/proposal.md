# r62-bin-undo: undo and redo in the bin editor

## Why

The tool editor (trace step) has undo/redo over its ring (`lib/history.ts`, `Ctrl+Z` /
`Ctrl+Shift+Z`). The bin editor has none: a stray drag, a remove, an added channel or a fit
can only be repaired by hand. The legacy app shipped M24 with exactly this (snapshot history,
50 entries, one entry per drag, Undo/Redo beside the strip, Ctrl+Z / Ctrl+Shift+Z outside
text fields); the Rust rebuild never carried it over.

## What Changes

- `ui/src/lib/binHistory.ts` — the bin board as an undoable snapshot: `BoardState` (grid,
  placements, channels, options) taken from the same `BoardSnapshot`; `startBoardHistory`,
  `recordBoard`, `undoBoard`, `redoBoard`, `canUndoBoard`, `canRedoBoard` over the existing
  `lib/history.ts` (50 entries, a new edit drops the redo tail).
- `ui/src/components/BinStep.svelte` — a history over the board: every committed change
  (place, add, remove, fit, a channel change, an option change) records one snapshot; undo
  and redo restore the state and re-post the board; Undo / Redo buttons beside the board bar
  (disabled at the stack ends) and `Ctrl+Z` / `Ctrl+Shift+Z` / `Ctrl+Y` outside text fields.
  Loading a stored bin starts a fresh history at the loaded state.
- Spec delta (ui): a new requirement `The bin editor undoes and redoes board changes`.
- Docs: `docs/manual-testing.md` names the shortcuts.

## Out of scope

- Undoing a *stored* delete (newBin deletes the row; undo restores the board in the view and
  re-creates the row through the normal save).
- Per-axis option history inside the drawer's fields before their change commits.
- The trace step's ring history (already shipped, untouched).
