# Design — r101-bin-labels-geometry

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | Fonts bundled in the crate via `include_bytes!` | system fonts, SVG text via resvg | the same bytes build everywhere; both faces load |
| 2 | Glyph outlines from `ttf-parser`, quadratics at 6 segments and cubics at 8 | adaptive subdivision | "AB" at 1.4 mm covers 1.2128 mm² |
| 3 | TrueType clockwise outers flipped so the kernel's positive fill treats counters as holes | even-odd fill | before the flip the area was 0; after, 0.5608 for "A", 0.6520 for "B", 1.2128 for "AB" |
| 4 | Text mapped from the layout frame (top-left, y down) to the solid frame (centred, y up) inside `label_rings`, ring order reversed to keep the winding | mapping in `build_bin` only | before the mapping the engraved delta was 0.426 whatever the y; after, the full area |
| 5 | Raised labels unioned into the body **after** the cutter difference, outside the `if !cutters.is_empty()` block | unioning inside it (a bin with no cutters skipped the union: raised delta 0) | raised delta now equals area times depth |
| 6 | Engraved cutter sits at `top_z - depth + 0.01`, raised at `top_z - 0.01` | exact coplanar faces | volume deltas within 35 % of area times depth |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| label solid | probe | "AB" 1.2128 mm² -> 1.2128 mm³ at depth 1 |
| bin deltas | `cargo test -p sporvaerk-geom text` | engraved and raised both match area times depth |
