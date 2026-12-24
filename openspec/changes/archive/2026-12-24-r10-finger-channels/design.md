# Design — r10-finger-channels

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | A channel is a **bin-level** `FingerHole` list on the spec, cut with the same seven cutters as a finger hole | a per-tool hole list (a channel joins several pockets and belongs to the bin) | `a_channel_is_cut_even_with_no_pockets`: a channel cuts an empty bin to 92256.085027 mm³ |
| 2 | The channel cutter is **intersected with the interior prism** (`max_depth + 2` from `wall_top_z - max_depth - 1`) | clipping the cross-section before extrude (the prism already carries the z span, and the legacy clips the solid) | `a_channel_never_breaches_the_wall`: a drill at x = 2 cuts to 93011.178864 mm³, the legacy clip |
| 3 | The channel's **bevel** is cut with the same finger-hole bevel and clipped again | skipping the bevel (the legacy bevels the channel's top edge like its holes) | `a_channel_is_bevelled_and_clipped_too`: 92245.640536 mm³ at 0.8 mm |
| 4 | The **nest** endpoint clamps each channel's centre to the wall keep-out (`inset + clearance + padding`) | leaving it at its stored millimetres (nest and optimise move the tools and may choose a smaller grid) | `channel_half_extents` + `clamp_channel_centre` tests: a drill at x = 2 is pulled to 7.6; a channel wider than the keep-out is centred |
| 5 | The channel's footprint is the editor's: radius for a circle or a drill, the rotated box of width × height otherwise | the outline's own area (a channel is not a traced polygon) | `a_channel_footprint_is_its_radius_or_its_rotated_box` (24 × 10 stadium → (12, 5); 90° swap; 45° square) |

## Out of scope

Wiring channels into the UI editor, and counting a channel's footprint in the auto-size grid.
