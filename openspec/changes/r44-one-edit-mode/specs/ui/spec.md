## REMOVED Requirements

### Requirement: A point is added on the nearest edge

**Reason**: replaced by "One press edits: a point moves, the ring inserts" — there is no
separate Add mode and no green midpoint suggestion dots.

**Migration**: none; `midpoints()` and the midpoint dots are gone, the ring itself is the
insert target.

## MODIFIED Requirements

### Requirement: A traced ring is edited in place the moment it is shown

Each vertex MUST be a draggable handle in the corrected photo's millimetres, sized in CSS
pixels, the moment a traced ring is shown: there is no Edit toggle and no Save control.

#### Scenario: The editor shows a handle per vertex

- **WHEN** a trace answers a 56-point ring
- **THEN** 56 handles are drawn at the ring's vertices with the zoom unchanged, and no Edit
  toggle or Save control exists in the document

#### Scenario: Dragging a point moves only that vertex

- **WHEN** the user drags outline point 3 by 2 mm in Edit mode
- **THEN** only vertex 3 differs from the traced ring and the drawn path goes through it

#### Scenario: Arrow keys and Delete act on a focused point

- **WHEN** a handle has focus and the user presses ArrowRight, then Delete
- **THEN** the vertex moves 0.5 mm in x (2 mm with Shift) and the next Delete removes it

### Requirement: A press near a point grabs that point, not the view

In the outline point editor a press within 16 CSS px of a vertex MUST grab that vertex and
MUST NOT pan the photo, whatever the zoom and whether or not the press landed on the drawn dot.
A vertex MUST win over any edge nearer than it. The drag MUST keep the offset at which the
vertex was grabbed, and MUST land one undo entry when the pointer is released.

#### Scenario: A drag pressed 7 px off the dot moves the point, not the photo

- **WHEN** the editor is on and the user presses 7 CSS px to the right of a point's centre and
  drags by (40, 25) CSS px in Edit mode
- **THEN** that point's centre ends 7 px left of the cursor and 0 px down (the grab offset) and
  the view transform does not change

#### Scenario: One drag is one undo step

- **WHEN** the user drags a point after any undo
- **THEN** the drag adds one history entry, the redo tail is gone, and one Ctrl+Z returns the
  point to where it was before the drag

### Requirement: The outline editor's dock offers every key in one centred row

The editor's controls MUST be a dock centred over the canvas: one row of buttons, each with an
icon, a label and its key badge visible without hovering, grouped modes / history / utility and
the active one lit. It MUST offer Edit, Remove point, Undo, Redo, Reset and ? (Keys), with Edit
the default mode, and refuse removal below `MIN_OUTLINE_POINTS`.

#### Scenario: The dock is one centred row with every key visible

- **WHEN** the editor is shown at 1280 × 800
- **THEN** one toolbar dock sits centred over the canvas (zero offset from the pane's centre),
  its six buttons share one row, each carries an icon, Edit shows the badges `V` and `A` and
  Remove point shows `X`, so no shortcut needs hovering to be discovered

#### Scenario: The mode keys light the dock's buttons

- **WHEN** the editor is shown and the user presses `X`, then `Escape`
- **THEN** the Remove point button is lit and pressed, then the Edit button is, and the buttons
  carry `aria-keyshortcuts` (`V`, `A`, `X`, `Control+Z`, `Control+Shift+Z`, `?`)

### Requirement: The point editor's shortcuts map to its actions

`V` and `A` MUST select Edit mode, `X` Remove point, `Del` and `Backspace` MUST remove
the selected point, the arrows MUST nudge it 0.5 mm (2 mm with Shift), `Ctrl+Z` MUST undo,
`Ctrl+Shift+Z` and `Ctrl+Y` MUST redo, `Esc` MUST close the shortcut list, else clear the
selection, else return to Edit mode, and `?` MUST show or hide the list.

#### Scenario: The mode keys switch mode

- **WHEN** the editor is on and the user presses `A`, then `X`, then `V`
- **THEN** the toolbar's Edit, Remove point and Edit buttons are active in that order

#### Scenario: The arrow keys and Delete act on the selected point

- **WHEN** the user presses inside a point's reach and presses ArrowRight, Shift+ArrowDown,
  then Delete
- **THEN** that point moves 0.5 mm in x, 2 mm in y, then it is removed
- **AND** a removal that would fall below `MIN_OUTLINE_POINTS` is refused with a message

#### Scenario: Undo and redo step through the point edits

- **WHEN** the user presses Ctrl+Z after two edits, then Ctrl+Shift+Z, then Ctrl+Y
- **THEN** the ring steps back one edit, forward one, back one and forward one, and the Undo
  and Redo buttons disable at the ends of the history

#### Scenario: The question mark shows the shortcut list

- **WHEN** the user presses `?` (Shift and `/` on a keyboard)
- **THEN** the list opens with a row per table entry, and `?` or Esc closes it

#### Scenario: Typing in a field is never a shortcut

- **WHEN** focus is in a text field and the user types `a` or `?`
- **THEN** the mode does not change and the list does not open

## ADDED Requirements

### Requirement: One press edits: a point moves, the ring inserts

In Edit mode a press within 16 CSS px of a vertex MUST move that vertex, and otherwise a press
within 10 CSS px of the ring MUST insert a point at the closest point on the nearest edge and
drag it in the same gesture as one history entry and one save. A press farther from the ring
MUST pan the view without changing the ring. Remove mode MUST cut only on a vertex press.

#### Scenario: A press on the ring inserts and drags in one gesture

- **WHEN** the user presses the middle of an edge in Edit mode and drags by (18, 18) CSS px
- **THEN** one point is added there and follows the pointer to where it is released, the ring
  holds one more point, one outline save is posted, and one undo restores the ring

#### Scenario: A press inside the pocket pans the view

- **WHEN** the user presses well inside the ring and drags
- **THEN** the view transform changes, the point count is unchanged and no outline save is made

#### Scenario: A press beside a vertex moves it instead of inserting

- **WHEN** the user presses 6 CSS px along the ring from a vertex in Edit mode
- **THEN** that vertex moves and the point count is unchanged

#### Scenario: Remove mode cuts only on a vertex press

- **WHEN** Remove mode is armed and the user presses a point
- **THEN** the point is removed; a press on an edge adds and removes nothing
