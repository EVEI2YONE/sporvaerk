# r96-tool-margin: the padding bounds every tool and cannot be crossed

## Why

The outer margin is enforced (r89): nothing is cut inside the wall keep-out. The padding —
the rib between pockets — was only used for the grid fit, the channel keep-out and the nest
packer; on the board a tool could be dragged straight onto another one and the pockets were
cut overlapping. The owner asked for a bounding around every tool like the outer margin:
two tools with a 5 mm margin share the band (the gap is the margin, not twice it) but may not
overlap, and a tool may not touch anything else.

## What Changes

- `sporvaerk-geom`: `margin::margin_footprint` (the pocket grown by padding / 2, miter joins),
  `margin_ring`, `tool_margin_shifts` — shifts that keep every footprint inside the interior
  and clear of every other, or None when they cannot be settled.
- `sporvaerk-api`: the layout route applies the shifts in the named-grid and fit branches,
  answers 409 when the tools cannot keep the margin, and the `?rings=1` answer carries each
  pocket's `margin` ring.
- `ui`: `ringsOverlap`, `pointInRing`, `translateRing`; the plane draws the margin band and a
  drag stops at another tool's band.
- Specs: ADDED geometry, backend and ui requirements for the tool margin.

## Out of scope

- A channel's band against a tool (channels already keep `inset + clearance + padding` from
  the wall).
- The stored bins of a layout that no longer fits keep their rows; the layout route answers
  409 until the tools are moved.
