# r74-layout-padding: the layout routes take padding, and the drawer offers it

## Why

The drawer's Padding slider (the legacy sidebar's 0–10 mm control) had nowhere to go: the
layout route ignored padding and a stored bin had no field for it. Add it end to end so a
bin can keep material between its pockets and to its wall.

## What Changes

- `sporvaerk-api`: `LayoutRequest` and `BinBody` take `padding` (mm, default 0);
  `BinForToolQuery` takes `padding`; the layout fit passes it to `auto_size`, the layout
  channel keep-out becomes `inset + clearance + padding`, and a negative or non-finite
  padding answers 409 on the layout, nest and stored-bin routes.
- `sporvaerk-store`: migration 12 -> 13 adds `bins.padding` (default 0); `BinDraft`/`Bin`
  carry it and `create_bin`/`replace_bin`/`get_bin`/`list_bins` round-trip it.
- `ui`: `PADDING_RANGE` (0–10 mm, step 0.5), a Padding slider in the Cutout group, the
  padding in the cutout summary when above zero, and `padding` in the layout request and the
  stored board (`BoardSnapshot`, `binBody`, `sameBoard`, `sameBoardState`, undo/redo).
- Specs: ADDED `geometry` requirement "The layout routes keep the requested padding";
  ADDED `backend` requirement "A stored bin keeps its padding"; ADDED `ui` requirement
  "Padding is a millimetre slider in the Cutout group".
- Docs: `docs/manual-testing.md` §4.

## Out of scope

- A padding keep-out on hand placements (named grids honour placements as sent; padding
  sizes the fit and the channel keep-out).
- The Nest tools button and the Optimise orientation group.
