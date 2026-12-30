# r85-turn-snap-window: the turn snap window shrinks from 7 to 2 degrees

## Why

With the 7-degree window (the legacy app's rule, taken in r84) a drag that started on a quarter
turn could not leave it: every angle up to 7 degrees snapped straight back, so the owner read
the turn handle as stuck at 0 with a 7-degree minimum. The owner is fine with the snap but
wants a small turn to be easy.

## What Changes

- `ui/src/lib/layout.ts`: `TURN_SNAP_DEG` 7 -> 2; `snapTurn` is unchanged otherwise.
- Specs: MODIFIED `ui` "Each placed tool carries its own handles" — the window is 2 degrees.
- Docs: `docs/manual-testing.md` section 4.

## Out of scope

- Shift-for-free, the degree readout, the click-to-quarter-turn and the bin-referenced targets
  all stay as r84 set them.
