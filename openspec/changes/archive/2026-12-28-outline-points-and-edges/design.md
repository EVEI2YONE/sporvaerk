# Design — outline-points-and-edges

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The trace gets its own rule, `core::smooth::editable_ring`; `smooth_ring` stays the pocket's rule | Changing `smooth_ring` (alters every stored `smoothed: true` tool's pocket and the 16-point geometry oracle) | `cargo test -p sporvaerk-geom` passes with no edit to `geom` |
| 2 | Tolerance `0.2 + level * 0.4` mm, so 0.4 mm at the default level | The pocket's 0.9 mm (flattens the handle); 0.3 mm or less at the default (follows the mask's own 0.29 mm steps) | Knife, mean distance from the mask edge: 0.221 mm before, 0.101 mm after; largest 0.84 before, 0.38 after |
| 3 | Neighbours at least 1 mm apart, dropping whichever vertex of the closest pair changes the line less | 2 mm (largest deviation on the knife grows from 0.38 to 0.88 mm); no minimum (0.51 mm gaps at tolerance 0.3) | Five A4 photos: no gap under 1 mm at any level |
| 4 | Edges longer than 15 mm are split evenly on the chord | 20 mm (42 points instead of 50 on the knife, fewer grips on the handle); snapping to raw mask points (not mirror-exact, adds the mask's steps) | Knife's longest edge: 88.3 mm before, 14.8 mm after |
| 5 | With symmetry on, the averaged half is reduced before it is mirrored; the second enforcement pass goes | Reducing the whole ring (breaks the mirror); a second pass (`NoAxis`: the enforced ring already ends on the axis) | Self-mirror IoU 1.00000 on five photos |
| 6 | `ui/src/lib/binSolid.ts` builds the solid and its `EdgesGeometry` as one value | `{#key geometry}` around `<Edges>` (depends on effect order); `<T.EdgesGeometry args>` (threlte 8.7 frees replaced objects only at unmount) | `binSolid.test.ts`: edge bounds equal solid bounds for a 3×6 and then a 6×3 box |

Cause of the stale lines: `<Edges>` in `@threlte/extras` 9.25.1 computes its geometry in a
`$derived` that reads `parent.current.geometry`. `parent` is reactive; `geometry` is a plain three.js
property, so replacing it on the same mesh never re-runs the `$derived`.

| Photo, level 0.5 | Points | Smallest gap | Gaps < 1 mm | Longest edge | Largest / mean deviation |
| --- | --- | --- | --- | --- | --- |
| Knife | 42 → 50 | 0.17 → 1.17 | 23 → 0 | 88.3 → 14.8 | 0.84 / 0.221 → 0.38 / 0.101 |
| Pliers | 145 → 107 | 0.24 → 1.08 | 76 → 0 | 42.8 → 14.8 | 0.87 / 0.217 → 0.54 / 0.103 |
| Side cutters | 146 → 92 | 0.22 → 1.00 | 82 → 0 | 38.7 → 14.1 | 0.90 / 0.179 → 0.54 / 0.099 |
| Screwdriver | 80 → 65 | 0.31 → 1.00 | 44 → 0 | 48.9 → 13.8 | 0.98 / 0.191 → 0.88 / 0.106 |
| Small screwdriver | 37 → 35 | 0.21 → 1.20 | 24 → 0 | 60.6 → 13.0 | 0.77 / 0.256 → 0.39 / 0.079 |

Lengths in mm, `birefnet-v2`, measured 2026-12-28 with a prototype of this design.
