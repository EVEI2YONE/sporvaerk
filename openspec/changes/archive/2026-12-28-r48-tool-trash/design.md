# Design — r48-trash

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Soft delete via `tools.deleted_at TEXT` (migration 9 → 10); trash is recoverable until purged | hard delete on the card (an accident destroys a layout — r42 deletes a bin with its last tool) | probe: trash → 204, active `[3,4,5,6,7,9]` trash `[10]`; restore → 204, active has 10 again |
| 2 | `list_tools` filters `deleted_at IS NULL`; `get_tool` does **not** filter | filtering `get_tool` (a trashed tool's stored bin could not rebuild — the invariant "a bin never references a missing tool" is kept because nothing is missing until purge) | probe: bin with the tool **trashed** → 200 with 1 placement; bin after restore → 200 with 1 placement |
| 3 | Trash leaves stored bins untouched; only purge (r42 cascade) prunes them | cascading on trash (restore would lose the placement) | store test `trashing_a_tool_leaves_its_stored_bin_alone`; probe: bin after purge → 404 |
| 4 | `DELETE /api/tools/{id}` stays the permanent purge; new routes carry trash/restore (POST) | repurposing DELETE as the trash action (reinterprets a route the backend spec already describes) | api tests `a_tool_is_created_listed_read_and_deleted` still pass (204 then 404); new trash tests pass |
| 5 | `empty_trash` purges every trashed row through `delete_tool` in one call and answers `{"purged": n}` | a client loop of DELETEs (n requests, no count) | api test `emptying_the_trash_purges_them_all` → 200 `{"purged":2}`, one active tool left |
| 6 | Static route `/api/tools/trash/empty` registered before `/api/tools/{id}` | assuming axum's matchit prefers the literal (verified by tests, not by hope) | api test: POST `/api/tools/trash/empty` → 200, not a 400 id-parse |
| 7 | Card split: `li.card` → `button.card-body` (testid `tool-card`) + sibling `button.trash` (`trash-{id}`) | nesting a button in the card button (invalid HTML; the outer click would fire) | browser: `trash-8` aria-label `Move trash probe to trash`, 28×28 at top 5/right 5 of the card; clicking `tool-card` opens the bin with `← Back to home` |
| 8 | Trash control is secondary: muted `--muted` at rest, `--danger` (#ff8a80) on hover/focus, transparent background, 28 px; drawn from `Icon.svelte` (`trash` path) | a filled red button (competes with the card's open target); an emoji or a one-off SVG (the icon family is one file) | browser: computed cursor `pointer`, colour `rgb(139,149,165)` at rest; CSS hover/focus rule sets `--danger`; `Icon` gains the `trash` path |
| 9 | Trash panel replaces the grid in place (`Trash (n)` / `← Library`), like r47's stops | a fourth view in the nav (a trash is library state, not a workflow view) | browser: title `Trash`, count `1`, `restore-8`/`purge-8`/`Empty trash`/`← Library` present; closing restores `Tools` and the 6 cards |
| 10 | `Empty trash` asks inline: `Empty trash` → `Delete all N forever?` + `Delete forever` / `Cancel` | `window.confirm` (blocking, unstyled, not testable) | template: `confirmingEmpty` state, testids `empty-trash-confirm` / `empty-trash-cancel` |
| 11 | Trashing the selected tool clears the selection; emptying drops a selection whose tool is gone | leaving `selectedId` on a trashed tool (the bin view would point at a trashed tool) | App: `ontrash` and `onemptied` reset `selectedId`/`autoBin` |
| 12 | `trashLabel(n)` pure helper (`Trash` / `Trash (n)`) in `home.ts` | template-only logic (untestable outside the DOM) | vitest `trashLabel` (red first: `(0, trashLabel) is not a function`); `nix/ui.nix` PASS literal names it |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (store) | `cargo test -p sporvaerk-store` before impl | `no method named trash_tool / list_trashed / restore_tool` |
| Red first (UI) | `pnpm test -- home` before impl | `(0 , trashLabel) is not a function` |
| Store | `cargo test --locked -p sporvaerk-store` | 25 passed (4 new: trash/restore, bin intact, empty trash, v9→v10 migration) |
| API | `cargo test --locked -p sporvaerk-api` | 45 passed (3 new: trash/restore/purge lifecycle, empty-trash count, 404s) |
| Lints | `cargo clippy --release --locked --all-targets -- --deny warnings` | clean |
| UI suite | `pnpm test`; `pnpm check` | 15 files, 183 passed; svelte-check 0 errors 0 warnings |
| Browser: card | 5173, probe tool id 8 | 6 cards, 6 trash buttons; `trash-8`: aria-label `Move trash probe to trash`, 28×28, 5 px from top/right; `pointer`; `rgb(139,149,165)` at rest |
| Browser: trash | click `trash-8` | cards 6→5, count `5`, `Trash (1)` appears, probe card gone |
| Browser: panel | click `Trash (1)` | title `Trash`, count `1`, `restore-8`, `purge-8`, `Empty trash`, `← Library` |
| Browser: restore | click `restore-8` | `The trash is empty.`; closing → 6 cards, probe back, `Trash (n)` gone |
| Browser: open still works | click `tool-card` | bin view shown, `← Back to home` |
| Browser: delete forever | trash → panel → `purge-8` | trash empty; library 6→5 cards, no probe; `/api/tools` ids `[3,4,5,6,7]` |
| API probe: bin intact | `POST /api/tools/{id}/trash` then `GET /api/bins/{bin}` | 200, 1 placement — while trashed and after restore |
| API probe: cascade on purge | `POST /api/tools/trash/empty` → `{"purged":1}` | tool 404, its bin 404, trash `[]`, active without the probe |
