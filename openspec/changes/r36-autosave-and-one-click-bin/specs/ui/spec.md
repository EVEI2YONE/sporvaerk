## ADDED Requirements

### Requirement: A traced ring is edited in place the moment it is shown

Each vertex MUST be a draggable handle in the corrected photo's millimetres, sized in CSS
pixels, the moment a traced ring is shown: there is no Edit toggle and no Save control.

#### Scenario: The editor shows a handle per vertex

- **WHEN** a trace answers a 56-point ring
- **THEN** 56 handles are drawn at the ring's vertices with the zoom unchanged, and no Edit
  toggle or Save control exists in the document

#### Scenario: Dragging a point moves only that vertex

- **WHEN** the user drags outline point 3 by 2 mm in Move mode
- **THEN** only vertex 3 differs from the traced ring and the drawn path goes through it

#### Scenario: Arrow keys and Delete act on a focused point

- **WHEN** a handle has focus and the user presses ArrowRight, then Delete
- **THEN** the vertex moves 0.5 mm in x (2 mm with Shift) and the next Delete removes it

### Requirement: The outline editor's dock offers every key in one centred row

The editor's controls MUST be a dock centred over the canvas: one row of buttons, each with an
icon, a label and its key badge visible without hovering, grouped modes / history / utility and
the active one lit. It MUST offer Move, Add point, Remove point, Undo, Redo, Reset and ? (Keys)
and refuse removal below `MIN_OUTLINE_POINTS`.

#### Scenario: The dock is one centred row with every key visible

- **WHEN** the editor is shown at 1280 × 800
- **THEN** one toolbar dock sits centred over the canvas (zero offset from the pane's centre),
  its seven buttons share one row, each carries an icon, and the mode buttons show the key
  badges `V`, `A`, `X` so no shortcut needs hovering to be discovered

#### Scenario: The mode keys light the dock's buttons

- **WHEN** the editor is shown and the user presses `A`, then `V`
- **THEN** the Add point button is lit and pressed, then the Move button is, and the buttons
  carry `aria-keyshortcuts` (`A`, `V`, `X`, `Control+Z`, `Control+Shift+Z`, `?`)

### Requirement: Every committed edit is stored without re-tracing

Every committed edit MUST `POST /api/traces/{id}/outline` with the ring in the candidate's frame
about 400 ms after it lands, with no model call, and make the picked candidate the saved ring.
The hint MUST report `saving…`, `saved` or `not saved`. A retrace, a smoothing change, a
symmetry flip or picking another candidate MUST clear the edit.

#### Scenario: An edit is stored without re-tracing

- **WHEN** the user drags a point and releases it
- **THEN** the UI posts the ring to `/api/traces/{id}/outline`, no `/trace` request is made,
  the hint reports `saved`, and the picked candidate shows the saved ring

#### Scenario: A burst of edits lands as one save

- **WHEN** the user presses ArrowRight four times in quick succession
- **THEN** one `/api/traces/{id}/outline` request is made carrying the final ring

#### Scenario: Edits do not survive a new answer

- **WHEN** the user changes the smoothing level or toggles symmetry
- **THEN** the drawn ring is the new answer's ring and the edit is cleared

### Requirement: Generate bin stores the ring and opens its bin in one click

While an outline is traced and picked, the inspector MUST offer one primary control, **Generate
bin →**, which flushes any pending edit, stores the traced ring as the next free `tool N`, builds
its bin with the backend defaults and opens the bin view on the result. With no outline picked
the control MUST NOT be offered.

#### Scenario: The picked outline goes on to the bin in one click

- **WHEN** a trace has answered and the user presses Generate bin
- **THEN** the tool is stored as `tool N`, its bin is requested with the backend defaults, and
  the bin view opens showing the bin the API answered

#### Scenario: Nothing picked offers no hand-off

- **WHEN** no outline is picked yet
- **THEN** the Generate bin control is not in the document

#### Scenario: A pending edit is stored before the bin is built

- **WHEN** a point was dragged less than 400 ms before the user presses Generate bin
- **THEN** the edited ring is posted before the tool is created, and the tool's outline is the
  edited ring point for point

## REMOVED Requirements

### Requirement: The trace step offers an outline point editor

**Reason**: replaced by "A traced ring is edited in place the moment it is shown" and "The
outline editor's dock offers every key in one centred row" — the editor is always on and there
is no Edit toggle, no Done button and no editable toggle to place.

**Migration**: none; `outline-edit-toggle` and its scenario are gone.

### Requirement: Saving an edit stores the ring without re-tracing

**Reason**: replaced by "Every committed edit is stored without re-tracing" — there is no Save
control and no unsaved state.

**Migration**: none; the Save outline button and the dirty note are gone.

### Requirement: The picked outline continues to the bin

**Reason**: replaced by "Generate bin stores the ring and opens its bin in one click" — the
hand-off no longer depends on an unsaved-edit state.

**Migration**: none; the continue control reads Generate bin and stores the tool itself.
