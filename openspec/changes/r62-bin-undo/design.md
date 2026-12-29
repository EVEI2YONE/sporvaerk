# Design — r62-bin-undo

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | A snapshot is the board state the component already has: `{ grid, placements, channels, height_units, cutout_depth, cutout_chamfer, magnets, stacking_lip, clearance }` — the same fields `BoardSnapshot` carries | a command log (inverse ops per action: more code, wrong for fit which re-centres) | vitest: record a placement move, undo → the previous placements, redo → the move again |
| 2 | Reuse `lib/history.ts` (50 entries, redo tail dropped) rather than a second stack | a fresh history module | vitest: after undo then a new record the redo tail is gone |
| 3 | A drag/nudge burst records ONE entry at the end (the existing 300 ms nudge coalescing + the drag's commit), never per pointermove | per-move entries (a drag would fill the 50 entries) | vitest: three nudges recorded as one entry |
| 4 | Undo/redo restore the state and call `request('keep')` so the mesh and the store follow | restoring local state only (the bin would still show the old mesh) | browser proof: undo changes `x-sporvaerk-volume-mm3` back |
| 5 | The keys fire only outside a text field (`input`, `textarea`, `select`), like the trace step's guard | always (Ctrl+Z inside a field would be stolen from the field) | browser proof / vitest of the guard |
| 6 | Loading a stored bin resets the history (`startBoardHistory`) and does not record | keeping history across bins (undo into another tool's board) | vitest: after reset `canUndoBoard` is false |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- binHistory` | see tasks |
