# r69-channel-drag: a channel can be dragged on the 2D plane

## Why

Channels are drawn nowhere on the layout plane today (only the tools are), and a channel's
centre is only typed — `channelAtBinCentre` puts it at the grid centre, the API clamps it by
footprint. r61's proposal recorded "dragging a channel on the 2D plane (its centre is clamped
by the API; the editor types numbers)" as out of scope; r66's section closed it as "channels
cannot be dragged yet — D34". This change draws each channel on the plane and drags it.

## What Changes

- `ui/src/lib/layout.ts`: `channelHalfExtent(cut)` (the cut's footprint per `Cut::half_extents`:
  radius for a volumetric shape, the rotated width × height otherwise) and
  `clampChannelCentre(cut, grid, insetMm)` (the API's rule: region = the interior inset
  shrink by the margin; `lo > hi` centres the channel; `snapChannelCentre` for a snap step).
- `ui/src/lib/layoutState.ts`: `nudgeChannel(cut, key, shift, grid, insetMm)` for the arrow
  keys (0.5 mm, 2 mm with Shift — same step as a tool) and `snapAndClampChannel` (snap the
  centre, then clamp; the clamp has the last word, as on a tool drop).
- `ui/src/components/LayoutPlane.svelte`: channels prop; each channel drawn as its shape
  rectangle (width × height, rotated) with the grip at the centre, `data-plane-role="channel"`
  and `data-testid="channel-{i}"`; a pointer drag moves the channel's centre through the
  clamp, arrow keys on the focused channel nudge it, and the parent receives the new list.
- `ui/src/components/BinStep.svelte`: passes `channels` and `onchannel` to the plane; the
  plane drag posts `request('keep')`.
- `ui/src/lib/layout.test.ts` / `layoutState.test.ts`: red-first tests for the footprint,
  the clamp (inside, into the wall, larger than the keep-out), the snap and the nudge.
- Spec delta (ui): a new requirement `A channel is drawn on the plane and can be dragged`.
- `docs/manual-testing.md` §7: a channel is drawn and draggable.

## Out of scope

- Rotating a channel on the plane (a channel's rotation is a shape field, not a handle).
- A channel's resize handles (its width/height fields stay in the Board group).
- Dragging overlapping tools to make room (a channel may sit over a pocket; the geometry
  clips it to the interior).
