# r49 — click a tool's name to rename it inline

## Why

A tool traced from a photo is named `tool N` and until now there was no way to change it in
the app: the library card had one action (open the bin) and a trash button, and the API had
no rename route at all. The user asked for the name itself to become a text field on click,
with everything else on the card keeping its current behaviour: "If I click anywhere else on
the tool, it opens the tool view. The trash bin and the name are the only elements that
differ from this behaviour."

## What Changes

- **Store** — `rename_tool(id, name) -> Result<Tool, StoreError>`: `UPDATE tools SET name =
  ?1 WHERE id = ?2`, then `get_tool(id)`; a missing id is `StoreError::NotFound(id)`. A
  trashed tool can be renamed too (its row is still there; `list_trashed` shows the new
  name). No migration: `tools.name` already exists.
- **API** — `POST /api/tools/{id}/name` with `{"name": "…"}`: the name is trimmed; a blank
  name is 409 (the same rule as `POST /api/tools`), an unknown id is 404, success is 200 with
  the updated tool (so the UI never needs a second GET).
- **UI client** — `renameTool(id, name)` in `api.ts` (`POST /api/tools/{id}/name`).
- **UI pure helpers** — `cleanName(draft)` (trim; inner spacing kept) and
  `shouldRename(current, draft)` (true only for a non-empty cleaned draft that differs from
  the current name) in `home.ts`, unit-tested first.
- **UI `HomeStep.svelte`** — the card's open target is a transparent `button.card-open`
  covering the whole card (`data-testid="tool-card"`, `aria-label="Open {name}"`) under a
  `pointer-events: none` content layer; the name is a `button.card-name`
  (`data-testid="name-{id}"`) layered above it, so a click on the thumbnail, the meta line or
  anything else still opens the bin while the name is its own target. One click on the name
  swaps it for an `<input class="name-input" data-testid="rename-input-{id}">` holding the
  draft, focused and fully selected; **Enter** commits (blank or unchanged commits nothing
  and closes), **Escape** cancels without saving, **blur** commits what the draft says, same
  rule. Because the input sits above the open button, its clicks and keys never reach it.
  The trash button stays at `z-index: 4`. `App.svelte` gains `onrename(id, name)`:
  `renameTool`, then `upsert` the returned tool so the library, the bin aside and the
  selected tool all show the new name without a reload.

## Out of scope

- Renaming a **trashed** tool from the trash panel: the store and API accept it (tested),
  the panel shows the name as text only — the user asked for the library grid.
- A rename control for a stored bin's name, or for the bin aside row (it mirrors the tool).
- Name uniqueness or a max length: no rule exists today, none is added.
- Undo of a rename.
