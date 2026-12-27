# Design — r42-stored-bins

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | One `bins` table, `placements` as a JSON column listing `{tool_id, x_mm, y_mm, rotation_deg}` in order | a `bin_placements` child table with `seq` (a board is never queried per placement — it is written and read whole; a README-level KISS call) | store test: placements come back in order after create and after replace; `list_bins(Some(tool))` filters by scanning the column |
| 2 | The stored grid is numeric and **required** on `POST/PUT /api/bins` | nullable grid meaning "fit" (a fit re-centres the group — reload would move a dragged tool); omitting grid → the server refits (same problem) | api test: `a bin with no grid is refused` (409); the live POST echoes `grid_x: 4.0` |
| 3 | Validation is the same rule set as `POST /api/bins/layout`: named grid required, positive, `grid_fits`, placements non-empty, whole-quarter rotation; 409 on each | letting the store take anything (a stored bin the generator refuses would only fail later at STL time) | api test `a_bin_with_no_placements_or_a_bad_grid_is_refused`: empty placements 409, grid 0 409, rotation 45 409; live curl confirms the same three |
| 4 | `GET /api/bins?tool_id=N` filters in the store by scanning placements; no join table | a `bin_tools` index table (few bins; a scan is honest and can be indexed later) | api test: list without a filter returns 1, `?tool_id=a` 1, `?tool_id=b` 0 after b left the board |
| 5 | Deleting a tool removes its placement from every bin and deletes a bin left with no placements | refusing `DELETE /api/tools/{id}` while placed (surprising: delete must work); leaving a dangling tool id (a stored bin that can never rebuild) | store test `deleting_a_tool_drops_its_placement_and_an_empty_bin`: the 2-tool bin keeps the survivor, the 1-tool bin is gone |
| 6 | The answer is `Bin` with flat fields (`id, name, grid_x, grid_y, …, placements, created_at`) | nested `draft` (the JSON is flatter either way — `#[serde(flatten)]`; a flat struct avoids the indirection in the tests) | `GET /api/bins/1` body: `{"id":1,"name":"board","grid_x":4.0,…,"placements":[…],"created_at":"…"}` |
| 7 | Rebuilding the STL of a stored bin is a **round-trip proof**, not a new route: post the stored row back to `/api/bins/layout` and compare headers | a `POST /api/bins/{id}/stl` handler now (no caller yet — the client replays through `/layout` in r43) | api test `a_stored_bin_rebuilds_the_same_stl`: `x-sporvaerk-volume-mm3`, `-triangles`, `-grid` identical before and after the round trip |
| 8 | `api::Placement` is already `Deserialize` + `Serialize`-free: the store owns `StoredPlacement` and the handler converts, normalising `rotation_deg` into `[0, 360)` | making `api::Placement` `Serialize` and storing it verbatim (two owners of the same shape) | `cargo clippy --release --locked --all-targets -- --deny warnings` clean; store 21 tests, api 42 |
| 9 | Migration 8 → 9 has its own upgrade test (open a current store, `DROP TABLE bins; PRAGMA user_version = 8`, reopen, create a bin) | trusting a fresh-store test only (the upgrade path is the one that runs on a user's database) | store test `a_version_eight_store_gains_the_bins_table` passes |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (store) | `cargo test --locked -p sporvaerk-store` before the impl | `cannot find type BinDraft / StoredPlacement`, `no method named create_bin` … |
| Store green | `cargo test --locked -p sporvaerk-store` | **21 passed** (19 + 2 new + 1 migration) |
| API green | `cargo test --locked -p sporvaerk-api` | **42 passed** (39 + 3 new: `a_bin_is_stored_read_replaced_and_deleted`, `a_bin_with_no_placements_or_a_bad_grid_is_refused`, `a_stored_bin_rebuilds_the_same_stl`) |
| Lints | `cargo clippy --release --locked --all-targets -- --deny warnings` | clean (one unused `mut` in a test removed) |
| Live POST | `curl -X POST /api/bins` two real tools, grid 4×5 | 201, `{"id":1,…,"placements":[{"tool_id":3,"x_mm":63.0,…},{"tool_id":4,"x_mm":108.0,…,"rotation_deg":90.0}],"created_at":"2026-12-27 20:07:12"}` |
| Live GET / PUT / DELETE | curl | `GET /api/bins` list 200; `/api/bins/1` 200, `/api/bins/999` 404; PUT 200 with the new grid 3×4 and 1 placement; DELETE 204 then 404 |
| Live refusals | curl | empty placements 409, rotation 45 409, no grid 409 |
