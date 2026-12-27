# The editor is always on; Generate bin is one click

## Why

On the trace view the owner still had to press **Edit outline points** to touch the ring, press
**Save outline** after every drag, and then go through a separate **Create tool & build bin**
form (name, thickness, one more click) before the bin appeared. The Python sporvaerk app edits
a new ring immediately and stores it as it changes. Every gate here is a click that adds
nothing: the ring can be edited the moment it is traced, the edit can be stored as it happens,
and the one thing the user wants from a traced ring is its bin.

## What Changes

- The point editor is on as soon as the traced result is shown: no Edit toggle, no Done
  button. `outlineActionRow` returns one `generate` control when a ring is traced and picked.
- Every committed edit (drag end, add, remove, undo, redo, a nudge burst) is posted to the
  session about 400 ms later with `POST /api/traces/{id}/outline`; the hint line reports
  `saving…` / `saved` / `not saved`. There is no Save button and no "unsaved edits" state.
  Reset drops the unsaved edits; a retrace, re-smooth or symmetry flip still clears the edit.
- **Generate bin →** is the inspector's one primary button: it flushes any pending edit, stores
  the traced ring as `tool N` (first free number, no name form), builds its bin with the
  backend defaults and opens the bin view on the result.
- `BinStep.svelte` keeps its bin form and options for a stored tool; the create-tool form is
  no longer a step (the bin already exists when the view opens).

## Out of scope

- Renaming a tool after it is stored (the tool detail keeps its own fields).
- A 2D layout editor beside the 3D view (the next change).
