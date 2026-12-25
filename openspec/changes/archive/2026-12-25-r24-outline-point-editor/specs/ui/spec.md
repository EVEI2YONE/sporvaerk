## ADDED Requirements

### Requirement: The trace step offers an outline point editor

The Trace step's result view MUST offer an "Edit outline points" toggle. With it on, every
vertex of the picked candidate's ring MUST be a draggable handle in the corrected photo's
millimetres, sized in CSS pixels whatever the zoom. The editor MUST offer Move, Add point and
Remove point modes, Undo, Reset and Save outline, and MUST refuse removal with a message when
the ring holds `MIN_OUTLINE_POINTS` (3) points.

#### Scenario: The editor shows a handle per vertex

- **WHEN** the user turns the outline editor on with a 56-point candidate picked
- **THEN** 56 handles are drawn at the ring's vertices and the zoom is unchanged

#### Scenario: Dragging a point moves only that vertex

- **WHEN** the user drags outline point 3 by 2 mm in Move mode
- **THEN** only vertex 3 differs from the traced ring and the drawn path goes through it

#### Scenario: Arrow keys and Delete act on a focused point

- **WHEN** a handle has focus and the user presses ArrowRight, then Delete
- **THEN** the vertex moves 0.5 mm in x (2 mm with Shift) and the next Delete removes it

### Requirement: A point is added on the nearest edge

In Add mode a click on or near the ring MUST insert a point on the edge nearest the click,
clamped to the edge, and the ring's order MUST keep the new point between that edge's two
vertices. A click farther than the handle reach MUST change nothing.

#### Scenario: A point is added on the nearest edge

- **WHEN** the user clicks 4 mm from the middle of an edge in Add mode
- **THEN** a point is inserted between that edge's two vertices at the closest point on it

#### Scenario: A click away from the ring adds nothing

- **WHEN** the user clicks the middle of the photo in Add mode
- **THEN** the ring is unchanged

### Requirement: Saving an edit stores the ring without re-tracing

Save outline MUST `POST /api/traces/{id}/outline` with the ring in the candidate's frame, no
model call, and make the picked candidate the saved ring. Unsaved edits MUST NOT survive a
fresh trace, a smoothing change, a symmetry flip or picking another candidate.

#### Scenario: Saving stores the ring without re-tracing

- **WHEN** the user presses Save outline
- **THEN** the UI posts the ring to `/api/traces/{id}/outline`, no `/trace` request is made,
  and the picked candidate shows the saved ring

#### Scenario: Unsaved edits do not survive a new answer

- **WHEN** edits are unsaved and the user changes the smoothing level or toggles symmetry
- **THEN** the drawn ring is the new answer's ring and the edit is cleared

### Requirement: An edited outline becomes the tool

The stored tool MUST cut the edited ring: `POST /api/traces/{id}/to-tool` stores the session's
outline, which the edit replaced.

#### Scenario: The tool carries the edited ring

- **WHEN** a ring is edited, saved and turned into a tool
- **THEN** the tool's outline is the edited ring, point for point
