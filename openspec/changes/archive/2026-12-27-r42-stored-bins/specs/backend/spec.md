## ADDED Requirements

### Requirement: A bin is stored with its grid, options and placements

The store MUST persist a bin — name, grid, height units, magnets, stacking lip, cutout depth,
clearance, chamfer, and its placements in order (`tool_id, x_mm, y_mm, rotation_deg`) — in a
`bins` table added by a migration. `create_bin`, `get_bin`, `list_bins`, `replace_bin` and
`delete_bin` MUST round-trip it; a missing id MUST be `StoreError::NotFound(id)`.

#### Scenario: A bin round trips

- **WHEN** a bin with two placements is created, read back, replaced with one placement and
  listed
- **THEN** the placements come back in the order written, the replacement keeps the id, and a
  deleted bin is `NotFound`

#### Scenario: Listing filters by tool

- **WHEN** a bin holds tool b and `list_bins(Some(a))` is asked for a tool that left the board
- **THEN** the list is empty

### Requirement: Deleting a tool drops its placement from stored bins

Deleting a tool MUST remove that tool's placement from every stored bin. A bin left with no
placements MUST be deleted.

#### Scenario: A tool leaves a two-tool bin

- **WHEN** tool a is deleted and stored bins hold (a, b) and (a)
- **THEN** the first bin keeps b alone and the second bin is gone

### Requirement: Stored bins are routes on the HTTP surface

`sporvaerk-api` MUST expose `GET|POST /api/bins`, `GET|DELETE|PUT /api/bins/{id}`, with
`GET /api/bins?tool_id=N` filtering by a placed tool. A body MUST name a positive, fitting
grid, carry at least one placement and give each rotation as a whole quarter turn — each
refusal MUST be 409; an unknown bin id MUST be 404.

#### Scenario: A bin is stored, read, replaced and deleted

- **WHEN** a bin is posted, read, filtered by tool, replaced and deleted against the router
- **THEN** the statuses are 201, 200, one entry, 200 with the new grid, 204, and then 404

#### Scenario: A bad bin body is refused

- **WHEN** placements are empty, the grid is 0, the rotation is 45, or no grid is named
- **THEN** each is 409

### Requirement: A stored bin rebuilds the same STL

A stored bin's grid, options and placements posted back to `POST /api/bins/layout` MUST answer
the same `x-sporvaerk-volume-mm3`, `-triangles` and `-grid` as the original layout did.

#### Scenario: The round trip proves the stored bin

- **WHEN** a stored bin is replayed through `/api/bins/layout`
- **THEN** its volume, triangle count and grid equal the first answer's
