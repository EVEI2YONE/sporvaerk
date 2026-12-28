# Tasks — r56-store-single-query-list

- [x] 1.1 Red: `list_tools_prepares_two_statements_not_one_per_tool` in `backend/crates/store/src/lib.rs` — traces prepared statements (`rusqlite` `trace` dev-feature) over a 20-tool library with stations and a trashed row; asserts ≤ 4 statements, equality with `get_tool` per tool, stations attached by id, order ascending.
  prove: `cargo test -p sporvaerk-store list_tools_prepares -- --nocapture` → `list_tools prepared 39 statements for 19 tools (expected <= 4)` — failed.
- [x] 1.2 `backend/crates/store/Cargo.toml` — dev-dependency `rusqlite = { workspace = true, features = ["trace"] }` (test-only; the workspace pin stays `bundled`).
  reveal: the test compiles and fails on the count, not on missing API.
- [x] 1.3 `backend/crates/store/src/lib.rs` — `TOOL_COLUMNS` + free `tool_from_row`; `list_tools`/`list_trashed` delegate to one `list_where` (one rows query, one stations query grouped by id); `get_tool` reuses the same columns and mapper (one tool still its own two queries).
  prove: `cargo test -p sporvaerk-store` → 29 passed; `-- --nocapture` prints `list_tools prepared 2 statements for 19 tools` and `list_trashed prepared 2 statements`.
- [x] 1.4 Timing after: release probe over 200 tools — `list_tools` 1.21–1.34 ms (was 1.82–2.07), 200 `get_tool` 1.90 ms; `list_trashed` (50) 0.33 ms (was 0.46).
  prove: probe transcript in Evidence.
- [x] 1.5 Change `r56-store-single-query-list`: validate, `nix fmt`, stage, gate, commit, archive, `validate --all --strict`.
  prove: validate; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| N+1 exists | release probe, 200 tools | `list_tools` 1.82–2.07 ms; 200 `get_tool` 1.88 ms; `list_trashed` (50) 0.46 ms |
| Red: statements | `cargo test -p sporvaerk-store list_tools_prepares -- --nocapture` | `list_tools prepared 39 statements for 19 tools (expected <= 4)` → failed |
| After: statements | same | `list_tools prepared 2 statements for 19 tools`; `list_trashed prepared 2 statements for 1 tools`; 1 passed |
| Store suite | `cargo test -p sporvaerk-store` | 29 passed; 0 failed |
| Workspace | `cargo test` | 46 + 34 + 46 + 29 + 22 passed; 0 failed |
| Lints | `cargo clippy --all-targets` | clean |
| Timing after | release probe | `list_tools` 200: 1.26 ms (was 1.82); 200 `get_tool` 1.90 ms (equality baseline unchanged); `list_trashed` 50: 0.33 ms (was 0.46) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r56-store-single-query-list --yes` | `Task status: complete`, archived as `2026-12-29-r56-store-single-query-list` (skip_specs, no delta) |
| Live endpoint | `curl -w "%{time_total}"` on the rebuilt release binary | `/api/tools` 1.06–1.30 ms (dev db, 3 tools); `/api/tools?trash=1` 0.83–0.92 ms; list matches `/api/tools/4` (04: 94 pts, 2 stations) |
