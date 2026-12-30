# Design — r74-layout-padding

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | `padding` is a millimetre float, default 0, on `LayoutRequest`, `BinBody`, `BinForToolQuery` and `BinDraft` | a boolean or a preset chip (the legacy control is a 0.5 mm slider) | red: `POST /api/bins/layout` with padding 5 fits 3x1 where padding 0 fits 2x1 |
| 2 | The fit passes padding straight to `auto_size(w, h, inset, padding)` (`+ 2 × padding` in the span) | adding padding to the inset (it is not the wall rule) | `auto_size` already takes the argument; the fit grid grows with it |
| 3 | The layout channel keep-out is `inset + clearance + padding`, the same margin the nest route uses | keep-out on `inset` only (a channel could enter the padding rib) | red: a channel at the wall edge cuts a different volume at padding 0 and 5 |
| 4 | A named grid honours its placements as sent; padding only sizes the fit and the channel keep-out | refusing a placement closer than padding to the wall (a drag would 409, and the board's fit-vs-keep rule says named placements are exact) | `a_stored_bin_rebuilds_the_same_stl` still rebuilds the same STL with padding 2 |
| 5 | Negative or non-finite padding is 409 on layout, nest and the stored-bin routes | clamping to 0 (a silent change of the caller's number) | red: layout and nest with padding -1 answer 409 |
| 6 | Stored bins gain `padding` by migration 12 -> 13 with `DEFAULT 0`; the column is read last so existing indices stay | rebuilding the bins table (needless) | store tests: an old-schema DB migrates to `MIGRATIONS.len()`; a stored bin with padding 2 reads 2 back |
| 7 | The Padding slider sits in the Cutout group after Clearance, 0–10 mm step 0.5 (legacy range); the cutout summary appends ` · padding N mm` only when N > 0 | changing the summary unconditionally (the spec's three-part summary scenario at padding 0) | `cutoutSummary(20, 1, 0)` unchanged; `cutoutSummary(20, 1, 0, 2)` ends `· padding 2 mm` |
| 8 | Padding is part of the undoable board snapshot and the stored body | a transient option (undo or reload would drop it) | `binBody` carries `padding`; `sameBoard`/`sameBoardState` see a padding change |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first | see tasks.md | |
