# r81-plane-dotted-outlines: a placed element's outline is a thin dotted line

## Why

The owner finds the placed element's outline still too prominent: after r80 it is a solid
1.5 px bright cyan line (the channel a solid-looking 1.5 px dashed amber one) around a
22%-opacity fill. They asked for something much less noticeable: a thin dotted outline.

## What Changes

- `ui/src/components/LayoutPlane.svelte`: the pocket and channel outlines become 1 px dotted
  lines (1 px on, 3 px off, round caps) at 55% of their colour, and their fills drop from
  22% to 16%. Dragging still reads: the dragged element's fill brightens.
- Specs: MODIFIED `ui` "The plane's strokes keep one screen width" (outlines are 1 px, the
  dashes dotted 1/3); ADDED `ui` "A placed element's outline is a thin dotted line".
- Docs: `docs/manual-testing.md` §4.

## Out of scope

- The handles (turn / reset / remove) keep their 1.5 px rings.
- The keep-out, floor and grid lines.
