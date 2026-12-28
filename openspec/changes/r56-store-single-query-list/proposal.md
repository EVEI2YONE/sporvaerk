# r56-store-single-query-list — list tools with one query, not N+1

## Why

Behaviour does not change: the same tools, stations, order and JSON, read in two statements
instead of 3N+1.

`list_tools` selects every id and then calls `get_tool(id)` per row, which runs one tools
query plus one stations query per tool: 3N+1 statements for N tools (measured: 200 tools =
1.9 ms, 50 trashed = 0.46 ms). The whole list is read on every page load and after every
rename/trash/restore, and the cost grows linearly with the library. One SELECT for the rows
and one for all their stations is the same data in constant statement count.

## What Changes

- `backend/crates/store/src/lib.rs` — `list_tools` and `list_trashed` read the tool rows in
  one query (shared row mapper with `get_tool`) and read every station in one query keyed by
  `tool_id`, grouped in memory. Order (tools by id, stations by ordinal) and the JSON
  decode are unchanged.
- Docs: `backend/docs/design.md` — note the list reads are two queries.

## Out of scope

- No schema, API or JSON change; a missing/garbled JSON column still decodes to an empty
  outline exactly as `get_tool` does.
- `get_tool` keeps its own (one tool) query pair; only the list paths change.
