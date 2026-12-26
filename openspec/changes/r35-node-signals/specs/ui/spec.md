## MODIFIED Requirements

### Requirement: A point is added on the nearest edge

In Add mode the editor MUST mark the midpoint of every edge with a smaller suggestion dot, and a click on or near the ring MUST insert a point on the edge nearest the click, keeping the new point between that edge's two vertices; a click beyond the handle reach MUST change nothing. Nodes MUST read by colour: neutral slate for existing vertices, green for a switchable suggestion, red in Remove mode.

#### Scenario: A point is added on the nearest edge

- **WHEN** the user clicks 4 mm from the middle of an edge in Add mode
- **THEN** a point is inserted between that edge's two vertices at the closest point on it

#### Scenario: A click away from the ring adds nothing

- **WHEN** the user clicks the middle of the photo in Add mode
- **THEN** the ring is unchanged

#### Scenario: Add mode marks every edge midpoint with a green suggestion

- **WHEN** the editor is on and the user presses `A` with a 49-point ring
- **THEN** 49 midpoint dots appear, each at the midpoint of its edge, smaller than the vertex
  nodes and filled `#22c55e`; a dot is a suggestion only (`pointer-events: none`) and the
  ring is unchanged; in Move or Remove mode no midpoint dot is drawn

#### Scenario: Clicking a suggestion dot inserts at that midpoint

- **WHEN** the user clicks a green midpoint dot in Add mode
- **THEN** a point lands exactly at that midpoint, between its two vertices, and the point
  count goes up by one

#### Scenario: The node colours say what each mode can do

- **WHEN** the editor is on with a neutral `--node` vertex fill
- **THEN** Move mode shows neutral slate vertices, Remove mode shows them red
  (`#ef4444`), and a selected vertex is the lighter neutral with the accent ring — no yellow
  (`#ffb74d` / `#ffd38a`) remains on any editable node

### Requirement: The trace step offers an outline point editor

With the editor on, each vertex MUST be a draggable handle in the corrected photo's millimetres, sized in CSS pixels, and the row MUST read "Done" and "Save outline". The editor's controls MUST be a dock centred over the canvas: one row of buttons, each with an icon, a label and its key badge visible without hovering, grouped modes / history / utility, the active one lit; it MUST offer Move, Add point, Remove point, Undo, Redo, Reset and ? (Keys), and refuse removal below `MIN_OUTLINE_POINTS`.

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

#### Scenario: The dock is one centred row with every key visible

- **WHEN** the point editor is on at 1280 × 800
- **THEN** one toolbar dock sits centred over the canvas (zero offset from the pane's centre),
  its seven buttons share one row, each carries an icon, and the mode buttons show the key
  badges `V`, `A`, `X` so no shortcut needs hovering to be discovered

#### Scenario: The mode keys light the dock's buttons

- **WHEN** the editor is on and the user presses `A`, then `V`
- **THEN** the Add point button is lit and pressed, then the Move button is, and the buttons
  carry `aria-keyshortcuts` (`A`, `V`, `X`, `Control+Z`, `Control+Shift+Z`, `?`)
