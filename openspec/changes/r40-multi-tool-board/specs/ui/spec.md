## ADDED Requirements

### Requirement: Several tools share the layout plane

The board MUST hold a list of placements, show how many tools are on it, and offer a
`+ <name>` control for every stored tool that is not yet placed. A placed tool MUST be
removable from the plane. An empty board MUST post nothing and show the placeholder again.

#### Scenario: A second tool joins the board

- **WHEN** the user presses `+ tool 2` on a board holding one tool
- **THEN** the plane draws two pockets and one request is made with no `grid_x` or `grid_y`

#### Scenario: The last tool leaves the board

- **WHEN** the user removes the only placed tool
- **THEN** no request is sent, the mesh is cleared and the placeholder is shown

#### Scenario: A tool already on the board is not added twice

- **WHEN** the user presses `+ <name>` for a tool already placed
- **THEN** the board is unchanged

### Requirement: An added tool fits the grid and a drag keeps it

Adding, removing or pressing Fit grid MUST omit `grid_x`/`grid_y` so the API sizes the grid to
the placed pockets. A drag MUST name the current grid so every placement is honoured as sent. A
quarter turn MUST fit, because a turned pocket can need a wider bin.

#### Scenario: A drag moves only the dragged tool

- **WHEN** the user drags one of two placed tools
- **THEN** one request is made naming the grid, and the other tool's placement is unchanged

#### Scenario: A turn fits a wider grid

- **WHEN** a 95 × 138 pocket at rotation 0 is turned 90 in a 126 mm wide bin
- **THEN** the request carries no grid and the answered grid is wide enough to hold it

### Requirement: The plane draws where the API put the pockets

After every answer the plane MUST take the placements from `x-sporvaerk-placements` and the
grid from `x-sporvaerk-grid`, and clamp drags and turns with `x-sporvaerk-inset-mm`. The
interior keep-out MUST be drawn. A stale answer MUST NOT replace a newer board.

#### Scenario: The answered placements are drawn

- **WHEN** a fit answer carries `x-sporvaerk-placements` shifted from what was posted
- **THEN** the plane draws the pockets at the answered centres, not the posted ones

#### Scenario: The keep-out is visible

- **WHEN** a bin with a stacking lip answers `x-sporvaerk-inset-mm` 2.6
- **THEN** the plane draws the interior keep-out 2.6 mm inside the floor and clamps to it

### Requirement: Each placed tool carries its own handles

Every placed tool MUST have a quarter-turn handle and a remove handle anchored to that tool's
own bounding box, so two tools on one board never share a handle.

#### Scenario: Two tools carry two handle pairs

- **WHEN** two tools are placed side by side
- **THEN** the document has one `rotate-<id>` and one `remove-<id>` per tool, each beside its
  own pocket
