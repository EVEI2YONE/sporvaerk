# r44 — one edit mode: move and add in the same view

## Why

The point editor had three modes — Move, Add point, Remove point — held in `editMode`. Move and
Add never conflicted: a press inside the vertex reach moved a point, a press on the ring inserted
one on the nearest edge. Having to switch between them was friction, and Add mode also painted
one green suggestion dot per edge — 138 dots on a 138-point ring. The dock carried seven buttons
for two real decisions.

## What Changes

- **Edit is the default mode** (`V` or `A`). One press rule (`pressTarget`):
  - within 16 CSS px of a vertex → drag that vertex (grab offset kept, one undo entry);
  - else within 10 CSS px of an edge → insert a point at the closest point on the edge and drag
    it in the same gesture (one history entry, one save);
  - else → the press pans the view, as before.
- **Remove point** stays a separate armed mode (`X`): deletion is destructive and must not happen
  on an ambiguous press. `Esc` closes the shortcut list, else clears the selection, else returns
  to Edit.
- Edge midpoint dots, `midpoints()` and `--node-create` are removed: the ring itself is the
  insert target.
- The dock drops to six buttons: **Edit** `V`/`A`, **Remove point** `X`, **Undo**, **Redo**,
  **Reset**, **Keys** `?`.

## Out of scope

- A hover ghost dot previewing the insertion point.
- Undo/redo of a drag in progress (history still lands on release).
- Touch-specific hit tuning.
