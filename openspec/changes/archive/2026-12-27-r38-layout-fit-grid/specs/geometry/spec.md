## MODIFIED Requirements

### Requirement: The API builds a bin from a placed layout

`POST /api/bins/layout` MUST accept the bin options and a list of placements
`{ tool_id, x_mm, y_mm, rotation_deg }`, build every pocket at its placement, and return the
binary STL with `x-sporvaerk-grid`, `x-sporvaerk-rotations`, `-volume-mm3`, `-triangles`,
`-watertight` and `-placements`. With no grid named the grid is `auto_size` over the placed
pockets' bounds and the group is centred in it; a named `grid_x`/`grid_y` is honoured as sent.
A placement whose rotation is not a whole quarter turn, whose tool has no outline, or whose
grid does not fit MUST be refused with 409.

#### Scenario: One placed tool becomes a bin

- **WHEN** a stored 40 × 20 tool is placed at (42, 21) in a 2 × 1 grid
- **THEN** the answer is `model/stl`, grid `2x1`, rotations `id:0`, watertight, with the
  volume and triangle count in the headers

#### Scenario: A bad placement is refused

- **WHEN** the rotation is 45, or the tool has no outline, or the grid is 0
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

## ADDED Requirements

### Requirement: A placed layout answer names where every pocket landed

Every `POST /api/bins/layout` answer MUST carry
`x-sporvaerk-placements: id:x_mm:y_mm:rot,…` in input order: the placements after any fit
centring, unchanged when the caller named the grid.

#### Scenario: The answered placements are the ones the pockets were cut at

- **WHEN** a fit centred a group whose centre was 1 mm right of the grid's centre
- **THEN** `x-sporvaerk-placements` carries each tool's id, its centre shifted by −1 mm in x
  and its quarter turn

#### Scenario: A named grid leaves the placements alone

- **WHEN** a placed layout is sent with an explicit grid
- **THEN** `x-sporvaerk-placements` repeats the caller's centres and turns
