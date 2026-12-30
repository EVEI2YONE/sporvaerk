# r99-align-and-constrain-keys: Shift constrains, Ctrl aligns

## Why

Two tools with handles at their ends could not be lined up: the drag moved freely in both axes
and nothing on the board offered a line to snap to. The owner asked for the modifier keys a
2D drawing app uses: Shift constrains, Ctrl aligns with other notable things (a handle, an
edge, a centre), for dragging and for turning.

## What Changes

- `ui/src/lib/layout.ts`: `alignLines`, `alignSnap`, `snapAngleTo`, `placedPoint`.
- `LayoutPlane.svelte`: Shift locks a drag to the dominant axis; Ctrl snaps the drag to the
  nearest notable line within 3 mm and draws the guide; Shift snaps a turn to 15 degree steps
  and Ctrl to another tool's angle or a quarter turn. `handlesIn` prop carries the finger hole
  centres.
- Specs: ADDED ui requirement.

## Out of scope

- Alt to duplicate, Alt for scaling.
- Aligning the channels themselves (only the dragged tool snaps).
