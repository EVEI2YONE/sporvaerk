## MODIFIED Requirements

### Requirement: A placed layout is built from centres the caller names

`placed_pocket` MUST build a tool's pocket at a caller-named centre and rotation: the outline
is smoothed as its row asks, grown by the fit clearance, rotated about its own bounding centre
by any angle, and translated so the grown pocket's bounding-box centre lands on `(x, y)` in the
bin's layout frame (millimetres from the bin's top-left, y down). The wall inset and the grid
stay the auto-size rule's; the rule lives in `sporvaerk-core`/`sporvaerk-geom`, never in the UI.

#### Scenario: A centred tool lands where it was told

- **WHEN** a 40 × 20 outline with clearance 1 is placed at (42, 21) rotation 0
- **THEN** its grown pocket's bounding-box centre is (42, 21) and the pocket spans 52 × 32 mm

#### Scenario: A quarter turn swaps the extents

- **WHEN** the same outline is placed at rotation 90
- **THEN** the pocket's bounding box is 32 × 52 mm and its centre is still the placed centre

#### Scenario: A free angle turns the pocket

- **WHEN** the same outline is placed at rotation 30
- **THEN** the pocket's bounding box is wider and taller than at rotation 0 and its centre is
  still the placed centre

### Requirement: The API builds a bin from a placed layout

`POST /api/bins/layout` MUST accept the bin options and placements `{ tool_id, x_mm, y_mm,
rotation_deg }`, build each pocket at its placement and return the STL with `x-sporvaerk-grid`,
`-rotations`, `-volume-mm3`, `-triangles`, `-watertight`, `-placements`. With no grid named the
grid is `auto_size` over the pockets and the group is centred in it; a named `grid_x`/`grid_y`
is kept as sent. A rotation is any finite angle, normalised into [0, 360); an outline-free
tool or an unfit grid is 409.

#### Scenario: One placed tool becomes a bin

- **WHEN** a stored 40 × 20 tool is placed at (42, 21) in a 2 × 1 grid
- **THEN** the answer is `model/stl`, grid `2x1`, rotations `id:0`, watertight, with the
  volume and triangle count in the headers

#### Scenario: A bad placement is refused

- **WHEN** the tool has no outline, or the grid is 0, or the grid is unfit
- **THEN** the answer is 409 and no STL is returned

#### Scenario: Two placed tools fit a grid with no grid named

- **WHEN** two stored 40 × 20 tools are placed 44 mm apart with no `grid_x` or `grid_y`
- **THEN** the answer is `model/stl`, grid `3x1`, rotations `a:0,b:0`, watertight, and the
  group is centred in the grid

#### Scenario: A named grid overrides the fit

- **WHEN** the same two placements are sent with `grid_x: 4, grid_y: 1`
- **THEN** the answer is grid `4x1` and the placements are not shifted

#### Scenario: A fit grid too large is refused

- **WHEN** the placed pockets span more than the largest grid the generator accepts
- **THEN** the answer is 409

#### Scenario: Half a grid is refused

- **WHEN** only `grid_x` is sent without `grid_y`
- **THEN** the answer is 409

#### Scenario: A free angle builds a watertight bin

- **WHEN** a stored 40 × 20 tool is placed at rotation 30 in a named grid
- **THEN** the answer is `model/stl`, watertight, and `x-sporvaerk-rotations` carries the angle 30
