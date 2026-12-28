# r48 — a trash button on every tool card, a trash panel that restores

## Why

The library cards had one action — open the bin — and nothing in the UI could delete a tool,
although `DELETE /api/tools/{id}` existed. The user asked for a trash bin icon top-right on
every card, styled as a secondary destructive control (CTA colour), that either deletes or
"preferably puts them in a trash collection, which can be fully deleted on demand". Soft
delete is the reading taken: it is recoverable, so a mis-click costs nothing.

## What Changes

- **Store** — migration 9 → 10 adds `tools.deleted_at TEXT` (nullable); `list_tools` returns
  only `deleted_at IS NULL`; `list_trashed`, `trash_tool` (idempotent), `restore_tool`,
  `empty_trash` (purges every trashed row via `delete_tool`, so the r42 bin cascade still
  applies on purge only). `get_tool` stays unfiltered, so a trashed tool whose stored bin
  references it still rebuilds.
- **API** — `POST /api/tools/{id}/trash`, `POST /api/tools/{id}/restore` (204; unknown id 404),
  `GET /api/tools?trash=1`, `POST /api/tools/trash/empty` → `{"purged": n}`; `DELETE
  /api/tools/{id}` remains the permanent purge.
- **UI** — each card is now a `li.card` wrapping a `button.card-body` (still
  `data-testid="tool-card"`) and a sibling `button.trash` (`trash-{id}`, `aria-label="Move
  {name} to trash"`, `Icon name="trash"`). The trash control: 28 px, muted at rest, `--danger`
  on hover/focus, transparent background — a secondary destructive affordance that never
  competes with the card's open target. `Trash (n)` opens the trash panel (in place of the
  grid): **Restore**, **Delete forever**, **Empty trash** with an inline two-step confirm
  (`Delete forever` / `Cancel`), `← Library` to go back. `trashLabel(count)` is the pure helper.
- **Selection** — trashing the selected tool clears `selectedId`/`autoBin`, and emptying the
  trash drops a selection whose tool is gone.

## Out of scope

- Undo toast after trashing — the trash panel is the recovery path.
- Renaming a tool, or `delete` on a bin card (bins are removed with their last placement).
- Auto-purge by age.
