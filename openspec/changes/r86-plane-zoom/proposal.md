# r86-plane-zoom: the 2D plane zooms and pans like the trace editor

## Why

The 2D layout plane was always drawn at fit: a long tool's pocket, its handles and the keep-out
line could not be inspected closely, and a big bin shrank them further. The owner asked for the
zoom the trace step already has.

## What Changes

- `ui/src/lib/layout.ts`: `PlaneBox` and `planeViewBox(zoom, box)` — the plane's viewBox for a
  `ZoomState` measured in millimetres over the base box (the trace editor's own `zoom.ts`
  maths, reused).
- `ui/src/components/LayoutPlane.svelte`: wheel zoom about the cursor, a drag on the floor
  pans, the − / % / + / Fit bar in the plane's corner, handles and grips kept at their screen
  size, and a new grid returning to fit.
- Specs: ADDED `ui` "The 2D plane zooms and pans".
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- The 3D view's own camera (it has Home/Top/Front/Right/Fit already).
- Keyboard zoom shortcuts.
