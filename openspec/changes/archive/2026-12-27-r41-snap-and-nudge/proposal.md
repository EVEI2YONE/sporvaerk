# r41 — snap on drop, arrow keys nudge the focused tool

## Why

The board can place, drag and turn tools, but nothing snaps a dropped tool to a tidy step (so
placements end at 4-decimal values the fit produced), and the keyboard cannot move a tool at
all — the trace editor nudges with arrows (r29), the bin plane does not. Both are small, pure
additions to the board's state module, wired into the plane with no server change.

## What Changes

- **Snap** (`snapValue`, `snapPlacement`, `snapAndClamp` in `layoutState.ts`): a **Snap** select
  in the board bar — Off (default), 1 mm, 5 mm. A drop snaps both axes to the step and *then*
  clamps to the inset keep-out (the clamp has the last word at the wall), so a snapped value
  at the boundary may land off the step. Placements adopted from `x-sporvaerk-placements` are
  never snapped — only user drops.
- **Nudge** (`nudgePlacement`): arrows move the focused placed tool 0.5 mm, 2 mm with Shift —
  the same steps the trace point editor uses (now shared constants `NUDGE_MM`/`NUDGE_MM_SHIFT`
  in `zoom.ts`), clamped to the keep-out in the y-down board frame. `startDrag` focuses the
  pocket so a drag-then-arrows works; the pocket's aria-label carries its centre in mm
  (`Move the placed tool at 63.0, 84.0 mm`) so the move is observable in the DOM.
  Arrows typed in an input (Height units, outline textarea) do nothing — the key handler is on
  the pocket, not the window, so the inputs keep their own arrows.
- **Coalescing**: a nudge burst posts once, 300 ms after the last key (`nudge` in `BinStep`);
  any other action (drag, turn, add, remove, fit) flushes the pending burst first and posts
  the board itself. A nudge is a `keep` request (the grid is named) — a `fit` would re-centre
  the group and the tool would jump.
- NUDGE_MM/NUDGE_MM_SHIFT move from inline literals in `TraceStep` into `zoom.ts` so one pair
  serves both editors.

## Out of scope

- Keyboard selection/Tab-cycling between placed tools (arrows act on the focused tool only).
- Snap on the drag preview (the preview tracks the cursor; the snap lands at the drop).
- Persisting the layout.
