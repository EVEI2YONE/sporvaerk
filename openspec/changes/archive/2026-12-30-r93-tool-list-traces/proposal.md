# r93-tool-list-traces: each tool's row carries its trace

## Why

The bin view's Tools list was text only — a name and a thickness — so tools could only be
told apart by reading. The home view already draws each tool's outline (`ToolThumb`); the
drawer's list should show the same trace.

## What Changes

- `ui/src/lib/outline.ts`: `outlineViewBox(points, padFraction = 0.1)` — the viewBox a trace is
  drawn in (bounding box plus a pad of the longer side's 10 %), extracted from `ToolThumb`.
- `ui/src/components/ToolThumb.svelte`: uses `outlineViewBox`; new `strokePx` prop pins the
  stroke to screen pixels (`vector-effect: non-scaling-stroke`) so a 200 mm outline in a 36 px
  box does not stroke at a third of a pixel.
- `ui/src/components/BinStep.svelte`: every Tools row draws `ToolThumb` in a 36 px square
  before the name; the name takes the free space, the thickness stays right-aligned.
- Specs: ADDED `ui` "Each tool in the drawer's Tools group carries its trace".
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- The home view's tool cards (unchanged; they keep the relative stroke).
- Colours: the trace uses the existing accent, not the reference screenshot's amber.
