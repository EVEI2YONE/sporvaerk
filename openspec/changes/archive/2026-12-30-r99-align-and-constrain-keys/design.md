# Design — r99-align-and-constrain-keys

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Shift locks a drag to its dominant axis (the larger of dx, dy) | Shift snapping the position (Ctrl does that) | vitest + drag: Shift moves only in x or only in y |
| 2 | Ctrl snaps to the nearest notable line per axis within 3 mm and draws one guide per snapped axis | auto-snap without a key (Figma's smart guides) | alignSnap: y 97 -> 100 within 3, guide at 100; x 12 -> 40 beyond the window is not snapped |
| 3 | Notable lines: other tools' centre, pocket box edges and finger hole centres (handles), the channels' centres, the interior edges and centre | bounding boxes only (no handles, so the owner's case could not be met) | alignLines: x [0, 20, 40, 5] for a 40 x 20 box with a handle at 5 |
| 4 | Turning: Shift -> 15 degree steps; Ctrl -> another tool's angle or a quarter turn; free drag keeps `snapTurn` | Shift keeping the raw angle (the old behaviour) | snapAngleTo: 88 -> 90, 43 with 45 notable -> 45, 60 stays |
| 5 | The handles are mapped by `placedPoint`, the same transform as `placedPoints` | re-deriving the transform in the plane | placedPoint: (2,3) at (50,60) -> (47,58); (7,5) at 90 deg -> (50,62) |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | plane | no modifier did anything on a drag; Shift kept a turn raw |
| After | see tasks.md | |
