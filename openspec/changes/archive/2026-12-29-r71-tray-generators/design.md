# Design — r71-tray-generators

| # | Decision | Options rejected | Falsifier / measurement |
| --- | --- | --- | --- |
| 1 | Build the tray with **this tree's own bin kernel** (`geom::build_bin`: solid interior, stacking lip, no magnets) instead of driving SolidCraft + the Gridfinity plugin | porting the SolidCraft script/plugin install path (a CAD binary, a plugin zip and an approval hash to carry, and the tree has no STEP writer or `.sc` format); a new Gridfinity mesher (the shell already matches the spec: 42 mm grid, 7 mm unit, 4.75 mm base, lip) | `the_bin_stl_is_watertight_at_the_outer_size`: 60×20 tool in a 3×1 tray → watertight STL, outer 125.5 × 41.5 mm (= 42·3−0.5, 42·1−0.5) |
| 2 | Reuse the **foam sheet's shelf packer** (`foam::plan`) for the placement, with the bin's interior as the drawer and the lip margin as the margin | a second packer (the legacy `outline2tray` already delegated to the foam planner) | `smallest_bin_is_chosen_and_rotated_to_fit`: a 100×40 outline (100.8×40.8 buffered) → cells (2,3) with rotation 90, the legacy fixture's numbers |
| 3 | Height units `max(2, ceil((tool_depth + min_floor) / 7))`, ≤ 20; `max(2, …)` because the plugin's minimum is 2 | `ceil(depth/7)` without the floor (a pocket with no floor under it) | `height_units_cover_depth_plus_floor`: (12,3)→3, (20,3)→4, (4,3)→2, (140,3) and (0,3) refused |
| 4 | `--cells` forces a size and a bin that cannot hold the outlines is a **409 naming the bin**, not a silent fallback | falling back to the auto-sized bin (hides a bad request) | `a_tool_too_large_for_a_forced_bin_is_refused` (200×80 in 1×1) |
| 5 | tray2foam is a **manifest re-read into the `foam` sheet**: panel = the bin's outer footprint, pocket = the tray pocket's SVG shifted by the lip margin, bbox agreement within 0.05 mm, `--foam` must exceed the tool depth, `cut.base_mm = foam − depth` | re-deriving the tray geometry from the tools (two sources of truth); reusing the tray's internal pocket bbox without the margin (a pocket off by the margin) | `sheet_panel_is_the_bin_footprint_and_pockets_are_shifted_by_the_margin`, `foam_no_thicker_than_the_pocket_is_refused`, `a_manifest_that_disagrees_with_its_pocket_svg_is_refused` |
| 6 | A thin base (< 10 mm) is **allowed and recorded** (`cut.base_mm`), not refused | refusing a usable sheet | `a_thin_base_is_allowed_and_recorded`: 12 mm depth in 15 mm foam → base 3.0 |
| 7 | The UI is a **`tray` view** reached from the home bar and the header stops, with Plan tray (STL + per-pocket SVG) and then Build foam sheet (DXF/SVG + base note) | a modal in BinStep (a tray is not a bin layout) | browser proof: home bar → tray → plan → summary + links; unit checks in `nav.test` |

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Parity tests | `cargo test -p sporvaerk-api --lib tray` | 9 passed |
| tray2foam tests | `cargo test -p sporvaerk-api --lib tray2foam` | 10 passed |
| Whole API suite | `cargo test -p sporvaerk-api --lib` | 91 passed, 0 failed |
| UI | `pnpm check`, `pnpm test` | 0 errors 0 warnings; 20 files / 259 passed |
