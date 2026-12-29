# r66-plane-cursors: the layout plane's cursor names the action under the pointer

## Why

r46 gave the trace editor a cursor rule (`editCursor` in `edit.ts`): `grab` over a vertex,
`copy` over an insert spot, `grabbing` mid-drag, `pointer` for remove, `default` elsewhere,
always from the same hit test a press uses, and cleared on `pointerleave`. The bin layout
plane never got its half (r46: "The bin layout plane's grips (its own cursors, a later
change)"; D34 lists it). Today `LayoutPlane.svelte` hardcodes three CSS cursors (`.pocket`
`grab`, `.rotate-handle`/`.remove-handle` `pointer`) with no rule, no tests, and no check
that a press would actually do something: while the bin is generating (`busy`) a press is
ignored, yet the cursor still promises `grab` or `pointer`.

## What Changes

- `ui/src/lib/layout.ts`: `PlaneTarget` (`'pocket' | 'rotate' | 'remove' | null`) and
  `planeCursor(target, dragging, busy)` — the one rule for the plane's cursor.
- `ui/src/components/LayoutPlane.svelte`: a `hover` state set on the svg's `pointermove`
  from `event.target` (the same element test the press uses), cleared on `pointerleave`; the
  svg's `cursor` is the derived rule; the three ad-hoc CSS cursor declarations are removed so
  there is one source.
- `ui/src/lib/layout.test.ts`: red-first tests for `planeCursor`.
- Spec delta (ui): a new requirement `The layout plane's cursor names the action under the
  pointer` with four scenarios.

## Out of scope

- A custom cursor image; standard CSS cursors only (same as r46).
- Rotating the plane's view or zooming it (no such feature).
- Channel drag handles on the plane (channels cannot be dragged yet — D34).
