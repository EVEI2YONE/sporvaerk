## MODIFIED Requirements

### Requirement: The trace step overlays the chosen outline on the corrected photo

After a trace the UI MUST show the corrected photo with every candidate outline drawn at its
position in the sheet (its origin plus its points, holes as rings), and let the user pick one
when there is a choice. The candidate picker MUST be rendered only when the trace answered more
than one candidate; with one candidate it MUST NOT be rendered, and with none a line MUST say
the model found nothing. The picked row MUST be marked as a selection (a check mark and a
neutral raised fill), never with the accent colour reserved for actions. The overlay's viewBox
MUST be the corrected photo's size in millimetres as the API reported it.

#### Scenario: A ring is drawn at its origin

- **WHEN** a ring of relative points has origin O
- **THEN** every vertex of its SVG path is O plus the point

#### Scenario: The overlay's viewBox is the reported photo size

- **WHEN** the trace answers `photo_mm` [210, 297]
- **THEN** the overlay SVG's viewBox is `0 0 210 297`

#### Scenario: One candidate shows no picker

- **WHEN** a trace answers exactly one candidate
- **THEN** no candidate list and no "Pick the tool outline" label are in the document, and the
  candidate is picked without any list interaction

#### Scenario: Several candidates show a neutral picker

- **WHEN** a trace answers four candidates
- **THEN** the list shows four rows, and the picked row carries a check mark and a border that
  is not the accent colour

### Requirement: A trace's result is shown in the editor pane

After a trace succeeds the Trace step MUST show the corrected (rectified) photo with the picked
candidate's outline drawn over it, in the outline's own frame, without the user scrolling, and
MUST let the user switch back to the scale view with the handles and zoom intact. The canvas
toolbar MUST offer exactly one view control, labelled with what it takes the user to —
"Adjust the scale" in the result view, "← Back to the traced result" in the scale view — and
MUST NOT render a "Traced result" button. Switching to the scale view MUST open the Scale
inspector section. The candidate picker, when the trace answered more than one candidate, MUST
be in the controls column beside the pane, visible when the trace lands.

#### Scenario: The corrected photo with the outline is shown after a trace

- **WHEN** a trace answers one or more candidates
- **THEN** the editor pane shows the corrected photo with the picked outline drawn on it, and a
  single "Adjust the scale" control is present with no button labelled "Traced result"

#### Scenario: The scale view comes back with its handles

- **WHEN** the user presses the "Adjust the scale" control after a trace
- **THEN** the original photo with its handles, zoom and pan is shown again, the control reads
  "← Back to the traced result", the Scale section is open, and the trace result still exists

#### Scenario: The candidate list is on screen with the image

- **WHEN** the trace lands with several candidates in a 1440 × 1000 window
- **THEN** the first candidate row is inside the viewport

#### Scenario: A new scale drops the stale result

- **WHEN** the user applies a sheet or caliper scale after a trace
- **THEN** the previous outline is cleared and the pane shows the original photo

### Requirement: Both the scale view and the traced result zoom and pan

The scale view and the traced result view MUST both zoom about the cursor and pan, keep
separate zoom and pan state so switching views is lossless, zoom by 1.15 per notch over 50 % to
2000 %, and centre the photo when zoomed below fit.

#### Scenario: Zoom survives a tab switch

- **WHEN** the result view is zoomed to 162 % and the user presses "Adjust the scale" and then
  "← Back to the traced result"
- **THEN** the result view is still at 162 %, and the scale view has its own zoom untouched

#### Scenario: Zooming out below 100 % centres the photo

- **WHEN** the photo is zoomed to 50 %
- **THEN** it is centred in its frame rather than pinned to a corner

### Requirement: The trace step offers an outline point editor

Once an outline is picked, the inspector MUST end with one action row offering "Edit outline
points" beside "Continue to bin →"; the action row MUST NOT be in the canvas toolbar. With the
editor on, every vertex of the picked candidate's ring MUST be a draggable handle in the
corrected photo's millimetres, sized in CSS pixels whatever the zoom, and the row's buttons
MUST become "Done" and "Save outline" (Save disabled until a point has moved). The editor MUST
offer Move, Add point and Remove point modes, Undo, Redo, Reset and the ? key list, and MUST
refuse removal with a message when the ring holds `MIN_OUTLINE_POINTS` (3) points.

#### Scenario: The editor shows a handle per vertex

- **WHEN** the user presses "Edit outline points" with a 56-point candidate picked
- **THEN** 56 handles are drawn at the ring's vertices, the zoom is unchanged, and the row
  reads "Done" and "Save outline"

#### Scenario: Dragging a point moves only that vertex

- **WHEN** the user drags outline point 3 by 2 mm in Move mode
- **THEN** only vertex 3 differs from the traced ring and the drawn path goes through it

#### Scenario: Arrow keys and Delete act on a focused point

- **WHEN** a handle has focus and the user presses ArrowRight, then Delete
- **THEN** the vertex moves 0.5 mm in x (2 mm with Shift) and the next Delete removes it

#### Scenario: The action row is the only place the toggle lives

- **WHEN** the point editor is off and an outline is picked
- **THEN** the element with test id `outline-edit-toggle` is inside the inspector's controls
  column and not inside the canvas pane

### Requirement: The picked outline continues to the bin

While an outline is picked on the workbench and the ring has no unsaved edits, the inspector
MUST offer one control that hands it to the bin view; with no outline picked, or while a hand
edit is unsaved, that control MUST NOT be offered.

#### Scenario: The picked outline goes on to the bin

- **WHEN** a trace has answered and the user presses the continue-to-bin control
- **THEN** the bin view is shown with the create-tool form for the picked outline

#### Scenario: Nothing picked offers no hand-off

- **WHEN** no outline is picked yet
- **THEN** the continue-to-bin control is not in the document

#### Scenario: Unsaved edits replace the hand-off

- **WHEN** a point has been moved in the editor and not saved
- **THEN** the continue-to-bin control is not offered and "Save outline" is in its place
