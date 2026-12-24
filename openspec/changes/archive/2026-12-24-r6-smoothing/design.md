# Design — r6-smoothing

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Smoothing lives in `sporvaerk-geom::smooth`, and the clearance is applied **after** it (the legacy "smooth or simplify first, clearance last") | smoothing the already-grown pocket (the clearance would then be cut by the reduction) | the smoothed pocket area 920.9128 mm² grown by 1 mm still bounds the bin at 76515.085452 mm³ |
| 2 | The ring reduction closes the ring by repeating index 0 and runs Douglas-Peucker from there | shapely's `preserve_topology=True` (a split at the two farthest points; on the Chaikin ring it selected a different 16 points, 0.18 mm off) | the produced ring is the legacy 16 points as a set (both directions within 1e-3) |
| 3 | The smoothing tolerance is `0.3 + level * 1.2` mm, absolute — never scaled by the outline's size | a relative tolerance (trace noise is a camera property) | `smooth_epsilon(0.5) == 0.9`, clamped to `[0.3, 1.5]` |
| 4 | `smoothed` defaults to **true** with level 0.5, the legacy behaviour; the flags are stored (migration 3) so a caller can keep the traced vertices | always smoothing (an outline that is already clean gets rounded corners it did not have) | `the_smoothing_flag_changes_the_generated_bin`: sharp 76453.3414, smoothed 76515.0854... (strictly larger bin = the pocket cut less material) |
| 5 | Shapely's `simplify` skips rings of 8 points or fewer; the port keeps that shortcut | simplifying everything (a 4-point rectangle would be reduced pointlessly) | `a_simple_rectangle_is_left_alone_by_simplify` |
| 6 | Support points are placed 2 mm in from each end of an edge longer than 4 mm, or at its midpoint when it is 2–4 mm | resampling the whole outline (samples straight interiors that need no corner influence) | `support_points_bound_the_corner_influence` (12 points on the rectangle; 8 on a 3 mm square; 4 on a 1 mm square) |

## Out of scope this change

Finger holes and interior rings of a smoothed tool (the legacy also smooths the interior
rings; the store has no rings yet), and the frontend preview's matching `smoothEpsilon`
(the UI is deferred).
