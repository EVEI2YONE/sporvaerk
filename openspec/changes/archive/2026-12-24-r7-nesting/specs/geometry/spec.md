# geometry spec delta — r7

## ADDED Requirements

### Requirement: Several tools nest into one bin the auto-size rule packs them into

`nest_placed_tools` MUST place each tool's pocket in the smallest grid the auto-size rule
allows: largest pocket first, the four quarter turns tried, contact positions and a 2 mm
lattice scanned, a 0.1 mm polish, the layout centred in the grid, and no two pockets closer
than the padding (a candidate is rejected when its footprint — the pocket grown by half the
padding — intersects a placed footprint). Results MUST come back in input order with the
quarter turn each was placed at.

#### Scenario: Two tools match the legacy layout

- **WHEN** two 40 × 20 outlines (clearance 1, padding 0, inset 1.6) are nested
- **THEN** the grid is 3 × 1, both tools are at rotation 0, and their pockets span
  63.005..105.005 and 20.995..62.995 mm in x and 10..32 mm in y

#### Scenario: Padding is honoured

- **WHEN** the same tools are nested with 2 mm padding
- **THEN** each pocket grown by 1 mm still does not intersect the other

#### Scenario: Every pocket stays inside the grid

- **WHEN** three 40 × 20 tools are nested
- **THEN** every pocket vertex lies inside the grid and no result is missing

#### Scenario: The smallest cell count wins

- **WHEN** one 60 × 12 tool is nested
- **THEN** it stays at rotation 0 in a 2 × 1 grid (a turn would not reduce the cell count)

### Requirement: The API nests stored tools into one bin

`POST /api/bins/nest` MUST accept a list of stored tool ids and the bin options, nest their
outlines, build the bin and return a binary STL with `x-sporvaerk-grid` and
`x-sporvaerk-rotations`. An empty list or a tool without an outline MUST be refused with 409.

#### Scenario: Two stored tools nest into a 3 × 1 bin

- **WHEN** two stored 40 × 20 outlined tools are nested
- **THEN** the response is `model/stl`, grid `3x1`, rotations `a:0,b:0`, watertight, with a
  binary STL body

#### Scenario: Nothing to nest is refused

- **WHEN** the list is empty, or a tool has no outline
- **THEN** the response is 409
