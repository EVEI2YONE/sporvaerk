# r39 — the plane clamps to the interior the API reports

## Why

The 2D plane clamps a placement so its outline stays inside the grid's board (42 mm cells), but
the generator clips every pocket to the **interior** — the grid shrunk by the wall/lip inset
(2.6 mm with the stacking lip, 1.6 mm without). A tool dragged to the board's edge is therefore
partly cut away, and the plane still draws it whole. The inset is a `sporvaerk-core` rule, so
the UI may not derive it: the API must report the number its cut used, and the plane clamps
with that.

## What Changes

- `POST /api/bins/layout` and `POST /api/tools/{id}/bin` report `x-sporvaerk-inset-mm`, the
  interior inset each answer actually used (`2.6000` with the stacking lip, `1.6000` without).
- `ui/src/lib/layout.ts` gains the interior keep-out: `interiorBounds(grid, insetMm)`;
  `clampPlacement`, `dragPlacement` and `turnPlacement` take an optional trailing `insetMm`
  (default 0 — the r37 board clamp, unchanged); `clampPlacements(placements, grid, outlines,
  insetMm)` clamps every placement one at a time and leaves one that fits identical.
- `parseInset` and `parsePlacements` read the API's `x-sporvaerk-inset-mm` and
  `x-sporvaerk-placements` headers; both return `null` for an empty or malformed header so a
  caller keeps what it has. `BinInfo` carries both headers.
- No component changes: wiring the plane to the inset and to multiple placements is r40.

## Out of scope (next step)

- `BinStep.svelte` / `LayoutPlane.svelte` wiring: `placements: Placement[]`, add/remove, drag and
  turn per tool, adopting the answered placements after a fit.
- A server-side refusal for a pocket outside the interior (the plane clamps to the reported
  inset, so the UI cannot reach it; curl still can).
