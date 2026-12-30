# r84-free-turn-snap: a placed tool turns to any angle and snaps near a quarter turn

## Why

A placed tool could only be turned in 90-degree steps: the plane's turn handle posted a quarter
turn on every press and the layout API refused any other rotation ("not a whole quarter turn").
The owner wants to turn a placed tool by any amount, with a subtle snap when the turn comes
near 0, 90, 180 or 270 degrees.

## The reference frame (the owner's question)

The snap is measured **against the bin**: the placement's rotation is the tool's angle in the
bin's frame, and the targets are 0/90/180/270 of it. The tool's own straightness is a property
of the tool, fixed at trace time (r50) and by the drawer's Straighten (r83), which puts the
outline's long axis exactly on the bin axis at rotation 0. Snapping against the tool's own
outline axis was rejected: it would silently hide a crooked outline, and straightening the
outline later would tilt a placement that had been snapped.

## What Changes

- `sporvaerk-api`: `POST /api/bins/layout` and `POST /api/bins` accept any finite
  `rotation_deg` (normalised into [0, 360)) instead of refusing anything off a quarter turn.
- `ui/src/lib/layout.ts`: `TURN_SNAP_DEG` (7), `snapTurn(deg, toleranceDeg)`, and `halfExtent`
  at any angle (the rotated bounding box).
- `ui/src/components/LayoutPlane.svelte`: the turn handle becomes a drag handle — any angle,
  snap within 7 degrees of a quarter turn (Shift keeps the raw angle), the angle shown in
  degrees while dragging; a click still turns a quarter turn.
- Specs: MODIFIED `ui` "Each placed tool carries its own handles"; MODIFIED `geometry` "A placed
  layout is built from centres the caller names" and "The API builds a bin from a placed
  layout"; MODIFIED `backend` "Stored bins are routes on the HTTP surface".
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- The drawer's Turn field (r83) turns the stored outline, not a placement; it is unchanged.
- Nesting still tries quarter turns only.
