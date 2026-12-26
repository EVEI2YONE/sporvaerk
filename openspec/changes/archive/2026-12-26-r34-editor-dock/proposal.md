# r34 — the point editor's dock

## Why

Inside "Edit outline points" the Rust UI's editing controls were a flat row of plain text
buttons, and the keys that drive them were invisible unless hovered (the `?` panel and the
hint line). The owner wants Tracefinity's editor chrome instead: a centred dock over the
canvas, icon + label + key badge on every mode button, an immediately readable active pill.

## What Changes

- `ui/src/components/Icon.svelte`: a small lucide-style stroke icon (cursor, plus, minus,
  undo, redo, reset, help) drawing in `currentColor`.
- `ui/src/lib/editorTools.ts` + test: one table of the dock's buttons and groups (modes |
  history | utility), each with icon, label, key badge taken from `POINT_SHORTCUTS` (so a
  badge cannot advertise a key that does nothing), `aria-keyshortcuts`/`chordLabel`, and
  `iconOnly` for undo/redo.
- `TraceStep.svelte`: the old `.edit-bar` text row is replaced by a centred floating dock
  (`.editor-dock`, `role="toolbar"`, `data-testid="editor-dock"`) over the canvas; buttons
  read **icon + label + `<kbd>` badge** (`Move V`, `Add point A`, `Remove point X`, `Undo`,
  `Redo`, `Reset`, `Keys ?`), active lit in accent-muted, disabled at the ends of the
  history; one click handler (`runTool`). The dock is only shown while the editor is on;
  the inspector action row, keys panel, hint line and edit-error stay.
- Spec delta: the point-editor requirement now names the dock and its visible badges, plus
  two scenarios (one centred row with visible keys; mode keys light the buttons);
  `docs/manual-testing.md` §2.3 and `ui/docs/design.md` Shape follow.

## Out of scope

- Tracefinity's Cutout / Finger notch / Snap / Mirror tools (the Rust editor edits one ring).
- Moving the inspector action row or the keys list.
