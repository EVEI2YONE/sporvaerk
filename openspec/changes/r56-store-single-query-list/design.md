# Design — r56-store-single-query-list

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Add `tool_from_row` (the row→Tool mapper `get_tool` already uses) and a `tool_row_sql(where)` selector; `list_tools`/`list_trashed` run one row query, one `SELECT tool_id, u, thickness_mm FROM thickness_stations ORDER BY tool_id, ordinal` and group stations by id | leave the N+1 (1.9 ms at 200 tools, linear in the library); a JOIN (repeats the outline JSON per station row — 94 points × 2 stations = duplicated payload); a per-tool prepared statement cache (still N queries) | probe: 200 tools before 1.82 ms; after: same tools, 2 statements; correctness pinned by the existing store tests + a new equality test |
| 2 | Keep `get_tool` as-is (one tool is two tiny queries, no list to batch) | refactor it to the shared selector too (churn without a measured win) | `cargo test -p sporvaerk-store` all pass |
| 3 | Stations are read for every tool in one query, then filtered to the listed ids | read all stations and attach blindly (a trashed tool's stations would land on nothing — harmless but a per-id map is simpler and exact) | new test: a trashed tool's stations do not appear on a live tool |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| N+1 exists | release probe, 200 tools | `list_tools` 1.82–2.07 ms; 200 `get_tool` = 1.88 ms; 50 trashed 0.46 ms |
