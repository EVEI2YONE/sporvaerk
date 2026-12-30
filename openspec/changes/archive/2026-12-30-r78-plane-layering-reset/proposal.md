# r78-plane-layering-reset: channels above the tools, and a reset for a moved element

## Why

On the layout plane the channels are drawn before the placed tools, so a pocket paints over a
channel and takes the pointer: where a channel overlaps a tool, dragging grabs the tool. The
owner wants the channel to win there. The owner also wants to put an element back where it
was before an accidental move.

## What Changes

- `ui/src/components/LayoutPlane.svelte`: the channels render after the placed tools (so they
  paint above and win the pointer on an overlap); a reset handle (`reset-<tool_id>` on a tool,
  `channel-reset-<i>` on a channel) appears while the element remembers the position it had
  before its last move (a drag, a turn or an arrow-nudge burst) and puts it back.
- `ui/src/lib/reset.ts` (new): `rememberMove`, `rememberNudge`, `forget`, `prune` — the pure
  bookkeeping of the remembered position.
- `ui/src/lib/layout.ts`: `PlaneTarget` gains `reset`; `planeCursor` names it `pointer`.
- Specs: ADDED `ui` "Channels sit above the pockets" and "A moved element can be reset to
  where it was".
- Docs: `docs/manual-testing.md` §4.

## Out of scope

- The drawer's board Undo/Redo (unchanged).
- The channel rows in the drawer.
