## MODIFIED Requirements

### Requirement: The UI generates a bin and shows what the API proved

The UI MUST let the user generate the selected tool's bin with height units, cutout depth,
clearance, top chamfer, stacking lip and magnets; MUST show the volume, triangle count, grid
and watertightness from the response headers; MUST offer the STL for download; and MUST
render the same mesh in 3D. It MUST NOT compute any of those values itself.

#### Scenario: Generate, download and look at the bin

- **WHEN** a tool with an outline generates a bin
- **THEN** the panel shows the headers the API returned, the STL link downloads that mesh,
  and the 3D view draws it fitted to its bounding box

## ADDED Requirements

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
- **THEN** Dimensions, Cutout and Base are open and Board and Tool are closed

#### Scenario: The drawer carries the tool's other parameters

- **WHEN** the user opens the Tool group and saves a thickness profile
- **THEN** the stations save through `/api/tools/{id}/thickness-profile`, the pocket depths
  show, and the group's summary reads the station count

#### Scenario: A tool is picked from the drawer's list

- **WHEN** the user presses another tool's row in the Tools group
- **THEN** the bin view opens that tool's board, its row is marked active and the meta line
  names it

### Requirement: Clearance is a millimetre field with named preset chips

The Cutout group MUST offer a clearance field in millimetres and the four named chips Snug
(0.5 mm), Standard (1.0 mm), Loose (2.0 mm) and Roomy (3.0 mm), marking within 0.05 mm the
chip the field matches (`aria-pressed`). A chip press MUST write its value into the field,
and Generate bin MUST post that clearance to `/api/bins/layout`.

#### Scenario: A chip writes its value and the summary follows

- **WHEN** the user presses the Loose chip
- **THEN** the clearance field reads 2, Loose is `aria-pressed` and Standard is not, and the
  Cutout summary reads `20 mm deep · clearance 2 mm · no chamfer`

#### Scenario: An in-between value marks no chip

- **WHEN** the clearance field holds a value between two presets
- **THEN** no chip is `aria-pressed`

#### Scenario: The posted clearance is the field's value

- **WHEN** the user presses Generate bin with clearance 2
- **THEN** the `/api/bins/layout` request body carries `"clearance":2`
