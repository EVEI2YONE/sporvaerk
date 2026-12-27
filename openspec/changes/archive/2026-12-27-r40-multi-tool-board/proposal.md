# r40 — the board holds a list of tools

## Why

The 2D plane is a single placement: one tool, no way to add another, no way to take one off,
and the plane did not know the inset the API's cut kept (r39 reported it, nothing read it). The
API already takes a list, fits the grid to it when none is named (r38) and answers
`x-sporvaerk-placements` and `-inset-mm`. The UI now uses all of that.

## What Changes

- **Board state**: `BinStep` holds `placements: Placement[]`, `tools` comes from the app, and
  the board bar shows "N tools on the board", a `+ <name>` control for every stored tool not
  yet placed, and **Fit grid**. Each placed tool gets its own drag grip, quarter-turn handle
  and remove handle.
- **Pure transitions** in `ui/src/lib/layoutState.ts`: `upsertPlacement`, `removePlacement`,
  `seedPlacement`, `addPlacement`, `gridFor(mode, grid)` and `modeFor(prev, next)` — the
  fit-vs-keep rule is pinned by vitest, not buried in a component.
- **Fit vs keep**: add, remove and Fit grid omit `grid_x`/`grid_y` (the API sizes the grid to
  the placed pockets and centres the group); a drag names the current grid so only the dragged
  tool moves; a quarter turn fits, because a pocket turned 90° can be wider than the bin.
- **Adopt what the API answered**: after every answer the plane takes the placements from
  `x-sporvaerk-placements` and the grid from `x-sporvaerk-grid`, and clamps drags/turns with
  the inset from `x-sporvaerk-inset-mm`. A stale answer (request sequence number) is dropped.
- **Empty board**: never posts an empty list (the API refuses it); the placeholder returns.
- **`LayoutPlane`**: `insetMm` prop, the interior keep-out drawn dashed, a remove handle,
  `onremove`.
- **`layoutBin`** in the client takes `grid | null` and omits the fields when null; `App`
  passes `{tools}`.

## Out of scope (next)

- Snap-to-grid and arrow-key nudge in the plane.
- Persisting the layout (a reload re-seeds).
- An overlap rule — overlapping pockets union into one watertight cut, and the default
  add-to-the-right placement keeps them apart.
