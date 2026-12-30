# Design — r96-tool-margin

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The footprint is the pocket grown by `padding / 2` (miter joins, the clearance offset's join) | a bounding box per tool (a long thin plier blocks a huge rectangle); the pocket grown by the full padding (twice the gap the owner asked for) | geom: two 40 x 20 pockets 10 mm apart at padding 5 settle 5 mm apart |
| 2 | Two tools share the band: the gap between pockets is the padding | 2 x padding | the gap measured after the shift is 5.00 mm |
| 3 | The earlier placement is the anchor and the later one gives way | half each (three heavily overlapping pockets oscillated and never settled in 64 passes) | three-pocket test settles; a tool dropped onto another is the one that moves |
| 4 | Separation along the line of centres, the smallest such move by bisection (28 steps) | a bounding-box push (over-separates long thin tools) | the gap after separation is the padding to within 0.05 mm |
| 5 | A layout that cannot settle answers 409 | silently clamping (two tools would overlap again) | api: two 40 x 20 tools in a 1 x 1 bin at padding 5 -> 409 |
| 6 | The plane draws the band from the API's ring and refuses a preview whose band overlaps another's | re-deriving the band in the UI | browser: margin-5 (138 pts) and margin-4 (78 pts) drawn; a drag toward the Wera stays put |
| 7 | `ringsOverlap` = edge crossing or containment, touching counts | bounding-box overlap | vitest: 5 mm gap -> false; touching -> true; inside -> true |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | api, two tools on top of each other | 200 with the pockets cut overlapping (no margin rule on the board) |
| After | see tasks.md | |
