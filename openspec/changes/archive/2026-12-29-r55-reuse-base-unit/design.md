# Design — r55-reuse-base-unit

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Memoise `base_unit` per distinct `(cw, ch)` inside `build_shell`, keyed on the cell's rounded size | a `HashMap` cache on `AppState` (shared state to invalidate); a global `OnceLock` per size (unbounded, and the size is a float key) | release probe: 15 cells → 1 build + 15 clones, 28.9 ms → 2.1 ms, identical triangle count |
| 2 | Partial end cells (fractional grid) get their own bucket: key `(w, h)` rounded to 1e-6 | reuse the full unit for every cell (wrong — a partial cell is narrower and would overlap its neighbour) | existing fractional-grid tests (grid 2.5 wide) still pass; the `base_cell_layout` rule keeps partial widths |
| 3 | The magnet cylinder is built once per cutter and translated by `Manifold::translate` clones | one `cylinder` call per hole (60 calls, 1.9 ms) | probe: 60 `cylinder()` 1.9 ms vs 1 cylinder + 60 clones 0.87 ms |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Base-unit rebuild is the cost | release probe | 15 `base_unit()` 28.88 ms; 1 + 15 clones 2.08 ms; same num_tri |
| Magnet cylinder rebuild | release probe | 60 `cylinder()` 1.90 ms; 1 + 60 clones 0.87 ms; 9 120 tris total |
| Whole bin before | probe | `build_bin` 73–78 ms (was 185 ms before r54) |
