# r94-board-add-buttons-traces: the Board group's add buttons carry the trace

## Why

The Tools list now draws each tool's trace (r93), but the Board group's add buttons are still
text only — `+ Bahco Snipe Nose Plier`, `+ tool 5` — so the same tool is a picture in one
group and a name in the next.

## What Changes

- `ui/src/components/BinStep.svelte`: each `+ <name>` add button draws `ToolThumb` (20 px,
  stroke 1 px) before the name; `.btn-row button` is inline-flex so the trace sits on the
  text's centre line.
- Specs: MODIFIED `ui` "Each tool in the drawer's Tools group carries its trace" (the Board
  group's add buttons draw the same trace).
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- The placed-tool rows and the other buttons in the row (Fit grid, New bin, Undo, Redo).
