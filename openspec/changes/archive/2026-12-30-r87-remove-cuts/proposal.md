# r87-remove-cuts: remove handles for cuts, and the lists that hold them in view

## Why

The owner could not remove a channel or a finger hole. Both controls exist in the drawer, but
the Board and Tool groups open closed, so their rows and the Clear buttons were hidden; and on
the 2D plane a channel had no remove handle at all, while a pocket did.

## What Changes

- `ui/src/components/LayoutPlane.svelte`: every channel carries a red remove handle below its
  reset handle (`channel-remove-<i>`), wired to a new `onremovechannel` prop.
- `ui/src/components/BinStep.svelte`: Board and Tool open with the bin view (the channel rows,
  the finger-hole rows, Clear channels and Clear holes are visible); the plane's channel
  remove handle calls `removeChannel`.
- Specs: MODIFIED `ui` "The bin view's parameters live in a collapsible drawer" and "A channel
  is drawn on the plane and can be dragged".
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- Drawing finger holes on the plane (they are cut into the pocket; the Tool group lists them).
- Undo for a channel removal beyond the board history it already uses.
