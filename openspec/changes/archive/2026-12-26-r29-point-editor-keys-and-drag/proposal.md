# r29 — point-editor keyboard shortcuts and a drag that tracks the cursor

## Why

The user asked for the Python/Tracefinity manual trace-point editing: its keyboard shortcuts,
and for the drag to stop feeling wrong ("as if the cursor is not exactly where it is").

Measured in the browser on the live trace (`PXL_20261223_140003606.jpg`, 94-point ring):

- the pointer mapping subtracted the wrap's **border box** (`getBoundingClientRect()`, 792 px)
  while the stage/SVG it maps into is inset by the wrap's `1px solid` border (790 px, offset
  1 px). Every drag point was off by up to 1 px plus the scale ratio.
- the visible point dot had a 4.5 CSS px radius and **no larger hit target**. Pressing 6–7 px
  from a dot's centre missed it, so the background pan took the drag and the photo moved
  instead of the point — "the cursor is not exactly where it is".
- a press on a dot moved its **centre** to the cursor, snapping the point by the grab offset.
- keyboard: arrow keys and Delete were bound on the focused point's own `onkeydown`, but
  `pointerdown` called `preventDefault()`, so a click never focused the point and the
  arrows/Delete did nothing after a drag. There were no undo/redo keys, no mode keys, no `?`
  list — Tracefinity's `TOOL_SHORTCUTS` (`V` select, `A` add point, `X` remove point,
  `Ctrl+Z` undo, `Ctrl+Shift+Z`/`Ctrl+Y` redo, `Esc` deselect, `?` shortcuts, 16 px vertex hit
  radius).

## What Changes

- `ui/src/lib/shortcuts.ts`: the point editor's shortcut table and matcher (`V`, `A`, `X`,
  `Del`/`Backspace`, `Ctrl+Z`, `Ctrl+Shift+Z`/`Ctrl+Y`, `Esc`, `?`), `isTypingTarget` guard.
- `ui/src/lib/history.ts`: undo/redo ring history (50 entries, a new edit drops the redo tail).
- `ui/src/lib/zoom.ts`: `contentBoxOf` — the wrap's content box (border excluded) the pointer
  mapping and handle sizing measure from.
- `ui/src/components/TraceStep.svelte`: one window-level key handler driving the table;
  selection follows a press within the grab reach (16 CSS px) and focus; the drag keeps the
  grab offset and lands one history entry on release; the grab reach beats the pan; Redo and
  Keys buttons; a `?` shortcut list; the toolbar titles carry the keys.

## Out of scope

- Snap-to-outline and grid snapping (`G`) from Tracefinity's tool editor — the ring here is a
  single traced outline, not cutouts; no grid exists.
- Rotate, cutout tools, hole editing.
- Any backend or API change.
