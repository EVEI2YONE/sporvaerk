## ADDED Requirements

### Requirement: A placed layout is built from centres the caller names

`placed_pocket` MUST build a tool's pocket at a caller-named centre and quarter turn: the tool's
outline is smoothed as its row asks, grown by the fit clearance, rotated about its own bounding
centre, and translated so the grown pocket's bounding-box centre lands on `(x, y)` in the bin's
layout frame (millimetres from the bin's top-left, y down). The wall inset and the grid stay the
auto-size rule's; the rule lives in `sporvaerk-core`/`sporvaerk-geom`, never in the UI.

#### Scenario: A centred tool lands where it was told

- **WHEN** a 40 × 20 outline with clearance 1 is placed at (42, 21) rotation 0
- **THEN** its grown pocket's bounding-box centre is (42, 21) and the pocket spans 52 × 32 mm

#### Scenario: A quarter turn swaps the extents

- **WHEN** the same outline is placed at rotation 90
- **THEN** the pocket's bounding box is 32 × 52 mm and its centre is still the placed centre

### Requirement: The API builds a bin from a placed layout

`POST /api/bins/layout` MUST accept the bin options and a list of placements
`{ tool_id, x_mm, y_mm, rotation_deg }`, build every pocket at its placement, and return the
binary STL with `x-sporvaerk-grid`, `x-sporvaerk-rotations`, `-volume-mm3`, `-triangles` and
`-watertight`. A placement whose rotation is not a whole quarter turn, whose tool has no
outline, or whose grid does not fit MUST be refused with 409.

#### Scenario: One placed tool becomes a bin

- **WHEN** a stored 40 × 20 tool is placed at (42, 21) in a 2 × 1 grid
- **THEN** the answer is `model/stl`, grid `2x1`, rotations `id:0`, watertight, with the
  volume and triangle count in the headers

#### Scenario: A bad placement is refused

- **WHEN** the rotation is 45, or the tool has no outline, or the grid is 0
- **THEN** the answer is 409 and no STL is returned
