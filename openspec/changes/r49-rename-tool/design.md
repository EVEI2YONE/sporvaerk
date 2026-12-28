# Design — r49-rename-tool

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | `rename_tool(id, name)` in the store: `UPDATE tools SET name = ?1 WHERE id = ?2`, then read the row back with `get_tool`; 0 rows updated → `StoreError::NotFound(id)` | an `UPDATE … RETURNING` one-liner (the existing `get_tool` row mapper already builds the whole tool) | store tests `a_tool_name_can_be_changed`, `renaming_a_missing_tool_is_not_found`, `a_trashed_tool_can_still_be_renamed` |
| 2 | No migration: `tools.name` is already `TEXT NOT NULL` from migration 0 → 1 | a new `renamed_at` column (nothing reads it) | the v9 → v10 migration test still lands at `MIGRATIONS.len()`; store suite 28 passed |
| 3 | `POST /api/tools/{id}/name` trims the name, refuses a blank one with 409, answers 200 with the updated tool; unknown id 404 | `PATCH /api/tools/{id}` (the API has no PATCH anywhere; POST actions are the house style: `/trash`, `/restore`, `/outline`); `204` (the UI would need a GET to refresh) | api test `a_tool_is_renamed_over_http`: `"  new name  "` → 200 `name` `"new name"`, list carries it, `"   "` → 409, id 9999 → 404 |
| 4 | Renaming a **trashed** tool is allowed (the route and store do it) | refusing trashed ids (a rename in the trash panel would then need a second rule) | store test `a_trashed_tool_can_still_be_renamed`: the trash list shows the new name |
| 5 | The card keeps one open target covering the whole card — a transparent `button.card-open` (`data-testid="tool-card"`, `aria-label="Open {name}"`) absolutely positioned under a `pointer-events: none` content layer — and the name is a `button.card-name` (`z-index: 3; pointer-events: auto`) layered above it; a click on the thumbnail, the meta line or anywhere else falls through to the open button | a `div.card-body` with `role="button"` and the name button nested inside it (invalid ARIA: an interactive control inside `role=button` — svelte-check's a11y rules flagged neither this nor the earlier `<button>` nesting, they flagged only the `div` click handler; the overlay needs no such rule); the name outside the open target (the open click would no longer cover the name's area, and a `div` with a click handler has the same a11y problem) | browser hit-test: at the card's middle, the thumbnail and the meta, `elementFromPoint` is the `tool-card` button; at the name it is `name-4`; at the trash button it is the trash button; clicking the thumbnail and the meta both open the bin (`← Back to home`), clicking the name opens the field and leaves the bin closed |
| 6 | One click on the name opens the editor: draft = the current name, input focused and text selected; Enter commits, Escape cancels, blur commits under the same rule | double-click (the user said "click"); Enter-only with blur cancelling (a click elsewhere would silently lose the edit) | `cleanName` / `shouldRename` vitest, red first; browser: Enter commits, Escape cancels, blur commits |
| 7 | Commit is governed by `shouldRename(current, draft)`: cleaned draft non-empty and different from the current name | posting whatever is in the field (a blank rename would 409 and show an error for a no-op) | vitest `shouldRename`; browser: no-op Enter and blank Enter post nothing (fetch observer count unchanged) and the old name stays |
| 8 | The field needs no `stopPropagation`: the open target is a sibling *under* the field (z-index 1 vs 3), so a click, an arrow key or Enter inside the input never reaches it; only the Enter/Escape keys are handled on the input itself | stopping `click`/`mousedown`/`keydown` on the input (would have been needed with the `div` open target from decision 5's rejected option) | browser: typing `x` and pressing arrows inside the open field changes the draft and does not open the bin; Enter on the field commits instead of opening the tool |
| 9 | `App.onrename(id, name)` calls `renameTool` then `upsert(tool)` from the response, no full `refresh()` | `refresh()` (two extra requests; the list would also re-sort under the cursor if sorted A–Z) | browser: the library name, the bin-aside row and the A–Z order all show the new name without a reload (A–Z moved `tool 2` ahead of `tool 3` after renaming `alpha` back) |
| 10 | While one card's field is open, another card still opens; clicking a second card's name commits the first (its blur) and opens the second's field | a modal or an overlay | browser: after typing in card 4's field and clicking `name-5`, the API holds card 4's new name (`alpha`) and card 5's field is open and focused |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (store) | `cargo test --locked -p sporvaerk-store` before impl | `error[E0599]: no method named rename_tool found for struct Store` ×3 |
| Red first (UI) | `pnpm test -- home` before impl | 11 tests / 2 failed: `(0 , cleanName) is not a function`, `(0 , shouldRename) is not a function` |
| Store | `cargo test --locked -p sporvaerk-store` | 28 passed (3 new) |
| API | `cargo test --locked -p sporvaerk-api` | 46 passed (1 new) |
| UI suite | `pnpm test`; `pnpm check` | 15 files, 185 passed (2 new); 0 errors 0 warnings |
| Browser: hit targets | 5173, `elementFromPoint` on card 4 | card middle / thumb / meta → `tool-card` button; name → `name-4`; trash → trash button (28×28) |
| Browser: open/close | click `name-4`, Esc | field open, value `tool 2`, focused, selection `[0, 6]`, bin closed; Esc → name back, 0 POSTs |
| Browser: Enter | type `  Bahco  2101  `, Enter | field closed, POST `{"name":"Bahco  2101"}`, `GET /api/tools/4` → `Bahco  2101`, bin closed |
| Browser: no-op / blank / blur | Enter unchanged; clear + Enter; type + click heading | 0 POSTs and old name; 0 POSTs and old name; POST `{"name":"tool 2"}`, card shows `tool 2` |
| Browser: field keys | arrows + `x` inside the field | draft `Bxahco 2101G-160`, bin closed |
| Browser: open elsewhere | click thumb, click meta | bin view with `← Back to home`; done again from home |
| Browser: trash | trash a probe, purge from panel | card leaves the library to `Trash (2)`, bin never opened; probe purged, library back to 4 tools |
| API probe | curl `POST /api/tools/11/name` | `"   "` → 409 `name must not be empty`; 9999 → 404; `"  Bahco  2101  "` → 200 `Bahco  2101` |
