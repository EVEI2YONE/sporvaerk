# Design — r95-constant-width-chamfer

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The bevel is the cross-section offset at each depth, built as a stack of slabs of height ≤ 0.1 mm | the affine scale (a 2 mm bevel 0.01 mm wide on the plier's sides); a true loft (vertex correspondence between rings of different counts) | plier STL: bevel width per vertex min 1.9, mean 1.99 (was 0.01 / 1.05); bevel area 841 mm2 (was 380.6) vs 876 perimeter × 2 |
| 2 | Each slab takes the offset at its bottom (the narrower one), so the bevel never cuts wider than 45° | the midpoint offset (the floor would be 0.05 mm wider than the pocket) | floor slice area = the outline exactly (800 mm2 on the L test) |
| 3 | `bevel()` shared by pockets (`pocket_chamfer`) and cuts (`cut_chamfer`) | fixing only the pocket | the cut chamfer test still passes; both go through one function |
| 4 | The stair is 0.1 mm (`BEVEL_STEP_MM`) | 0.25 mm (visible on a 45° wall); 0.05 mm (twice the union cost) | build 34 ms → 145 ms per layout with a 2 mm chamfer |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | STL of the plier at chamfer 2 | bevel 0.01–2.47 mm (mean 1.05); area 380.6 mm2 |
| After | see tasks.md | |
