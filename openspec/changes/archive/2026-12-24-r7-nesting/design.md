# Design — r7-nesting

## Decisions

| # | Decision | Rejected | Falsifier |
| --- | --- | --- | --- |
| 1 | One greedy pass, exactly the legacy `nest_placed_tools`: largest pocket first, four quarter turns, contact positions + 2 mm lattice, 0.1 mm polish, centred at the end | optimal packing (next-fit/branch-and-bound: slower, and the legacy numbers would stop being an oracle) | `two_tools_nest_into_the_legacy_three_by_one_layout`: exactly the legacy 3 × 1 grid and both rotations 0 |
| 2 | No overlap via the **footprint** = pocket grown by `padding / 2`: each tool carries half the padding, so a legal pair is at least `padding` apart | growing by the full padding (each would need twice the gap) | `nested_pockets_keep_their_padding_and_never_overlap` (grown by 1 mm, the two pockets still do not touch with 2 mm padding) |
| 3 | The bin's grid comes from the same `core::auto_size` rule the single-tool path uses (inset from the lip, `0.5` margin) | a second size rule in the packer | the grid in the legacy case is 3 × 1, `auto_size` given the group's 86 × 22 span at inset 1.6 |
| 4 | A tool is rotated about its vertices' mean (the bin editor's rotation handle) and normalised to the origin before placement | rotating about the bounding box centre (differs for an irregular outline) | the legacy result positions match to 0.01 mm for the symmetric case; rotation is a quarter turn about the mean |
| 5 | The pocket frame the packer works in is the section (x right, y up); the API output flips y with `grid_h − y` into the layout frame | using the layout frame throughout (the rotation and the contact maths are simpler in the section frame) | the legacy y values 11..31 reproduce as the layout y, i.e. 42 − 31 .. 42 − 11 for a 1-cell-tall grid at the same offset (y 11..31 here — the row is centred) |
| 6 | `POST /api/bins/nest` reports `x-sporvaerk-rotations` as `id:angle` pairs | hiding the rotation in the body (the STL headers already carry the grid) | the API test asserts `{a}:0,{b}:0` |

## Out of scope this change

The legacy **container-size optimiser** (`optimise_placed_tools`, wide/tall scans with a
placement budget): it asks for the smallest bin across two orientations, whereas this change
packs into whatever the auto-size rule gives. Finger-hole footprints in the packer and a
per-tool depth override supplied at nest time are also out.
