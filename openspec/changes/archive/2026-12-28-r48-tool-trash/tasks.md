# Tasks — r48-tool-trash

- [x] 1.1 Red: store tests — trash hides from `list_tools` and lists in `list_trashed`, restore brings it back, double-trash is a no-op, **trashing leaves a stored bin's placement alone**, purge (`empty_trash`) prunes it, v9 → v10 migration test.
  prove: `cargo test --locked -p sporvaerk-store` → `no method named trash_tool / list_trashed / restore_tool`, 21 old tests passed.
- [x] 1.2 Red: api tests — `a_tool_is_trashed_restored_and_purged`, `emptying_the_trash_purges_them_all` (`{"purged":2}`), `the_trash_routes_answer_404_for_an_unknown_tool`.
  prove: same red run; then `cargo test --locked -p sporvaerk-api` → **45 passed**.
- [x] 1.3 Store: migration 9 → 10 (`tools.deleted_at TEXT`); `list_tools` filters `deleted_at IS NULL`; `trash_tool` / `restore_tool` / `list_trashed` / `empty_trash` (through `delete_tool`, so the r42 bin cascade runs on purge only); `get_tool` stays unfiltered so a trashed tool's bin still rebuilds. Old v8 migration test updated to drop the new column too.
  prove: store **25 passed**; probe: bin 200 with 1 placement while trashed and after restore; bin 404 after purge.
- [x] 1.4 API: `POST /api/tools/{id}/trash`, `POST /api/tools/{id}/restore` (204 / 404), `GET /api/tools?trash=1`, `POST /api/tools/trash/empty` → `{"purged": n}`; `DELETE /api/tools/{id}` kept as the purge; static route registered before `/api/tools/{id}`.
  prove: api 45 passed; release build restarted; `GET /api/tools?trash=1` → 200.
- [x] 1.5 UI client + pure helper: `listTrashed`, `trashTool`, `restoreTool`, `purgeTool`, `emptyTrash` in `api.ts`; `trashLabel(count)` in `home.ts` (red first: `(0 , trashLabel) is not a function`); `trash` path added to `Icon.svelte`.
  prove: `pnpm test` → **15 files / 183 passed**.
- [x] 1.6 `HomeStep.svelte`: `li.card` wraps `button.card-body` (keeps `data-testid="tool-card"`) and a sibling `button.trash` (`trash-{id}`, `aria-label="Move {name} to trash"`, 28 px, `--muted` at rest, `--danger` on hover/focus, transparent bg); `Trash (n)` opens the trash panel in place (title `Trash`, `restore-{id}`, `purge-{id}`, `Empty trash` → inline `Delete all N forever?` / `Delete forever` / `Cancel`, `← Library`). `App.svelte`: `trashed` state, `ontrash`/`onrestore`/`onpurge`/`onemptied`, selection cleared when its tool is trashed or purged.
  prove: `pnpm check` → 0 errors 0 warnings; browser transcript below.
- [x] 1.7 Browser proof (5173, probe tool id 8, dev db otherwise untouched): card trash button 28×28, 5 px from top/right, `pointer`, `rgb(139,149,165)` at rest, aria-label; click → cards 6→5, count 5, `Trash (1)`; panel: title `Trash`, count 1, `restore-8`/`purge-8`/`Empty trash`/`← Library`; restore → `The trash is empty.`, close → 6 cards, probe back; `tool-card` still opens the bin (`← Back to home`); trash → `purge-8` → trash empty, 5 cards, `/api/tools` ids `[3,4,5,6,7]`; probe tool and its bin purged; probe tool removed from the dev db afterwards.
  prove: browser + probe transcripts this turn.
- [x] 1.8 Docs + nix: `docs/manual-testing.md` (card trash, trash panel, routes), `ui/docs/design.md` (`HomeStep` + `api.ts` lines), `docs/ui-navigation-and-options.md` (item 2 partially answered), `nix/ui.nix` PASS literal adds `trashLabel`, bundle greps `to trash` and `Empty trash`.
  prove: grep.
- [x] 1.9 Change `r48-tool-trash`: proposal, design, tasks, `specs/backend/spec.md` (MODIFIED Storage + HTTP surface, ADDED trash routes) and `specs/ui/spec.md` (MODIFIED home page, ADDED card trash + trash panel); every existing scenario name kept; prose measured under 500 chars.
  prove: `openspec validate r48-tool-trash --strict` → valid.
- [x] 1.10 `nix fmt`, stage by name, `nix flake check --keep-going`, commit, archive, `validate --all --strict`, rebuild `ui/dist`, restart 8787, bundle carries `Empty trash`.
  prove: gate `all checks passed!`; bundle grep.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Store | `cargo test --locked -p sporvaerk-store` | 25 passed (4 new) |
| API | `cargo test --locked -p sporvaerk-api` | 45 passed (3 new) |
| Lints | `cargo clippy --release --locked --all-targets -- --deny warnings` | clean |
| UI suite | `pnpm test`; `pnpm check` | 15 files, 183 passed; 0/0 |
| Card button | browser | 28×28, top 5 / right 5, `pointer`, muted at rest, aria-label `Move trash probe to trash` |
| Trash a card | browser | 6→5 cards, count 5, `Trash (1)`, card gone |
| Trash panel | browser | title `Trash`, count 1, `restore-8`, `purge-8`, `Empty trash`, `← Library` |
| Restore | browser | `The trash is empty.` then 6 cards with the probe back |
| Open still works | browser | `tool-card` → bin view, `← Back to home` |
| Delete forever | browser | probe gone, 5 cards, `/api/tools` ids `[3,4,5,6,7]` |
| Bin kept while trashed | API probe | bin 200 with 1 placement; after restore 200 with 1 placement; after purge 404 |
