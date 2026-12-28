## MODIFIED Requirements

### Requirement: The HTTP surface is a testable router

`sporvaerk-api` MUST expose `/health`, `GET|POST /api/tools`, `GET|DELETE /api/tools/{id}`,
`POST /api/tools/{id}/name`, `POST /api/tools/{id}/thickness-profile`, the trash routes
`POST /api/tools/{id}/trash`, `POST /api/tools/{id}/restore`, `GET /api/tools?trash=1` and
`POST /api/tools/trash/empty`, with one error type mapped to HTTP statuses. The router MUST
be constructible as a value so tests drive it without binding a socket.

#### Scenario: A tool's whole lifecycle over HTTP

- **WHEN** a tool is created, listed, read and deleted against the in-memory router
- **THEN** the statuses are 201, 200 with one entry, 200 with the tool, 204, and then 404

#### Scenario: The profile response carries the depths

- **WHEN** a profile of a 33 mm and a 13 mm station is posted with step 2.0
- **THEN** the response reports `t_max` 33.0 and depths `[34.0, 24.0]`

#### Scenario: An empty name is refused

- **WHEN** a tool is created with a blank name
- **THEN** the status is 409 and the body names the field

## ADDED Requirements

### Requirement: A tool's name is changeable in place

`sporvaerk-store` MUST change a tool's stored name in place, `POST /api/tools/{id}/name` MUST
store the trimmed name and answer 200 with the updated tool, a blank name MUST be 409, and an
unknown id MUST be 404. A trashed tool MUST rename too.

#### Scenario: A tool is renamed and the list carries the new name

- **WHEN** a stored tool `old` is renamed to `new`, read back from `get_tool` and listed
- **THEN** the id is unchanged and every read carries `new`

#### Scenario: A renamed tool over HTTP keeps its id and trims the name

- **WHEN** `{"name": "  new name  "}` is posted to a stored tool's `/name` route
- **THEN** the answer is 200 with `name` `new name` and the same id, `GET /api/tools` lists
  the new name, a blank name is 409 and an id of 9999 is 404

#### Scenario: A trashed tool's rename shows in the trash list

- **WHEN** a trashed tool is renamed
- **THEN** `list_trashed` carries the new name and `list_tools` is still without it
