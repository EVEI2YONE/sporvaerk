# Design - r24-outline-point-editor

## Decision: edit the traced ring in the trace step, store it on the session

| # | Option | Rejected because | Falsifier |
| --- | --- | --- | --- |
| 1 | Edit the picked candidate's ring in the trace step, persist on the trace session via `POST /api/traces/{id}/outline`, `/to-tool` picks it up (taken) | — | API test: edited ring is what `/to-tool` stores; live: save moves the ring 1 mm and the tool's outline carries it |
| 2 | Edit only the stored tool's outline after creation (the existing step-3 textarea) | the user cannot see the ring on the photo, and one-sided details are decided *while tracing*; the textarea is a list of numbers with no relation to the picture | — |
| 3 | Edit the raw mask (`/mask`) instead of the ring | the mask is the model's output and re-smoothing it re-derives the ring; two shapes to keep in sync | — |
| 4 | A full polygon canvas with its own pan/zoom (tracefinity's PolygonEditor) | the trace step already has the corrected-photo view with zoom/pan and the ring on it; a second canvas duplicates that engine | — |
| 5 | Undo/redo history at the component level | one ring, a small edit list: a plain array of prior rings (50 deep) is the whole requirement | — |

## Frame and units

The result view draws the ring in **photo millimetres** (`photo_mm` viewBox), each candidate's
points offset by its `origin_mm`. The editor works in that same frame and stores the ring in
the candidate's own frame (`TracedOutline.points`), subtracting the origin — the exact frame
`TracedOutline.points` already uses, so the API field is a drop-in replacement for the traced
points and `/to-tool` (which reads the session's stored outline, already the largest
candidate's centred ring) needs no change. Verified: `store_traced` stores
`outlines.first().points` and the answer reports the same list.

## Interactions

| Action | Mode | Effect |
| --- | --- | --- |
| drag a handle | Move | move that vertex; pan does not start (`.handle` is skipped by the pan listener) |
| arrow keys on a focused handle | Move | 0.5 mm per press, 2 mm with Shift (image mm, from `nudgeDelta`) |
| Delete / Backspace on a focused handle | Move | remove it; refused with a message at 3 points |
| click a handle | Remove | remove it; refused at 3 points |
| click on or near an edge | Add | insert a point on the nearest edge within 14 CSS px (measured in mm through the zoom) |
| Undo | any | pop the last ring (50 deep) |
| Reset | any | back to the traced ring |
| Save outline | any | `POST /api/traces/{id}/outline`, then the picked candidate adopts the saved ring |

Handles are drawn at 7 CSS px radius through `imageLength(7, photoMmW, wrapWidth, zoom.scale)`,
the same helper the corner handles use, so they stay grabbable at every zoom.

## Why the edit resets on a new answer

A re-smooth or a symmetry flip re-derives the ring from the stored mask; the hand edits
belonged to the ring it replaces. The editor keeps edits in local state (`editedPoints`) and
clears them whenever `traced` is a new object or `picked` changes — the hint says so while
edits are unsaved. Saving writes the ring and the answer's `traced` is rebuilt from it, so
after Save the ring on screen *is* the stored ring.

## Where the rule lives

`ui/src/lib/edit.ts` — pure, no DOM, 12 vitest cases (splice order and the closing-edge wrap
pinned, the clamp, the 3-point floor, `nearestEdge` on the closing edge, `vertexAt`). The
component only maps pointer → mm (`toResultMm`, the existing `toImagePoint` with photo_mm
dimensions) and calls the helpers.

## Tests first

- `edit.test.ts`: move keeps other vertices and does not mutate; insert after the edge start
  vertex and wraps; delete leaves 3 points and refuses the 4th removal; nearestEdge finds the
  closing edge and its projection; vertexAt radius.
- api: `POST /api/traces/{id}/outline` stores the edited ring, keeps level/model/symmetry,
  `/to-tool` cuts it; 2 points → 409; unknown session → 404.
- store: `set_trace_points` replaces only the outline column; missing id → NotFound.
