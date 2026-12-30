## MODIFIED Requirements

### Requirement: Each placed tool carries its own handles

Every placed tool MUST have a turn handle and a remove handle anchored to that tool's own
bounding box, so two tools on one board never share a handle. Dragging the turn handle MUST
turn the tool to any angle, snapping to the nearest quarter turn (0, 90, 180, 270 degrees)
within 7 degrees of it unless Shift is held, and MUST show the angle in degrees while the drag
runs. A click on the handle MUST turn it a quarter turn.

#### Scenario: Two tools carry two handle pairs

- **WHEN** two tools are placed side by side
- **THEN** the document has one `rotate-<id>` and one `remove-<id>` per tool, each beside its
  own pocket

#### Scenario: A turn handle drags to any angle

- **WHEN** the user drags a placed tool's turn handle to 37 degrees from where it began
- **THEN** the placement's rotation is 37 degrees and the pocket is drawn turned by it

#### Scenario: A turn snaps inside the 7-degree window

- **WHEN** the dragged turn comes to 88 degrees
- **THEN** the rotation is 90 degrees; at 82 degrees it stays 82; with Shift held 88 stays 88

#### Scenario: The turn reads out in degrees while dragging

- **WHEN** the user drags the turn handle
- **THEN** the plane shows the rotation in whole degrees (e.g. `90°`) until the pointer is released

#### Scenario: A click on the turn handle turns a quarter turn

- **WHEN** the user presses and releases the turn handle without moving
- **THEN** the tool turns 90 degrees
