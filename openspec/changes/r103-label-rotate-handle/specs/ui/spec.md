## ADDED Requirements

### Requirement: A label turns on the plane with its own handle

The plane MUST draw a rotate handle on every label. Dragging it MUST turn the label about its
anchor — Shift snaps to 15 degree steps, Ctrl to another tool's or label's angle, a free drag
snaps near a quarter turn — and a click MUST turn it a quarter turn. The turn MUST be posted
to the board.

#### Scenario: A label turns from its handle

- **WHEN** the label handle is dragged with Shift held
- **THEN** the label's rotation lands on a multiple of 15 degrees and the board is saved

#### Scenario: A click turns the label a quarter turn

- **WHEN** the label handle is clicked without dragging
- **THEN** the label's rotation rises by 90 degrees
