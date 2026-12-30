# Design — r80-plane-thin-strokes

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | `vector-effect: non-scaling-stroke` with px widths on every plane stroke | smaller mm widths (still scale with the pane); a JS-measured scale (re-renders on resize) | browser: `getComputedStyle(pocket).vectorEffect` is `non-scaling-stroke` and its stroke-width is `1.5px` at 1920 and at 3440 wide while the CTM scale doubles |
| 2 | Pocket and channel outlines 1.5 px; keep-out, floor and grid lines 1 px; handle strokes 1.5 px (the legacy app's widths) | one width for all (the grid would shout) | screenshot |
| 3 | Dashes in pixels (4/3) with the non-scaling stroke | mm dashes (the rhythm would stretch with the pane) | browser: `strokeDasharray` reads `4px, 3px` on the channel |
| 4 | Handle radii stay in mm (the circles still scale with the pane) | fixing the radii too (out of the ask) | screenshot |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser at 1920 x 1080 | pocket stroke 0.6 mm = 2.43 px at 4.045 px/mm |
| After | browser | see tasks.md |
