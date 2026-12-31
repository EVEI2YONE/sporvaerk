# Design — r104-labels-reach-the-layout-stl

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Labels belong on the layout route (the board's STL) | keeping them on the nest route | `a_layout_label_reaches_the_stl`: raised volume up, engraved volume down |
| 2 | The UI sends labels in `options()` like channels | a separate body field | `options()` includes `labels` |
| 3 | The font licence ships beside the fonts | a note in the README | `fonts/LICENSE` present (8816 bytes, Bitstream Vera + DejaVu) |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | code read | `LayoutRequest` had no `labels`; `labels: body.labels.clone()` sat in `nest_bin` |
| After | `cargo test -p sporvaerk-api a_layout_label` | 1 passed |
