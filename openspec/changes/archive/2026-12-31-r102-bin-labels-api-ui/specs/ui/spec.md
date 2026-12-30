## ADDED Requirements

### Requirement: Labels are edited in the drawer and dragged on the plane

The drawer MUST offer a **Labels** group with add and remove, and per label a text field, a
**Sans**/**Serif** select, a **Raised**/**Engraved** select, and size, depth and rotation
fields. The plane MUST draw each label's text at its anchor and rotation; a drag MUST lock to
the dominant axis on Shift and snap to other objects' lines within 3 mm on Ctrl, drawing a
guide.

#### Scenario: A label is added and edited

- **WHEN** the user presses Add label and types a text
- **THEN** the board carries the label and saves it

#### Scenario: A label drags with the alignment keys

- **WHEN** a label is dragged with Ctrl held near another object's centre line
- **THEN** it snaps to that line and draws a guide
