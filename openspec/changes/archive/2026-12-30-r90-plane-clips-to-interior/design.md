# Design — r90-plane-clips-to-interior

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The API reports the interior rect (`x-sporvaerk-interior-mm`); the plane draws the keep-out from it and clips to it | keeping `interiorBounds(grid, inset)` in the UI (0.25 mm off the cut on every side) | geom: 2x1 at margin 5 -> `5.2500:5.2500:78.7500:36.7500`; api: header equals it; browser: keep-out x 5.25, y 5.25, 73.5 x 199.5 |
| 2 | The layout route pulls placements to the same rect the header reports | pulling to `grid * 42` (0.25 mm looser than the clip) | api: placement at x 2 answers x 26.2500 (5.25 + 21), margin 0 answers 22.8500 |
| 3 | Clip with Sutherland–Hodgman against the four edges (a convex clip region keeps any ring's shape, including concave ones) | a polygon boolean library (a dependency for one rect) | ui: concave L keeps its notch (234 mm2); a 60-point star stays inside |
| 4 | A channel is drawn as its footprint ring (circle sampled at 64 points; rounded rectangle with the geometry's corner rule: square 0, stadium half the short side, rounded square 20 % clamped to half) | the bounding rectangle (over-draws a stadium by ~7 %) | browser: 40 x 12 stadium draws a 66-point ring of 448.87 mm2 vs 449.10 analytic |
| 5 | The parity fixture is pinned in both suites: a 76 x 30 pocket in a 2 x 1 bin at margin 5 -> 2205 mm2 | a single-language test (the two sides could drift apart) | geom test: the bin loses 73.5 * 30 * 20 mm3; vitest: clipToInterior area is 2205 |
| 6 | The clip lives in `clipToInterior` and is applied where the rings are built (`items`, `shownChannels`), so a new element kind gets it by going through the same helper | clipping in the draw markup (easy to forget for a new element) | ui: pocket and channel rings both pass through clipToInterior; the tests name both |

## Known discrepancy (measured)

The plane draws the tool's outline; the geometry cuts outline + fit clearance. On the Wera bin
(clearance 1 mm, margin 5): drawn ring 4591.67 mm2, cut 5017.13 mm2 (from the volume difference
475525.1431 - 375182.4906 mm3 over 20 mm) — the difference is the 1 mm halo. To close it the
plane must draw the grown ring: either the API sends the ring it cut, or the UI offsets the
outline by the clearance (a rule that lives in the backend today).

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | keep-out 5, 5, 74 x 200 (derived); pocket drawn at its full 201.8 mm; channel drawn as a rect |
| After | see tasks.md | |
