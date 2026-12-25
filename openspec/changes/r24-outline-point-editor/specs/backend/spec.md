## ADDED Requirements

### Requirement: A trace's outline can be replaced by hand

`POST /api/traces/{id}/outline` MUST accept `{ points: [{x, y}, …] }` in millimetres in the
trace's own frame and store it as the session's outline, leaving its level, model and symmetry
flag untouched. Fewer than three points or a non-finite coordinate MUST be refused with 409;
an unknown session MUST be 404. The stored ring MUST be what `POST /api/traces/{id}/to-tool`
turns into a tool.

#### Scenario: An edit is stored on the session

- **WHEN** a traced session's outline is posted back with one vertex moved
- **THEN** `GET /api/traces/{id}` answers the edited outline, the same level, model and
  symmetry flag, and `/to-tool` creates a tool whose outline is the edited ring

#### Scenario: Too few points is refused

- **WHEN** two points are posted to `/api/traces/{id}/outline`
- **THEN** the answer is 409 and the stored outline is unchanged

#### Scenario: An unknown session is not found

- **WHEN** an outline is posted to an id with no trace session
- **THEN** the answer is 404
