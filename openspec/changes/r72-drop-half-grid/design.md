# Design — r72-drop-half-grid

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Remove the `half_grid` parameter from `auto_size` and `nest_placed_tools` outright, not leave it defaulted to `false` | keeping a dead `false` parameter (the dead plumbing is what this change removes) | `grep -rn half_grid` outside the archive is empty; clippy clean |
| 2 | `grid_fits` requires whole cells (`x.fract() == 0 && y.fract() == 0`, each ≥ 1) instead of only the 25-unit/100-cell caps | checking integer only at the API (the core rule is the one place a grid is validated; `grid_fits` gates every bin route) | red test: `grid_fits(2.5, 1.0)` is false; `POST /api/bins/generate` with `grid_x: 2.5` answers 409 |
| 3 | `base_cell_layout` builds only whole equal cells and `base_deck_magnets` drills every cell | keeping the partial-cell branch (dead once a grid must be whole) | fractional test cases removed; the whole-cell deck/deck-with-magnets oracle tests still pass, volumes unchanged |
| 4 | `parseGrid` accepts whole numbers only (`^\s*([0-9]+)\s*x\s*([0-9]+)\s*$`) | accepting floats and letting the API 409 (a UI state the API refuses) | red test: `parseGrid('2.5x1')` is null, `parseGrid('3x4')` is `{x:3,y:4}` |
| 5 | Docs and specs describe whole cells only; the half-grid/partial-bin mentions in D34, manual-testing §7 and the research table are removed | keeping the historical mentions (they read like open scope) | `grep -rn "half-grid\|half_grid\|partial bin"` outside `openspec/changes/archive` is empty |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `cargo test -p sporvaerk-core grid_fits`; `pnpm test -- layout`; `cargo test -p sporvaerk-api fractional` | see tasks |
