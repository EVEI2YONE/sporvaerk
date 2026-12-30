# r90-plane-clips-to-interior: the plane draws the ring the cut makes

## Why

The 2D plane drew a placed tool's full outline even when the geometry clipped the pocket at the
keep-out (the Wera bin at a 5 mm margin lost 2 mm at each end), and a channel was drawn as its
bounding rectangle whatever its shape. The keep-out rect was also derived in the UI
(`grid * 42 - inset`) while the geometry clips to `grid * 42 - 0.5 - inset` — 0.25 mm off on
every side.

## What Changes

- `sporvaerk-geom`: `interior_layout_rect(spec)` — the interior in the layout frame; the API
  reports it as `x-sporvaerk-interior-mm: minX:minY:maxX:maxY` on the layout, nest and
  single-tool answers and pulls placements to that same rect.
- `ui/src/lib/layout.ts`: `parseInterior`, `clipToInterior` (Sutherland–Hodgman), `polygonArea`.
- `ui/src/lib/holeShape.ts`: `cutCornerRadius`, `cutFootprint` (circle sampled for round
  shapes, the rounded rectangle of the extruded shapes, turned by the cut's rotation).
- `LayoutPlane.svelte`: the keep-out rect is the API's interior; every pocket ring and channel
  ring is clipped to it; a channel is drawn as a footprint path, not a rect.
- Specs: ADDED `geometry` "A bin answer reports the interior rect its cut kept" and `ui`
  "The plane draws the ring the cut makes".
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- The fit clearance halo: the plane draws the tool's outline, the geometry cuts outline +
  clearance (1 mm by default). Measured on the Wera bin: drawn 4591.67 mm2 vs cut 5017.13 mm2.
