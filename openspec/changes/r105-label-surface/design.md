# Design — r105-label-surface

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Surface = lip top when a lip is on (wall top + LIP_D0..D2 = 4.4 mm) | wall_top_z always | raised on a lipped bin adds 0 before, area × depth after |
| 2 | Surface = tray floor (`label_top_z − cutout_depth`, floored at base height) when the anchor is inside the interior rect | the rim only | live: 6 mm "WERA" at the bin centre, depth 0.8 -> −36.43 mm³ |
| 3 | 0.05 mm overlap, extrude depth + 0.05, visible = depth | the 0.6 sink left in `label_at` (raised ratio 0.40 at every y) | geom: raised delta = area × depth on both a plain and a lipped bin |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | live | lipped raised +0.0000; plain raised 0.40 × expected |
| After | live | lipped raised +2.669, floor engraved −36.43; plain raised +2.542, engraved −2.415 |
