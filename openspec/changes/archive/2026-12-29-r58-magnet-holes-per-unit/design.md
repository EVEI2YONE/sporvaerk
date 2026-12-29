# Design — r58-magnet-holes-per-unit

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Drill the holes into the reused **base unit** (one 41.5×41.5 unit per full-cell size, cloned per cell) | cutting the holes into the composed deck before the wall (measured 55.13 ms — worse, a bigger boolean target); the current order (cut into the finished body: 47.70 ms) | release probe on a 3×5×4 magnets+lip bin: baseline 47.70 ms, deck-first 55.13 ms, unit-holes 37.63 ms; all three 17 004 tris and volume 713336.584824 (identical to 1e-6) |
| 2 | Only full cells get holes (cell width == `GF_GRID` within 1e-6), matching `magnet_cutter_composed`'s full-cell filter | drilling every cell (a partial cell's centre is not a full-cell centre; the global rule skips it) | oracle test on a fractional 2.5-wide grid: the drilled deck equals the plain deck minus the global cutter, volume to 1e-6 |
| 3 | `build_shell` applies the holes when `spec.magnets`; `build_bin` drops the magnet cutter from its batch | keeping the global cutter in `build_bin` and also drilling the unit (double cut — pointless boolean) | `a_dressed_bin_is_unchanged_by_composition` (17 004 tris, 713336.5848, watertight) and the oracle test |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Phase breakdown before | release probe | base_deck 4.64, union wall 7.26, lip 10.41, magnet cutter 4.20, difference(mags) 20.48, total 47.18 ms |
| Variants | release probe | baseline 47.70, deck-first 55.13, unit-holes 37.63 ms; same vol / same tris true for both 
| Geometric identity | symmetric-difference probe | old−new tris=0 vol=0.000000000, new−old tris=0; both 17004 tris, 713336.584824 mm³, area 81954.3627, watertight |
