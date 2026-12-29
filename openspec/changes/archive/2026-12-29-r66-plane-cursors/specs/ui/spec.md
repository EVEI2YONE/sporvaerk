## ADDED Requirements

### Requirement: The layout plane's cursor names the action under the pointer

While the bin is not generating, the layout plane MUST show the grabbing hand (`grab`) over a
placed tool's pocket and `pointer` over its quarter-turn and remove handles, `default`
elsewhere on the plane, and `grabbing` while a tool is dragged. While the bin generates the
cursor MUST be `default` (a press is ignored then). The cursor MUST come from the element the
pointer is over — the same markup a press hits — and leaving the plane MUST clear it.

#### Scenario: The cursor follows the element under the pointer

- **WHEN** the pointer moves over a pocket, its quarter-turn handle, its remove handle and open
  plane
- **THEN** the cursor reads `grab`, `pointer`, `pointer`, `default` in turn

#### Scenario: The cursor closes while dragging

- **WHEN** the user drags a placed tool and releases it
- **THEN** the cursor is `grabbing` while the drag runs and returns to the target's cursor
  after the release

#### Scenario: A generating bin promises nothing

- **WHEN** the bin is regenerating and the pointer is over a pocket
- **THEN** the cursor is `default`

#### Scenario: Leaving the plane clears the cursor

- **WHEN** the pointer leaves the plane while over a pocket
- **THEN** the cursor is `default`
