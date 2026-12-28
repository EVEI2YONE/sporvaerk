## MODIFIED Requirements

### Requirement: Storage is SQLite with versioned migrations

`sporvaerk-store` MUST persist tools and their thickness stations in SQLite, with the schema
owned by an ordered migration list tracked in `PRAGMA user_version`. Opening a store twice
MUST apply nothing the second time, a missing tool MUST be a typed `NotFound` error, and
deleting a tool MUST delete its stations. A trashed tool MUST leave `list_tools` and keep its
row, addressable by `get_tool`.

#### Scenario: A tool round trips

- **WHEN** a tool is created with a name and thickness and read back from a reopened file
- **THEN** the name, thickness and version are the ones written

#### Scenario: Stations are replaced, not appended

- **WHEN** a tool's stations are replaced twice
- **THEN** only the second set is stored, in order

#### Scenario: A missing tool is not a sqlite error

- **WHEN** a tool id that does not exist is read
- **THEN** the result is `StoreError::NotFound(id)`

#### Scenario: A trashed tool waits in the trash until restored

- **WHEN** a tool is trashed, listed and restored
- **THEN** it leaves `list_tools`, appears in `list_trashed`, `get_tool` still reads it, and
  restoring puts it back in `list_tools`

#### Scenario: Trashing keeps a stored bin, purging prunes it

- **WHEN** a tool with a stored bin is trashed and then purged by `empty_trash`
- **THEN** the bin still holds its placement after the trash, and is gone after the purge

### Requirement: The HTTP surface is a testable router

`sporvaerk-api` MUST expose `/health`, `GET|POST /api/tools`, `GET|DELETE /api/tools/{id}`,
`POST /api/tools/{id}/thickness-profile`, the trash routes `POST /api/tools/{id}/trash`,
`POST /api/tools/{id}/restore`, `GET /api/tools?trash=1` and `POST /api/tools/trash/empty`,
with one error type mapped to HTTP statuses. The router MUST be constructible as a value so
tests drive it without binding a socket.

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

### Requirement: A tool is trashed, restored and purged over HTTP

`POST /api/tools/{id}/trash` MUST answer 204 and hide the tool from `GET /api/tools` while
`GET /api/tools?trash=1` lists it; `POST /api/tools/{id}/restore` MUST answer 204 and return
it; an unknown id MUST be 404. `DELETE /api/tools/{id}` MUST stay the permanent purge and
`POST /api/tools/trash/empty` MUST purge every trashed tool and answer `{"purged": n}`.

#### Scenario: Trash, restore and purge round trip

- **WHEN** a tool is trashed, listed as active and listed as trash, restored, then trashed and
  deleted
- **THEN** the active list loses it, the trash list holds it, restore brings it back, and the
  delete answers 204 with a 404 on the next read

#### Scenario: Emptying the trash answers the count

- **WHEN** two tools are trashed and the trash is emptied
- **THEN** the answer is 200 with `purged` 2 and only the untrashed tool remains active

#### Scenario: An unknown tool id is 404 on the trash and restore routes

- **WHEN** trash and restore are posted for an id that does not exist
- **THEN** both answer 404
