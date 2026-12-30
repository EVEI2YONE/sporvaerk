## MODIFIED Requirements

### Requirement: Stored bins are routes on the HTTP surface

`sporvaerk-api` MUST expose `GET|POST /api/bins`, `GET|DELETE|PUT /api/bins/{id}`, with
`GET /api/bins?tool_id=N` filtering by a placed tool. A body MUST name a positive, fitting
grid, carry at least one placement and give each rotation as any finite angle, stored
normalised into [0, 360) — each refusal MUST be 409; an unknown bin id MUST be 404.

#### Scenario: A bin is stored, read, replaced and deleted

- **WHEN** a bin is posted, read, filtered by tool, replaced and deleted against the router
- **THEN** the statuses are 201, 200, one entry, 200 with the new grid, 204, and then 404

#### Scenario: A bad bin body is refused

- **WHEN** placements are empty, the grid is 0, or no grid is named
- **THEN** each is 409

#### Scenario: A stored bin keeps a free angle

- **WHEN** a bin is posted with a placement at rotation 30
- **THEN** the stored bin reads back rotation 30
