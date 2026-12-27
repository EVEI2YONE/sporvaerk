## MODIFIED Requirements

### Requirement: One press edits: a point moves, the ring inserts

In Edit mode a press within 16 CSS px of a vertex MUST move that vertex, and otherwise a press
within 10 CSS px of the ring MUST insert a point at the closest point on the nearest edge and
drag it in the same gesture as one history entry and one save. Every edge midpoint MUST carry a
smaller green dot there, and a press on it MUST insert at that exact midpoint. A press farther
from the ring MUST pan the view. Remove mode MUST cut only on a vertex press.

#### Scenario: A press on the ring inserts and drags in one gesture

- **WHEN** the user presses the middle of an edge in Edit mode and drags by (18, 18) CSS px
- **THEN** one point is added there and follows the pointer to where it is released, the ring
  holds one more point, one outline save is posted, and one undo restores the ring

#### Scenario: A press inside the pocket pans the view

- **WHEN** the user presses well inside the ring and drags
- **THEN** the view transform changes, the point count is unchanged and no outline save is made

#### Scenario: A press beside a vertex moves it instead of inserting

- **WHEN** the user presses 6 CSS px along the ring from a vertex in Edit mode
- **THEN** that vertex moves and the point count is unchanged

#### Scenario: A press on a midpoint dot inserts at the midpoint

- **WHEN** the user presses an edge midpoint dot
- **THEN** a point lands exactly at that midpoint, the count rises by one, one outline save is
  posted and one undo restores the ring

#### Scenario: A dot nearest a vertex still inserts at the dot

- **WHEN** the user presses a midpoint dot that sits closer to the press than any vertex
- **THEN** a point is inserted at that dot even though a vertex is inside its own reach

#### Scenario: Remove mode cuts only on a vertex press

- **WHEN** Remove mode is armed and the user presses a point
- **THEN** the point is removed; a press on an edge adds and removes nothing

## ADDED Requirements

### Requirement: The editor marks every edge midpoint in Edit mode

Every edge of the shown ring MUST carry a smaller suggestion dot at its midpoint while Edit mode
is armed — one per edge, 0.62 × the vertex radius, filled `#22c55e`, `pointer-events: none`, with
`data-testid="outline-midpoint-{k}"`. No dot MUST be drawn in Remove mode, and returning to Edit
MUST draw them again.

#### Scenario: A 49-point ring shows 49 dots

- **WHEN** a traced 49-point ring is shown in Edit mode
- **THEN** 49 midpoint dots exist, each at its edge's midpoint and smaller than a vertex node

#### Scenario: Remove mode draws no dots

- **WHEN** the user presses `X` and then `Esc`
- **THEN** the midpoint dots are gone in Remove mode and 49 are drawn again in Edit mode
