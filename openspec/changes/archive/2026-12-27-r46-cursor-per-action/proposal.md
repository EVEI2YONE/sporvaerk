# r46 — the cursor says what a press will do

## Why

One press in the merged Edit mode means three different things — move a point, add a point,
pan the view — and the cursor was `grab` over the whole canvas, so nothing on screen said which
it would be. The user asked for the cursor to fit the action: a dragging hand over an existing
node, and a different cursor where a new node can be placed.

## What Changes

- A pure `editCursor(target, mode, dragging)` in `edit.ts`, reading the same `PressTarget` a
  press uses:
  - vertex → `grab` in Edit mode, `pointer` in Remove mode;
  - edge midpoint dot or the ring → `copy` (the add cursor);
  - empty canvas → `default` (the hand is reserved for a point, so hovering one is unambiguous);
  - during a drag → `grabbing`, wherever the pointer is.
- `TraceStep` runs the same hit test as the press (`pressTargetAt`) once per `pointermove`, holds
  the result in `hoverTarget`, and sets the wrap's `cursor` from it; `pointerleave` clears it so
  the cursor never sticks. The vertex circles use `cursor: inherit` so the wrap's cursor names
  the action for them too (the midpoint dots stay `pointer-events: none` and inherit the wrap's).

## Out of scope

- A custom cursor image; standard CSS cursors only.
- A hover ghost point on the edge — the green dots already mark the insert spots.
- The bin layout plane's grips (its own cursors, a later change).
