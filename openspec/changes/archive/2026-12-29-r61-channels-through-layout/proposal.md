# r61-channels-through-layout: a bin's finger channels ride through layout and the store

## Why

The geometry cuts bin-level finger channels (`BinSpec.channels`, the `A finger channel is a
bin-level scoop clipped to the interior` requirement), and `POST /api/bins/nest` accepts
them and clamps each centre into the wall keep-out. The hand-placed path — `POST
/api/bins/layout`, the one the UI uses — has no `channels` field, and a stored bin cannot
hold them (`bins` has no channel column, `BinDraft`/`Bin` carry no channels). So a channel
can be computed by the API and never authored, and a reloaded bin loses it.

## What Changes

- Migration 11 → 12: `ALTER TABLE bins ADD COLUMN channels TEXT` (a JSON array of `Cut`).
- `BinDraft` / `Bin` gain `channels: Vec<Cut>`; `create_bin`, `replace_bin`, `row_to_bin`
  and `BIN_COLUMNS` carry it.
- `LayoutRequest` and `BinBody` gain `channels: Vec<Cut>`; `layout_bin` clamps each centre
  into the wall keep-out exactly as `nest_bin` does (`channel_centre_bounds` /
  `clamp_channel_centre`) and passes the list to `BinSpec.channels`; `bin_draft` stores them.
- `ui/src/lib/api.ts`: `BinOptions.channels?: Cut[]`, `BinSaveBody.channels?: Cut[]`;
  `layoutState.ts` `BoardSnapshot` carries channels and `binBody` serialises them.
- `ui/src/lib/layoutState.ts` `channelsSummary` + the drawer's Board group: a **Channels**
  list - a row per channel with its shape and radius/width/height, Remove, **+ Add channel**
  and **Clear channels**; a change posts the board and regenerates the bin.
- Spec delta: geometry's `The API builds a bin from a placed layout` gains channels; ui's
  drawer/board requirement names the list.
- Docs: `docs/manual-testing.md` names the channel fields.

## Out of scope

- Dragging a channel on the 2D plane (its centre is clamped into the keep-out anyway; the
  editor types numbers).
- Channel shape variety beyond what the backend already accepts (all seven shapes are the
  same `Cut` surface; the editor adds a stadium, the legacy scoop).
- Bin-editor undo: its own change.
