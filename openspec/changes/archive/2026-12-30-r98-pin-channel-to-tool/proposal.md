# r98-pin-channel-to-tool: a channel can be pinned to a tool

## Why

A finger channel is usually cut to lift one tool. Today moving or turning the tool leaves the
channel where it was, so the two drift apart and the channel has to be re-placed by hand.

## What Changes

- `sporvaerk-core`: `Cut.pinned_to: Option<i64>` (serde default) — the tool a cut is pinned to.
- `sporvaerk-api`: the layout route carries a pinned channel by its tool's resolved shift (and
  turn), and clears a pin whose tool is not on the board.
- `ui`: `carryPinnedChannels(channels, toolId, from, to)`; `BinStep` carries pinned channels on
  a drag, a nudge and an answered placement (fit, margin), frees them when the tool leaves,
  and offers a **Pinned to** select on every channel row.
- Specs: ADDED geometry, backend and ui requirements.

## Out of scope

- Pinning a channel to another channel; a pin to a finger hole.
- A visual link on the plane between a pinned channel and its tool.
