# Design — r93-tool-list-traces

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Reuse `ToolThumb` rather than a new thumbnail component | a second thumbnail renderer in BinStep | browser: each row has `tool-thumb > svg > path` with the tool's outline path |
| 2 | Extract `outlineViewBox` into `outline.ts` so the fit rule is testable | leaving the box maths inside the component | vitest: 40 x 20 rect -> {x -24, y -14, w 48, h 28}; [] -> null; degenerate -> w, h > 0 |
| 3 | `strokePx` prop with `non-scaling-stroke` for thumbnails | scaling the stroke with the outline (first run: 0.42 px, invisible) | browser: stroke-width 1.1, vector-effect non-scaling-stroke, computed 1.1px |
| 4 | 36 px square, name `flex: 1`, thickness right | 28 px (first run: a tall thin trace read as a dash) | screenshot: rows 46 px tall; three traces recognisable as plier, screwdriver, T-handle |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | rows were name + thickness only, no thumbnail |
| After | see tasks.md | |
