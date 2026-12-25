# Edit the traced outline points by hand

## Why

A traced ring is the model's opinion, not the tool. The owner's pliers trace carries a small
one-sided loop/tab inside the right grip, mid-handle (~50 mm²); enforcing symmetry bridges it
away, and a cast shadow or a highlight leaves a bulge the model is sure of. tooltrace and
tracefinity both let the user **set, remove and modify outline points** after a trace — the
owner called this the reason he wants "the same UX as tracefinity once a tool has been
traced". The trace step today draws the ring and offers smoothing and symmetry; there is no
way to touch a vertex, so the only recourse is the raw JSON textarea in step 3 after the tool
is already stored.

## What Changes

- **`ui/src/lib/edit.ts`** holds the one point-editing rule, pure and vitest-tested:
  `movePoint` (index, target, optional clamp box), `insertPointOnEdge` (after the edge's
  start vertex, wrapping the closing edge), `deletePoint` (refuses to go below
  `MIN_OUTLINE_POINTS = 3`), `closestOnSegment`, `nearestEdge` (edge index, point on it,
  distance) and `vertexAt`.
- **An outline editor in the trace step's result view**: an "Edit outline points" toggle
  (`outline-edit-toggle`) with Move / Add point / Remove point modes, Undo, Reset and Save
  outline (`edit-save`). Every vertex of the picked ring is a handle (`outline-point-{k}`) in
  the corrected photo's millimetres; dragging moves it, arrow keys nudge 0.5 mm (Shift 2 mm),
  Delete/Backspace removes it, and in Add mode a click on or near the ring inserts a point on
  the nearest edge. Handles are sized in CSS pixels whatever the zoom.
- **`POST /api/traces/{id}/outline { points }`** stores the edited ring on the session
  (millimetres, the `TracedOutline.points` frame): fewer than 3 points, a non-finite
  coordinate or an unknown session is a 409/404, and the level, model and symmetry flag are
  left as they were. `Store::set_trace_points` writes the outline column only.
- **The edit is what the tool cuts**: `/to-tool` stores the session's outline, so Save then
  create cuts exactly the hand-edited ring; the UI also adopts the saved ring as the picked
  candidate.
- **Edits belong to the ring that answered**: a fresh trace, a smoothing change, a symmetry
  flip or picking another candidate discards unsaved edits (the hint says so while they are
  dirty).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `ui`: the trace step's outline point editor.
- `backend`: the outline edit endpoint.

## Impact

- `ui/src/lib/{edit.ts,edit.test.ts}` (new), `ui/src/components/TraceStep.svelte`,
  `ui/src/App.svelte`, `ui/src/lib/api.ts`, `nix/ui.nix` (bundle grep).
- `backend/crates/store/src/lib.rs` (migration-free: the outline column already exists),
  `backend/crates/api/src/{trace_api.rs,lib.rs}`.
- `openspec/specs/{ui,backend}/spec.md`.

## Out of scope

- Editing holes (the hole list is drawn, not edited).
- Reordering points or deleting the ring.
- Applying an edit symmetrically, or snapping to the mask edge.
- An axis/handle for the symmetry rule.
