# r92-plane-draws-cut-ring: the plane draws the pocket the cut makes

## Why

The 2D plane drew a placed tool's traced outline, while the geometry cuts the outline grown by
the fit clearance. On the Wera 26 RA-R in a 2 x 6 bin at clearance 5 the 7.1 mm neck is cut
17.1 mm wide — the plane showed a thin neck and the 3D showed a thick one. A channel's centre
was likewise drawn where the user left it while the cut clamps it into the wall keep-out.

## What Changes

- `sporvaerk-geom`: `pocket_rings(p, spec)` — the pocket cross-section as the cut makes it
  (grown, clipped to the interior) in the layout frame.
- `sporvaerk-api`: `POST /api/bins/layout?rings=1` answers JSON (grid, interior, resolved
  placements, one ring per placement, clamped channels) instead of the STL.
- `ui`: `layoutRings()`; `ringAt(ring, from, to)` moves a ring to the preview placement;
  `BinStep` fetches the rings alongside the STL and adopts the clamped channels; `LayoutPlane`
  draws the API's ring instead of `placedPoints(outline)`.
- Specs: ADDED `geometry` "A layout answer can report the rings it cut"; MODIFIED `ui` "The
  plane draws the ring the cut makes".
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- The top chamfer: the plane draws the pocket at its cut size, not the 2 mm rim flare.
- Finger holes keep their `cutFootprint` drawing (they are cut at their own size).
