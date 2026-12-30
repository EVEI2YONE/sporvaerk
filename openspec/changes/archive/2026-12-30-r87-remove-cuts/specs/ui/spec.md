## MODIFIED Requirements

### Requirement: The bin view's parameters live in a collapsible drawer

The bin view MUST render a **Bin settings** drawer on the left of the 2D layout and the 3D
view, collapsing to a narrow rail by one toggle, holding the bin's parameters as collapsible
groups (Tools, Dimensions, Cutout, Base, Board, Tool). Each group's summary MUST state its
resolved value while collapsed, and the drawer MUST NOT show a group's controls while that
group is closed.

#### Scenario: One toggle collapses the drawer and frees the panes

- **WHEN** the user presses the drawer toggle
- **THEN** the drawer shrinks to a rail with no parameter inputs in it, and the 2D layout and
  3D view take the width the drawer leaves; pressing it again restores the drawer

#### Scenario: A group hides its controls while its summary stays

- **WHEN** the user closes the Cutout group
- **THEN** its fields leave the document, and its summary still reads the depth, clearance
  and chamfer it holds

#### Scenario: The open groups are the parameters that are always relevant

- **WHEN** a tool's bin view opens
- **THEN** Dimensions, Cutout, Base, Board and Tool are open, so the channel rows and the
  finger-hole rows with their remove buttons are in view

#### Scenario: The drawer carries the tool's other parameters

- **WHEN** the user opens the Tool group and saves a thickness profile
- **THEN** the stations save through `/api/tools/{id}/thickness-profile`, the pocket depths
  show, and the group's summary reads the station count

#### Scenario: A tool is picked from the drawer's list

- **WHEN** the user presses another tool's row in the Tools group
- **THEN** the bin view opens that tool's board, its row is marked active and the meta line
  names it

### Requirement: A channel is drawn on the plane and can be dragged

The layout plane MUST draw every channel as its footprint with a grip at its centre and a red
remove handle beside it that takes the channel off the board, drag it clamped to the interior
keep-out (the API's rule), snap it on drop with the clamp last, post the board so the bin is
rebuilt, and nudge the focused channel 0.5 mm (2 mm with Shift) on the arrow keys.

#### Scenario: A channel appears on the plane

- **WHEN** a board has one channel
- **THEN** the plane draws its rectangle at its centre, with `data-testid="channel-0"` and a
  grip point, and the cursor over it is the grabbing hand

#### Scenario: Dragging a channel moves it and the bin follows

- **WHEN** the user drags the channel and releases
- **THEN** the posted channel carries the new centre, clamped into the keep-out, and the bin
  is rebuilt for it

#### Scenario: A channel cannot be dragged into the wall

- **WHEN** a channel is dragged past the interior keep-out edge
- **THEN** its centre stops at the keep-out value for its footprint

#### Scenario: Arrow keys nudge the focused channel

- **WHEN** a channel is focused and an arrow key is pressed
- **THEN** its centre moves 0.5 mm (2 mm with Shift), clamped, and the bin is rebuilt

#### Scenario: A channel is removed from the plane

- **WHEN** the user presses the red remove handle beside a channel
- **THEN** that channel is taken off the board and the bin is rebuilt without it
