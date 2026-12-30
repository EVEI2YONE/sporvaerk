# r79-bin-plane-pill: the plane's tools move into a pill at the top of the 2D view

## Why

The Board group in the drawer holds the 2D plane's own controls — the Snap step and the
channel button — away from the plane they act on. The Python app put Select, Channel, Snap,
Recenter and the keyboard list in a pill centred at the top of the plane. The owner asked for
that pill here, built from generic pieces that another view can reuse and restyle.

## What Changes

- `ui/src/components/Pill.svelte`, `PillButton.svelte`, `PillField.svelte`, `Kbd.svelte`
  (new): generic pill parts — no bin state, app.css tokens only, a `class` prop for
  restyling.
- `ui/src/components/BinPlanePill.svelte` (new): the pill for the 2D plane — Select (V, the
  plane's one mode), Channel (C, adds a scoop at the bin centre), Snap (G, Off/1/5 mm),
  Recenter (fits the grid to the placed tools) and the keyboard list (?).
- `ui/src/lib/binShortcuts.ts` (new): the plane's key table (V, C, G, ?) driving the key
  handler, the button hints and the list.
- `ui/src/components/Icon.svelte`: `channel`, `maximize` and `keyboard` icons.
- `ui/src/components/BinStep.svelte`: the pill renders in the 2D pane; the drawer's Board
  group loses the Snap select and **+ Add channel** (its rows, Clear channels, Fit grid, New
  bin and Undo/Redo stay); the plane keys are handled.
- Specs: MODIFIED `ui` "A dropped tool snaps to the chosen step" and "A bin's finger
  channels are edited in the Board group"; ADDED `ui` "A pill at the top of the 2D plane
  holds its tools".
- Docs: `docs/manual-testing.md` §4.

## Out of scope

- Text labels and a zoomable plane (not in the app).
- Restyling the trace step's editor dock with the new parts.
