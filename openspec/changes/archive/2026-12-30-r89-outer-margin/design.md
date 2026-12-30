# Design — r89-outer-margin

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The margin is a **bin** option (`margin_mm`), not a UI-only clamp: the API and the geometry take it, so nothing can bypass the limit | clamping only in the plane (the API would still cut into the wall band) | API: layout with margin 12 and a placement at x = 2 answers x = 33.1814; the inset header reads 12.0000 |
| 2 | The effective inset is `max(wall/lip rule, margin)`: the structural wall is the floor, the margin can only widen the keep-out | margin replaces the wall rule (a 1 mm margin would cut into the 1.6 mm wall) | core: `interior_inset(1.6, true, 1.0) == 2.6`; `interior_inset(1.6, false, 8.0) == 8.0` |
| 3 | `BinSpec.margin_mm` defaults to **0** (the wall/lip rule alone) and the bin **routes** default to 5 mm | making the geometry default 5 (it would change every `BinSpec::default()` test and every raw `/api/bins/generate` caller) | geom tests unchanged; `a_bin_answer_reports_the_inset_its_cut_kept` shows 5.0000 by default and 2.6000/1.6000 with `margin_mm: 0` |
| 4 | The layout route **pulls** a placed pocket into the interior (and centres a pocket larger than it) instead of refusing it; the pulled centres come back in `x-sporvaerk-placements` and the UI adopts them | 409 on a placement outside the keep-out (a margin slider would make the board unusable); clipping only (the tool would silently lose its outline) | API: placement at x = 2 with the default margin answers `5:26.1814:105.0000:0`; the answer is watertight |
| 5 | The slider rebuilds the board with a 300 ms trailing debounce, and clamps placements and channels locally at once with the larger of the answered inset and the new margin | rebuilding on every tick (a full STL per step); waiting for Generate (a limit that only applies later) | browser: setting 12 fires one `/api/bins/layout` and a `PUT /api/bins/4`; the keep-out rect reads x 12, y 12, 60 × 186 |
| 6 | The drawn keep-out is `max(answered inset, slider value)`: raising the margin moves the line at once, lowering it follows the API's answer | deriving the wall/lip floor in the UI (a bin rule in TypeScript) | browser: 5 → 12 shows 12 at once; 12 → 5 shows 5 after the answer (5.0000) |
| 7 | A stored bin keeps the margin in `bins.margin_mm` (migration default 5) | a settings blob | store test: 8 → 3 → read back; a row written before the column reads 5 |
| 8 | The margin names "Outer margin" in the Dimensions group, summary `4 u · margin 5 mm · 2×5 · 84 × 210 mm` | putting it in Cutout (it is a wall limit, not a cut parameter) | browser: the Dimensions summary reads that string and the slider carries a `?` tip |

## Known consequence

The owner's Wera bin is 2 × 5 (84 × 210 mm) for a 201.8 mm tool whose pocket needs 203.8 mm
with clearance. At the 5 mm default margin the interior is 200 mm, so the pocket is cut 2 mm
short at each end. Fit grid (auto_size with the margin) sizes it 2 × 6; a smaller margin also
restores the full pocket. The geometry clips at the keep-out, so nothing is cut into the wall
band; the 2D plane still draws the pocket at its full size.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | no margin control; keep-out at the lip's 2.6 mm (2×5 bin: 78.3 × 204.3) |
| After | see tasks.md | |
