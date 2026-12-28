# outline-points-and-edges

## Why

A new trace is awkward to correct by hand. On the owner's knife photo the default outline has 42
points: 23 gaps under 1 mm at the bends, and one bare 88 mm edge along the handle. The trace
reuses the pocket's corner-rounding rule, which spends its points on corners and leaves long sides
empty.

In the 3D view the dark edge lines keep the shape of the first bin drawn. After a quarter turn the
lines of a 3×6 bin lie across a 6×3 bin.

## What Changes

- A traced ring is reduced for editing: Douglas-Peucker at `0.2 + level * 0.4` mm, neighbours at
  least 1 mm apart, no edge longer than 15 mm. The trace, the smoothing slider and Enforce
  symmetry all use it.
- The 3D view derives its edge lines from the solid it shows, replaces and frees both together,
  and ignores an STL load that finishes after a newer one was requested.

## Out of scope

- The pocket's own smoothing rule (`smooth_ring`, `smooth_epsilon`) for tools with `smoothed: true`.
- Stored outlines: they change only when traced or re-smoothed again.
- The board's rotate and remove handles; keeping hand edits across a re-trace.
