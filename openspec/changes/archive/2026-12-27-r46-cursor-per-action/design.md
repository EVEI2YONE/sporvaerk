# Design — r46-cursor-per-action

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Standard cursors: `grab` for a vertex, `copy` for an insert spot, `grabbing` mid-drag, `pointer` for Remove-on-vertex | `crosshair` for add (reads as measure, not create); a custom image (asset, scaling, no gain) | browser: computed `cursor` is `grab` over a vertex, `copy` over a midpoint dot, `copy` over the ring |
| 2 | The hover uses the **same** hit test as the press (`pressTargetAt` → `pressTarget`), so the cursor cannot promise what a press will not do | a cheaper separate hover rule (could promise an insert the press would not make) | browser: pressing a dot inserts at it (r45) and hovering it reads `copy`; a probe within 10 px of the ring read `copy`, a far probe (366.9 px) read `default` |
| 3 | Empty canvas is `default`, not `grab` | `grab` on empty canvas because a press there pans (the user asked for the hand to mean the node; reusing it for panning destroys the distinction) | `edit.test.ts`: `editCursor(null, 'edit', false) === 'default'`; browser: far probe `default` |
| 4 | A drag wins over the target: `dragging` checked first, `dragging = dragPoints !== null \|\| panning` | relying on CSS `:active` (the wrap is not the pressed element once the pointer moves); reading the hover before the drag (the dragged point moves away, the stale target would flicker) | browser: mid-drag `grabbing`; after release back to the target's cursor |
| 5 | One hit test per `pointermove` on the wrap, no `$effect` on the board | a reactive effect (a second rule beside the press); rAF throttle (one scan of ≤ 138 points is microseconds) | cursor answers inside the 70 ms probe wait at every position |
| 6 | `.edit-point { cursor: inherit }`; `.handle`'s `cursor: grab` does not win on vertices | a fixed `cursor: grab` on vertices (would show the hand over a vertex in Remove mode, where a press deletes) | browser: circle's own computed cursor is `grab` in Edit, `pointer` in Remove |
| 7 | `pointerleave` clears `hoverTarget` | leaving it set (the cursor sticks after the pointer moves to the inspector) | browser: after `pointerleave` the wrap reads `default`; re-entering a vertex reads `grab` |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | `pnpm test -- edit` before the impl | 4 failed: `(0 , editCursor) is not a function`; 163 passed |
| UI suite | `pnpm test`; `pnpm check` | 14 files, **167 passed**; svelte-check 0 errors 0 warnings |
| Vertex | browser | wrap `grab`; the circle's own computed cursor `grab` |
| Midpoint dot | browser | `copy` |
| Ring between two vertices | browser | `copy` (25 % along a 318 px edge) |
| Empty canvas, 366.9 px from the ring | browser | `default` |
| Mid-drag / after release | browser | `grabbing` during the drag; `default` once the pointer rests off a target (no move dispatched), `grab` on re-entering a vertex |
| Remove mode | browser | vertex `pointer`, circle `pointer`; ring `default`; 0 dots; `Esc` → `grab`, 49 dots back |
| Leave / re-enter | browser | `default` after `pointerleave`, `grab` on re-entering a vertex |
| Geometry untouched | browser | 49 points before and after every probe; nothing inserted or moved by hovering |
