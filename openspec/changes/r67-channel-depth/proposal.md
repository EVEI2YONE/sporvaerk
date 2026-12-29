# r67-channel-depth: a channel's depth override is editable

## Why

A `Cut` carries `depth_override`, and the geometry honours it for a channel as it does for a
finger hole (`cuts::resolve_depth`: cut override > placement override > bin cutout depth,
clamped to the bin). r64's channel editor stopped at shape and size — the r64 proposal
recorded "per-channel depth override in the UI (the API takes it; the editor leaves it
null) — its own change". The layout route also takes a channel's `depth_override` without
checking it: a non-positive value silently becomes the 5 mm floor of `clamp_pocket_depth`,
where the finger-hole route refuses it with 409 (r63).

## What Changes

- `ui/src/lib/layoutState.ts`: `channelWithDepth(channel, depth)` — keeps the centre and
  the shape, sets or clears `depth_override`.
- `ui/src/components/BinStep.svelte` Board group channel row: a **Depth (mm)** field
  (`data-testid="channel-depth"`), empty = the bin's cutout depth; posts the board through
  `request('keep')`.
- `backend/crates/api/src/lib.rs`: `layout_bin` and `nest_bin` refuse a channel whose
  `depth_override` is non-positive or non-finite with 409 (the same rule `set_finger_holes`
  applies).
- Spec delta (ui): the channel-row requirement names the depth field and a scenario.
- Spec delta (geometry): the API's layout requirement names the channel validation.

## Out of scope

- Per-channel chamfer (the bin's `cutout_chamfer` already bevels channels).
- Dragging a channel on the plane (D34, its own change).
- Notch search in a traced outline (D34).
