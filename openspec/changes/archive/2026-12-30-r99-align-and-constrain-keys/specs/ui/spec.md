## ADDED Requirements

### Requirement: Shift constrains and Ctrl aligns on the plane

Dragging a tool MUST lock the move to its dominant axis while Shift is held, and MUST line the
tool up with the other objects' notable lines — the other tools' centres, pocket edges and
handles, the channels' centres and the bin's interior edges and centre — while Ctrl (Cmd) is
held, snapping within 3 mm and drawing a guide per snapped axis. Turning MUST snap to 15
degree steps on Shift and to another tool's angle or a quarter turn on Ctrl.

#### Scenario: Shift locks a drag to one axis

- **WHEN** a tool is dragged 20 mm right and 4 mm down with Shift held
- **THEN** it moves only in x

#### Scenario: Ctrl lines two tools' handles up

- **WHEN** the dragged tool's handle is within 3 mm of another tool's handle's y with Ctrl held
- **THEN** the drag snaps to that y and a horizontal guide is drawn at it

#### Scenario: A turn snaps to 15 degree steps on Shift

- **WHEN** the user turns a tool with Shift held
- **THEN** the angle lands on a multiple of 15 degrees
