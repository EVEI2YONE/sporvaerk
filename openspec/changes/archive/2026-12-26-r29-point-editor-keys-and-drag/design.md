# Design - r29-point-editor-keys-and-drag

## Decision: the pointer maps through the content box, not the border box

| # | Option | Rejected because | Falsifier |
| --- | --- | --- | --- |
| 1 | Measure pointer positions and handle sizes from the wrap's **content box** (`clientLeft`/`clientTop`/`clientWidth`/`clientHeight`, pure helper `contentBoxOf`) (taken) | — | Live: drag point 1 by (+40, +25) CSS px pressed 7 px off its centre → point centre ends 6.99 px left of the cursor, 0.01 px down (the grab offset it was held by); measured before: press missed the 4.5 px dot and panned the photo |
| 2 | Remove the wrap's border so the border box equals the stage | loses the pane's edge; the border is the frame the panels share | — |
| 3 | Keep the border box and add a 1 px fudge | a constant that only holds at zoom 1 (the error scales with `1/zoom` and the `790/792` ratio) | — |

The error was small in CSS px (≤ 1 px at 100 %) but the same call fed the zoom-about-cursor
anchor, so it grew with zoom: the same 1 px measured on the border box is 1 px × zoom in
image pixels.

## Decision: a 16 CSS px grab reach around every point

Tracefinity's `PolygonEditor` draws a visible 8 px vertex with a transparent 16 px hit circle
and `ImageHandleEditor` uses `HANDLE_HIT_RADIUS = 24`. The visible dot here stays small (a
94-point ring is already a crowd of dots) and the reach is 16 CSS px converted to mm through
`imageLength`, looked up with the existing `vertexAt` (`ui/src/lib/edit.ts`). A press within
that reach edits the point in any mode, and never falls through to the pan — previously a
press 6 px from a dot panned the photo.

## Decision: the drag keeps the grab offset

The old handler set the vertex to the pointer position, so the point snapped its centre to the
cursor on the first move. The new one records `grab = pointer - vertex` at the press and sets
`vertex = pointer - grab`, the way Tracefinity's `PolygonEditor` moves a vertex to the pointer
*after* the mousedown already resolved the grab. Measured: grab offset 7 px → the point's centre
holds 6.99 px left of the cursor for the whole drag.

## Decision: history is one list with a cursor (`ui/src/lib/history.ts`)

`startHistory` / `record` / `undo` / `redo` / `current`, `MAX_HISTORY = 50`, a new record after
an undo drops the redo tail — Tracefinity's `useHistory` model. A drag writes one entry on
pointerup (not one per pointermove), so `Ctrl+Z` steps a whole drag back. The traced ring is
the entry the editor opened on; `editedPoints` is `current(history)` (null until the first
edit), and the component's `editDirty` compares the ring with the traced one.

## Decision: one window key handler drives a table (`ui/src/lib/shortcuts.ts`)

| Key | Action |
| --- | --- |
| `V` | Move mode |
| `A` | Add point mode |
| `X` | Remove point mode |
| `Del` / `Backspace` | remove the selected point (refused under 3) |
| arrows | nudge the selected point 0.5 mm (Shift 2 mm) |
| `Ctrl+Z` | undo |
| `Ctrl+Shift+Z`, `Ctrl+Y` | redo |
| `Esc` | close the list, else clear selection, else back to Move |
| `?` | show/hide the shortcut list |

The keys are listened for on `window` while the editor is on and the result view is showing,
and ignored when the target is a text field (`isTypingTarget`). The table drives the handler
and the `?` list, so a hint cannot advertise a key that does nothing. `?` is matched before the
Shift guard because a keyboard sends it with Shift held.

Arrow keys and Delete used to be bound on the point's own `onkeydown`; `pointerdown` calls
`preventDefault()` so a press never focused the dot and the keys never worked. A press now
focuses the dot (`focus({ preventScroll: true })`) and sets `selected`, and the window handler
acts on `selected` whatever has focus — the same "one selected thing the keyboard acts on" the
legacy editor has.

## Where the rule lives

- `ui/src/lib/shortcuts.ts` — shortcut table, `matchPointShortcut`, `isTypingTarget` (7 tests).
- `ui/src/lib/history.ts` — bounded undo/redo list (5 tests).
- `ui/src/lib/zoom.ts` — `contentBoxOf` (2 new tests in `zoom.test.ts`).
- `ui/src/lib/edit.ts` — unchanged (`vertexAt` already existed and gained its first caller).
- `TraceStep.svelte` — wires the four together; its own remit is DOM events only.
