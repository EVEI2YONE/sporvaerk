# r80-plane-thin-strokes: the plane's outlines keep one screen width

## Why

The 2D plane drew its strokes in millimetres, so they grew with the pane: the pocket outline
was 0.6 mm, 2.43 px at 1920 wide and about 5 px on a wider monitor — far thicker than the
Python app's ~1.5 px outline. The owner asked for the legacy look.

## What Changes

- `ui/src/components/LayoutPlane.svelte`: every stroke on the plane uses
  `vector-effect: non-scaling-stroke` and a pixel width — pocket and channel outlines
  1.5 px, the keep-out, floor and grid lines 1 px, the handle strokes 1.5 px, the dashes
  4/3 px.
- Specs: ADDED `ui` "The plane's strokes keep one screen width".
- Docs: `docs/manual-testing.md` §4.

## Out of scope

- The 3D view and the trace step's overlay strokes.
- Handle radii (they still scale with the pane).
