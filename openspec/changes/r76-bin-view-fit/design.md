# Design — r76-bin-view-fit

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The pane's child sits in an absolutely positioned `.fill` grid, so the pane's height is the layout's (drawer height), not its content's | giving the SVG a fixed pixel height (breaks other bins and viewports); `height: 100%` on the pane (percentages against an auto grid row stay indefinite) | browser: at 1920 × 1080 the document is no taller than the viewport and the panes end above the fold |
| 2 | The 2D plane keeps `preserveAspectRatio="xMidYMid meet"` and scales to its pane; pointer mapping stays `getScreenCTM()` (it already carries the letterbox) | sizing the plane by the bin's aspect (the bug); `preserveAspectRatio="none"` (distorts the bin) | browser: the SVG rect is the pane height, and a 2 × 4 bin is fully drawn |
| 3 | The pane keeps `min-height: 460px` as the floor for a short viewport | removing the floor (panes collapse in a short window) | layout row = max(drawer, workspace); panes fill it |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser at 1920 × 1080 | page 1447 px; split 1358 px; pane 1358 px |
| After | browser at 1920 × 1080 | see tasks.md |
