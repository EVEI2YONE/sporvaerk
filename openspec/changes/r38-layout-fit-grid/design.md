# Design — r38-layout-fit-grid

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | The grid is optional on the same route (`Option<f64>` for `grid_x`/`grid_y`), not a `fit` flag and not a second route | A `fit: bool` flag (a flag next to the numbers it governs can contradict them; "both or neither" needs no boolean); `POST /api/bins/fit` (a second round trip and a second handler for the same build) | api tests: two placements with no grid → 200, grid `3x1`; with `grid_x: 4, grid_y: 1` → `4x1`, placements unchanged; only `grid_x` → 409 |
| 2 | The fit rule is `core::auto_size(span_w, span_h, inset, 0.0, false)` over the built pockets' points, with `inset = bin_interior_inset(1.6, body.stacking_lip)` — the same call the nest route makes | Measuring the raw outline (misses smoothing and the fit clearance); a second inset constant | two 40 × 20 tools, clearance 1 → pockets 42 × 22 at centres 44 apart: span 86 × 22, need 91.7 × 27.7 → grid `3x1`; the nest scenario for the same two tools is also `3x1` |
| 3 | After a fit the group is centred in the fitted grid (the shift is applied to the placement centres, then the pockets are rebuilt) | Leaving the group at the caller's coordinates (it then hugs the top-left wall) | api test: a at 42, b at 86 (centre 64) in a 126 mm grid (centre 63) → resolved x 41 and 85 |
| 4 | Every answer carries `x-sporvaerk-placements: id:x:y:rot,…` — the resolved placements, identity when nothing moved | Relying on `-rotations` plus a duplicated shift in the UI (the UI would own the fit rule) | api test reads the header: two rows, ids in input order, x and y to 0.01 mm, rotation `0` |
| 5 | A fit that is larger than the generator supports is 409 with the nest route's wording | Clamping the grid silently | api test: placements 1090 mm apart → 409 |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Fit, override, refusals | `cargo test --locked -p sporvaerk-api` | 38 passed (34 before + 4 new: `a_fitted_grid_holds_two_placed_tools`, `an_explicit_grid_overrides_the_fit`, `a_fit_beyond_the_generator_is_refused`, `one_grid_number_without_the_other_is_refused`) |
| Red first | same, before the handler change | 4 new tests failed, 34 old passed |
| Lints | `cargo clippy --release --locked --all-targets -- --deny warnings` | clean |
| Live, no grid named | `curl` two real tools (95.2 × 137.7, 57.5 × 200.1) at (42, 21) and (86, 21) to 8787 | 200, `x-sporvaerk-grid: 4x5`, `x-sporvaerk-watertight: true`, `x-sporvaerk-rotations: 3:0,4:0`, `x-sporvaerk-placements: 3:71.4273:105.0000:0,4:115.4273:105.0000:0` (group centre 54.575 → 84; y 21 → 105) |
