## MODIFIED Requirements

### Requirement: The bin view's parameters live in a collapsible drawer

The bin view MUST render a **Bin settings** drawer on the left of the 2D layout and the 3D
view, collapsing to a narrow rail by one toggle, holding the bin's parameters as collapsible
groups (Tools, Dimensions, Cutout, Base, Board, Tool). Each group's summary MUST state its
resolved value while collapsed, and the drawer MUST NOT show a group's controls while that
group is closed.

The Tool group MUST list the selected tool's finger holes with a radius field and a remove
button per hole, offer **+ Add notch** and **Clear holes**, and post a change through
`POST /api/tools/{id}/finger-holes` before the bin is regenerated.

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
- **THEN** Dimensions, Cutout and Base are open and Board and Tool are closed

#### Scenario: The drawer carries the tool's other parameters

- **WHEN** the user opens the Tool group and saves a thickness profile
- **THEN** the stations save through `/api/tools/{id}/thickness-profile`, the pocket depths
  show, and the group's summary reads the station count

#### Scenario: A tool is picked from the drawer's list

- **WHEN** the user presses another tool's row in the Tools group
- **THEN** the bin view opens that tool's board, its row is marked active and the meta line
  names it

#### Scenario: A finger hole is added from the Tool group

- **WHEN** the user presses **+ Add notch** in the Tool group
- **THEN** a 44 × 26 mm stadium is posted through `/api/tools/{id}/finger-holes`, the hole
  appears in the list, and the bin is regenerated so its volume drops by the notch's cut

#### Scenario: A hole is removed from the Tool group

- **WHEN** the user presses the remove button on a hole
- **THEN** the holes left are posted, and with none left the bin is regenerated without it
