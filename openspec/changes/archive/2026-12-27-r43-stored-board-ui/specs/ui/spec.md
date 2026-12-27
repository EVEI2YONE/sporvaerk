## MODIFIED Requirements

### Requirement: Several tools share the layout plane

The board MUST hold a list of placements, show how many tools are on it, and offer a `+ <name>`
control for every stored tool not yet placed. A placed tool MUST be removable from the plane. An
empty board MUST show the placeholder again and MUST delete its stored bin.

#### Scenario: A second tool joins the board

- **WHEN** the user presses `+ tool 2` on a board holding one tool
- **THEN** the plane draws two pockets and one layout request is made with no `grid_x` or `grid_y`

#### Scenario: The last tool leaves the board

- **WHEN** the user removes the only placed tool
- **THEN** no layout request is sent, the stored bin is deleted, the mesh is cleared and the
  placeholder is shown

#### Scenario: A tool already on the board is not added twice

- **WHEN** the user presses `+ <name>` for a tool already placed
- **THEN** the board is unchanged

## ADDED Requirements

### Requirement: Selecting a tool opens its stored bin

Selecting a tool MUST ask `GET /api/bins?tool_id={id}`. With a row, the plane MUST adopt its
grid, placements and options and rebuild the mesh with the grid named. With none it MUST start a
fresh board holding that tool alone. Nothing MUST be written on load.

#### Scenario: A stored bin comes back on reload

- **WHEN** a tool with a stored bin is opened after a reload
- **THEN** the plane shows its placements and grid and the mesh is rebuilt from them, with no
  write request

#### Scenario: A tool with no stored bin starts fresh

- **WHEN** a tool the store has no bin for is opened
- **THEN** the board holds that tool alone at the centre and nothing is written

#### Scenario: Selecting another tool does not merge boards

- **WHEN** the board holds two tools and another tool is selected
- **THEN** the plane shows that tool's own board, not the previous one plus the new tool

### Requirement: A board change is stored about 400 ms after it lands

A committed change MUST `POST /api/bins` the first time and `PUT /api/bins/{id}` afterwards,
about 400 ms after the last change. The board bar MUST report `saving…`, `saved` or `not saved`.
A board identical to the stored row MUST NOT be written again, and a stale write MUST be
dropped.

#### Scenario: A drag stores the board once

- **WHEN** the user drags a placed tool and waits
- **THEN** one `POST /api/bins` follows the layout answer, the bar reads `saved`, and a second
  drag sends `PUT` to the same id

#### Scenario: An unchanged board is not written

- **WHEN** a stored bin is opened and nothing is changed
- **THEN** no `POST` or `PUT` to `/api/bins` is made

### Requirement: New bin discards the board

**New bin** MUST delete the stored row, clear the placements and the mesh and show the
placeholder. With no stored row it MUST only clear the board.

#### Scenario: New bin deletes the stored bin

- **WHEN** the user presses New bin on a saved board
- **THEN** `DELETE /api/bins/{id}` is made, the board is empty and the placeholder is shown
