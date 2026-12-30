# r89-outer-margin: an outer margin slider that bounds every cut

## Why

The dotted rectangle on the 2D plane is the wall keep-out: the inset the API clips every cut
to. It was fixed by the wall/lip rule (1.6 mm, or the stacking lip's 2.6 mm reach) with no way
to widen it. The owner asked for it to be adjustable with a slider, defaulting to 5 mm, and for
everything that can be added or edited on the bin to respect it as an outer bound so nothing
reaches the bin walls.

## What Changes

- `sporvaerk-core`: `DEFAULT_MARGIN_MM = 5.0` and `interior_inset(wall, lip, margin_mm)` =
  `max(bin_interior_inset(wall, lip), margin_mm)`.
- `sporvaerk-geom`: `BinSpec.margin_mm` (default 0 = the wall/lip rule alone); `interior_rect`
  uses `interior_inset`, so every pocket, channel, finger hole and chamfer clip keeps the margin.
- `sporvaerk-api`: `margin_mm` on `LayoutRequest`, `NestRequest`, `BinForToolQuery` and
  `BinBody`, default 5 mm, 409 when negative or not finite; the layout route pulls each placed
  pocket's bounding box into the interior and reports the pulled centres; the inset header
  reports the effective inset.
- `sporvaerk-store`: `bins.margin_mm` (migration 13 → 14, default 5).
- `ui`: an **Outer margin** slider (1–20 mm, 0.5 mm steps, default 5) in the Dimensions group
  with a `?` tip; the plane's dotted interior draws at the margin; changing it pulls the placed
  tools and channels inside and rebuilds the bin; the margin is stored and restored with the bin.
- Specs: MODIFIED `geometry` "A bin answer reports the inset its cut kept"; ADDED `geometry`
  "A bin's outer margin is the keep-out every cut respects", `backend` "A bin's outer margin is
  a route option and a stored column", `ui` "A bin's outer margin is a slider that bounds the plane".

## Out of scope

- Clipping the drawn pocket outline on the 2D plane: a pocket larger than the interior is still
  drawn at its full size while the STL cuts it at the keep-out (Fit grid sizes the bin for it).
- A margin on the foam and tray generators (they are separate sheets).
