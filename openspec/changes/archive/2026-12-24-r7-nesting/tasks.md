# Tasks — r7-nesting

- [x] 1.1 Legacy oracle: `nest_placed_tools([a, b], clearance=1, padding=0, inset=1.6)` on
  two 40 × 20 rectangles → grid 3 × 1, both rotation 0, a x 64.005..104.005, b x
  21.995..61.995, y 11..31.
- [x] 1.2 `geom/src/nest.rs`: `NestTool`, `NestResult`, `NestLayout`, `nest_placed_tools`,
  `section_of`, `layout_spec` + 5 tests.
- [x] 1.3 `POST /api/bins/nest` + 2 tests.
- [x] 1.4 `backend-smoke`: nest two stored outlined tools, assert the 3 × 1 grid and the
  rotations.
- [x] 1.5 Gate green, archived, committed (with r6).

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Legacy two-tool nest | legacy `nest_placed_tools` on two 40 × 20 outlines (clearance 1, padding 0, inset 1.6) | grid 3 × 1, rotation 0 each, a x 64.005..104.005, b x 21.995..61.995, y 11..31 |
| The port matches the layout | `cargo test -p sporvaerk-geom two_tools_nest_into_the_legacy_three_by_one_layout` | same grid, rotations, and pocket bounds (the pocket is the outline grown by 1 mm: 63.005..105.005, 20.995..62.995, 10..32) to 0.01 mm |
| Padding is kept | `cargo test -p sporvaerk-geom nested_pockets_keep_their_padding_and_never_overlap` | grown by 1 mm each, the pockets still do not touch with 2 mm padding |
| Pockets stay in the grid | `cargo test -p sporvaerk-geom every_placed_pocket_stays_inside_its_grid` | three tools, every vertex inside the grid |
| One long tool lays flat | `cargo test -p sporvaerk-geom one_long_tool_lays_flat_and_takes_two_cells` | 60 × 12: rotation 0, grid 2 × 1 |
| API | `cargo test -p sporvaerk-api` | 13 passed; nest returns `model/stl`, grid `3x1`, rotations `a:0,b:0`, watertight; empty list and outline-free tool → 409 |
| Workspace | `cargo test --workspace --locked` | 63 passed (13 api + 15 core + 25 geom + 10 store) |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Gate + smoke | `nix flake check --keep-going -L` | `all checks passed!`; smoke nests two tools into a 3 × 1 bin at rotation 0 each |
