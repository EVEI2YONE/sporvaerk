# Design — r68-notch-search

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | A notch is a **reflex run** of the closed ring (a concavity: the cross product at each vertex turns against the ring's signed area), not a depth measured from the bbox edge | inward-distance-from-edge (fired on the pliers' jaw taper at 40 mm); a profile local-max (the taper is monotone, not a max) | probe on the 3 real outlines: inward-depth rule found 4 "dips" on tool 4 (incl. 39.9 mm at the jaw tip), reflex-run rule with the constraints below finds none |
| 2 | The run must **open onto the long edge line**: both mouth endpoints (the vertices just before and after the run) within 1.5 mm of the edge (top for wide/square, left for tall) | any reflex run (tool 4's handle gap, mouth 41 mm at x≈-1, 19 mm from the edge, would place a notch in the middle of the handle) | probe: without the edge test tool 4's run {27..43} qualifies (sag 19.4); with it none does |
| 3 | Bounds: mouth ≤ 44 mm (the notch length), sagitta 5–26 mm (the notch thickness), deepest sagitta wins | any size (a wide concave handle side would qualify) | vitest: a 30 mm-deep bullet nose (sag 30) is refused; a 2 mm ripple (sag 2) is refused; dent sag 19 with mouth 41 qualifies |
| 4 | The notch centre is the **midpoint of the mouth chord** (not the run's deepest point) | the deepest vertex (not the visual centre of the notch) | vitest: a symmetric dent centred at 30% along the edge → `cut.centre` at that 30% |
| 5 | Orientation from the long edge as before: rotation 0 wide/square, 90 tall; notch size stays 44 × 26 | re-sizing the notch to the mouth (44 mm already spans a finger; variable size wobbles) | vitest: the dented wide outline → rotation 0, width 44, height 26; the dented tall → rotation 90 |
| 6 | No qualifying run → `notchAtLongEdge` midpoint (the add button never refuses an outline that has an edge); `[]` or 1 point → null | refusing on no dip (worse: the button does nothing on a plain tool) | vitest: a rectangle returns the midpoint; `[]` → null; the 3 real outlines → midpoint |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Probe, first rule | node on the 3 real outlines: inward-depth from edge | fails: 4 "dips" on tool 4 incl. the jaw tip |
| Probe, reflex run, no edge test | node: reflex runs with mouth/sagitta bounds | fails: tool 4's handle gap (sag 19.4) would place a notch off-edge |
| Probe, narrowed rule | node: reflex run + edge mouth + bounds | passes: 0 qualifying runs on all 3 real outlines; a synthetic dented outline qualifies |
| Red first | `pnpm test -- holes` | see tasks |
