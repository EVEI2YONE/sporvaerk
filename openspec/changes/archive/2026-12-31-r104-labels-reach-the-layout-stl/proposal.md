# r104-labels-reach-the-layout-stl: labels on the route the UI uses

## Why

Verifying the open issues showed the labels landed on `NestRequest`/`nest_bin`, not on
`LayoutRequest`/`layout_bin` — the route the board's STL comes from — and the UI's `options()`
never sent them. Labels were stored but never cut.

## What Changes

- API: `LayoutRequest.labels`, the layout route's `BinSpec` carries them; removed from
  `NestRequest`/`nest_bin` where they did nothing.
- UI: `BinOptions.labels`; `options()` includes the board's labels.
- Test: `a_layout_label_reaches_the_stl` compares the volume header with no label, a raised
  label and an engraved label.
- `backend/crates/geom/fonts/LICENSE`: the DejaVu licence text.

## Out of scope

- `/api/tools/{id}/bin` (the first single-tool preview) still builds without labels.
