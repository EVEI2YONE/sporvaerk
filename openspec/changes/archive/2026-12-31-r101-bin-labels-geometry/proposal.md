# r101-bin-labels-geometry: bin labels in the geometry

## Why

The owner asked for labels on bins again — raised and engraved text on the surface they sit
on, in a sans and a serif face. Nothing in the Rust branch carried the legacy label feature.

## What Changes

- `sporvaerk-geom/fonts/`: DejaVu Sans Bold and DejaVu Serif Bold bundled (licence pending).
- `sporvaerk-geom/src/text.rs`: glyph outlines via `ttf-parser` (0.25), curve flattening,
  advance layout, winding normalisation, anchor centring and rotation, layout-to-solid frame
  mapping, extrusion, raised/engraved placement at `wall_top_z`.
- `spec.rs`: `Label`, `LabelFamily`, `LabelMode`, `BinSpec.labels`.
- `lib.rs`: `build_bin` unions raised labels into the body after the cut difference and adds
  engraved labels to the cutters.
- Specs: ADDED geometry requirement.

## Out of scope

- API: labels on the bin body and the layout request, validation, storage column.
- UI: the Labels group, plane rendering, drag / rotate / align.
