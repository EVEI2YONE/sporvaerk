# Tasks — r63-finger-hole-shape-and-depth

- [x] 1.1 Red (ui): `ui/src/lib/holeShape.test.ts` — `HOLE_SHAPES` (the seven names), `cutWithShape` (stadium → circle keeps radius 6 and clears sides, keeps corner_radius = radius; circle → stadium sets width = height = 2r; square corner_radius 0; depth override kept).
  prove: `pnpm test -- holeShape` → `Test Files 1 failed | 19 passed (20)`, `Tests 5 failed | 223 passed (228)`.
- [x] 1.2 `ui/src/lib/holeShape.ts` — `HoleShape`, `HOLE_SHAPES`, `cutWithShape`.
  prove: `pnpm test` → `Test Files 20 passed (20)`, `Tests 228 passed (228)`.
- [x] 1.3 Red (api): `a_non_positive_hole_depth_is_refused` and `a_hole_depth_override_round_trips_and_cuts_at_that_depth`.
  prove: `cargo test -p sporvaerk-api a_non_positive_hole_depth_is_refused` → FAILED, depth 0 answered 200.
- [x] 1.4 API: `set_finger_holes` refuses `depth_override <= 0` or non-finite with 409.
  prove: `cargo test -p sporvaerk-api hole_depth` → 2 passed (56 filtered out).
- [x] 1.5 UI: `BinStep.svelte` hole row shape `<select data-testid="hole-shape-select">` + depth field `data-testid="hole-depth"`; both post through `saveHoles` and rebuild the bin.
  prove: `pnpm check` 0/0; browser proof below.
- [x] 1.6 Change `r63-finger-hole-shape-and-depth`: geometry + ui deltas, validate `--strict`, docs §7, `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (ui) | `pnpm test -- holeShape` | 5 failed / 223 passed; `cutWithShape is not a function` |
| Red (api) | `cargo test -p sporvaerk-api a_non_positive_hole_depth_is_refused` | FAILED: depth 0 answered 200 |
| UI suite | `pnpm test`, `pnpm check` | 20 files / 228 passed; 0 errors 0 warnings |
| API suite | `cargo test -p sporvaerk-api hole_depth` | 2 passed |
| Browser proof (shape) | dev build, Wera bin 2×5, Tool group | notch: `74,553,049.4 mm³`, select `stadium` of 7 options, width 44 height 26, depth empty; → `circle`: `74,554,608.3 mm³`, radius 22, width/height fields gone |
| Browser proof (depth) | depth field → 10 | `74,556,844.5 mm³`, depth `10`, no error (shallower override removes less) |
| Restore | remove the hole | back to `74,557,678.9 mm³`, 0 rows |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r63-finger-hole-shape-and-depth --yes` | archived as `2026-12-29-r63-finger-hole-shape-and-depth`; +0 added, ~2 modified |
