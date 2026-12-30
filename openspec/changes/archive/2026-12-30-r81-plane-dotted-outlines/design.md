# Design — r81-plane-dotted-outlines

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Pocket and channel outlines: 1 px, `stroke-dasharray: 1 3`, `stroke-linecap: round`, `vector-effect: non-scaling-stroke` | a solid 1 px line (still a line, the owner asked for dotted); a CSS `outline` (not SVG) | browser: computed `strokeDasharray` `1px, 3px`, `strokeWidth` `1px`, `vectorEffect` `non-scaling-stroke` |
| 2 | Muted colour: `rgba(59, 158, 206, 0.55)` for the pocket, `rgba(245, 158, 11, 0.55)` for the channel | full-strength accent (what the owner called too prominent) | browser: computed stroke colour; screenshot |
| 3 | Fills drop 0.22 -> 0.16 | leaving them (the outline would still sit on a loud fill) | screenshot |
| 4 | Dragging still reads: `.pocket.dragging` fill 0.30, `.channel-rect.dragging` fill 0.30 and a solid outline | dotted while dragging (no feedback) | browser: class swap on drag; CSS rule |
| 5 | Handles keep 1.5 px solid rings; keep-out keeps 1 px dashed | changing everything (the owner named the element outline) | screenshot |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser at 1920 x 1080 | pocket stroke `rgb(59, 158, 206)`, `1.5px`, solid; fill 0.22; channel `rgb(245, 158, 11)` `1.5px` dashed 4/3 |
| After | browser | see tasks.md |
