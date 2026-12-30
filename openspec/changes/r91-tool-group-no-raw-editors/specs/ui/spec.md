## MODIFIED Requirements

### Requirement: The bin view's parameters live in a collapsible drawer

The bin view MUST render a **Bin settings** drawer on the left of the 2D layout and the 3D
view, collapsing to a narrow rail by one toggle, holding the bin's parameters as collapsible
groups (Tools, Dimensions, Cutout, Base, Board, Tool). Each group's summary MUST state its
resolved value while collapsed, and the drawer MUST NOT show a group's controls while that
group is closed. It MUST NOT carry a textarea of raw outline points, thickness stations or a
depth step.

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

- **WHEN** the user opens the Tool group
- **THEN** it carries the finger-hole list, the Outline turn and straighten controls and a
  read-only thickness line (`2 stations · 13–33 mm · step 0.1 mm`, or that none is set), with
  no stations textarea, no depth step and no outline points editor

#### Scenario: A tool is picked from the drawer's list

- **WHEN** the user presses another tool's row in the Tools group
- **THEN** the bin view opens that tool's board, its row is marked active and the meta line
  names it
