# Proposal — r10-finger-channels

## Why

A **finger channel** is a scoop that crosses the bin and joins several pockets, so a finger
can lift a tool from a crowded row. It belongs to the bin, not to a tool: it is cut whether
or not the bin holds tools, at the bin's cutout depth (or its own override), clipped to the
bin interior so it never breaches the wall, and — like the finger holes — it can be bevelled.
It is the last feature of the legacy cutter the rebuild lacked.

## What Changes

- **`sporvaerk-geom/src/spec.rs`**: `BinSpec.channels: Vec<FingerHole>` — bin-space
  millimetres, the same frame as the bin layout.
- **`sporvaerk-geom/src/chamfer.rs`**: `clip_to_interior` — a cutter batch intersected with
  the interior prism (`max_depth + 2` from `wall_top_z - max_depth - 1`, the legacy clip).
- **`sporvaerk-geom/src/lib.rs`**: `build_bin` cuts the channels beside the pockets and
  clips them to the interior; a channel's top edge is bevelled too and clipped again.
- **`sporvaerk-core`**: `channel_half_extents` (the editor's cutout footprint: radius for a
  circle/drill, the rotated box for the rectangular family), `channel_centre_bounds`,
  `clamp_channel_centre` — the wall keep-out (inset + clearance + padding).
- **`sporvaerk-api`**: the generate body passes `channels` through; the nest request clamps
  each channel's centre into the wall keep-out before cutting.
- **`checks.backend-smoke`**: a centre channel cuts the bin to 92256.085027 mm³; a channel
  dragged into the wall margin stays watertight.

## Impact

A bin can carry finger channels in all seven shapes. Channel volumes match the legacy
generator exactly, including the wall clip and the channel bevel.
