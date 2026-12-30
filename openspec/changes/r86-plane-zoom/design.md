# Design — r86-plane-zoom

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Reuse `zoom.ts` (`zoomAbout`, `panBy`, `zoomTo`, `clampPan`) with the plane's base viewBox as the wrap, measured in millimetres | a second zoom module (two rules for one gesture); CSS-transform stage like the photo (the plane's pointer mapping already goes through `getScreenCTM`, a changed viewBox keeps it exact) | `planeViewBox` tests: identity is the base box; 2x about (42, 105) mm keeps that point at the same fraction; a huge pan clamps to the base box |
| 2 | Zoom changes the SVG `viewBox`; `toMm` still reads `getScreenCTM()` | a `transform` on a `<g>` (pocket drag maths would need the inverse) | browser: a pocket dragged at 200% lands under the pointer |
| 3 | Range 50% to 2000% and the 1.15 button step, as the trace editor | a fixed set of zoom levels (the trace's wheel is continuous) | browser: readout 100% -> 115% on +, 87% on −, Fit -> 100% |
| 4 | Handles, grips and the turn readout scale by `1 / zoom` so they stay one screen size (strokes are already non-scaling) | letting them grow in millimetres (a 2.8 mm handle is ~40 px at 400%) | browser: the rotate handle's screen radius is the same at 100% and 400% |
| 5 | Pan starts only on the floor (`closest('[data-plane-role]')` is null) so pockets, channels and handles keep their own presses | pan on any background press (a missed pocket drag would pan instead) | browser: a pocket drag at a zoom moves the placement, not the view |
| 6 | A new grid resets the zoom to fit | keeping the zoom (the box changed under it) | browser: changing the grid shows 100% |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red | `pnpm test -- planeViewBox` | see tasks.md |
| After | see tasks.md | |
