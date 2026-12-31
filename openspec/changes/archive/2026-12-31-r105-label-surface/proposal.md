# r105-label-surface: the surface a label stands on

## Why

On a bin with a stacking lip the lip rises 4.4 mm above `wall_top_z`, so labels placed at the
wall top were buried (raised added nothing, engraved cut only the lip's hairline). On a plain
bin a leftover 0.6 mm sink from an earlier experiment made raised labels stick out 0.6 mm
short.

## What Changes

- `lib.rs`: `label_top_z` = wall top + lip height when the lip is on; the label's surface is
  the tray floor when its anchor is inside the interior rect, else that top.
- `text.rs`: `label_at` rewritten — 0.05 mm overlap, visible size = depth, both modes.
- Specs: MODIFIED geometry requirement.

## Out of scope

- A label on the rim of a lipped bin still hangs over the lip's inner air; the floor is the
  usable surface there.
