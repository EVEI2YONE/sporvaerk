# Design — r43-stored-board-ui

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Autosave is an explicit `queueSave()` at the mutation points (after `request`, on option changes), **not** an `$effect` on `placements` | an `$effect` watching the board (adopting `x-sporvaerk-placements` after a fit would re-trigger it in a loop and write on load) | browser: opening a tool with no row → `GET /api/bins?tool_id=3` then `POST /api/bins/layout` and **no write**; one drag → exactly one `POST /api/bins` |
| 2 | Equality uses `sameBoard` with a 0.01 mm placement tolerance | exact equality (the API answers four-decimal centres like `73.5977`, so an unchanged board would look dirty) | test `samePlacements`: `63.005` same as `63`, `63.02` differs; browser reload then no-op change → no write |
| 3 | The stored grid is the numeric grid the answer reported, never "fit" | storing the fit intent (a fit re-centres the group, so reload would move a dragged tool) | browser reload: `POST /api/bins/layout` carries `grid_x: 3, grid_y: 4` (named), pocket back at `73.6, 84.0 mm` |
| 4 | `deleteBin` bypasses `request<T>` and only checks `res.ok` | routing it through `request<T>` (a 204 has no body, so `res.json()` throws) | browser: removing the last tool → `DELETE /api/bins/2` succeeds, `GET /api/bins` → `[]` |
| 5 | A `writeSeq` sequence guard drops a stale write; `loadTool` re-checks `shownId` after each await | no guard (a slow write from tool A could land after tool B loaded; a fast switch could adopt the wrong row) | code: `if (mine !== writeSeq) return` in `saveNow`, `if (shownId !== t.id) return` after the list call |
| 6 | Empty board → DELETE the stored row plus placeholder; **New bin** does the same from the bar | keeping an empty row (the API refuses a bin with no placements — 409 — so this is forced) | browser: removing the last tool → `DELETE /api/bins/2`, `0 tools on the board`, placeholder shown |
| 7 | Selecting a tool loads its bin; adding is explicit via `+ <name>` | keeping "select adds to the board" (two tools' boards would silently merge on every click) | browser: open tool 1 with a stored two-tool bin → reload shows both pockets; opening another tool shows its own (empty) board |
| 8 | No write on load; the first change creates the row | writing a row on open (every look at a tool would create bins) | browser: load requests are `GET /api/bins?tool_id=3` + `POST /api/bins/layout` only |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- layoutState` before the helpers | 5 tests failed: `(0 , samePlacements) is not a function` |
| UI suite | `pnpm test`; `pnpm check` | 14 files, **153 passed**; svelte-check 0 errors 0 warnings |
| Load, no row | browser 1440×1000 | `GET /api/bins?tool_id=3` → `POST /api/bins/layout`; no write; board `1 tool on the board` |
| Drag → save | browser | `POST /api/bins/layout` then `POST /api/bins`; bar `· saved`; pocket `73.6, 84.0 mm` |
| Reload → same board | browser | `GET /api/bins?tool_id=3` → `POST /api/bins/layout` with grid `3x4` named; pocket back at `73.6, 84.0`; no write |
| Drag after reload → PUT | browser | `POST /api/bins/layout` then **`PUT /api/bins/2`** (same row) |
| Add tool → PUT | browser | fit POST then `PUT /api/bins/2`; grid 4×5, `774833.4 mm³, 22956 triangles` |
| Remove all → DELETE | browser | `POST`, `PUT`, **`DELETE /api/bins/2`**; `GET /api/bins` → `[]`; placeholder |
| Two-tool reload | browser | both pockets back (`52.7, 105.0` and `134.1, 105.0`), 4×5 grid, same info line, read-only on load |
