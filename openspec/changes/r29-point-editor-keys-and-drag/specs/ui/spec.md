## ADDED Requirements

### Requirement: A press near a point grabs that point, not the view

In the outline point editor a press within 16 CSS px of a vertex MUST grab that vertex and
MUST NOT pan the photo, whatever the zoom and whether or not the press landed on the drawn dot.
The drag MUST keep the offset at which the vertex was grabbed, and MUST land one undo entry
when the pointer is released.

#### Scenario: A drag pressed 7 px off the dot moves the point, not the photo

- **WHEN** the editor is on and the user presses 7 CSS px to the right of a point's centre and
  drags by (40, 25) CSS px in Move mode
- **THEN** that point's centre ends 7 px left of the cursor and 0 px down (the grab offset) and
  the view transform does not change

#### Scenario: One drag is one undo step

- **WHEN** the user drags a point after any undo
- **THEN** the drag adds one history entry, the redo tail is gone, and one Ctrl+Z returns the
  point to where it was before the drag

### Requirement: The point editor acts on its keys from one shortcut table

While the outline point editor is on, the Trace step MUST bind one keyboard handler driven by
the table in `ui/src/lib/shortcuts.ts`, MUST ignore keys typed into a text field, and MUST act
on the point last pressed or focused, whatever element holds focus.

#### Scenario: A press selects the point the keyboard acts on

- **WHEN** the user presses inside a point's reach and then presses ArrowRight
- **THEN** that point moves 0.5 mm in x

### Requirement: The point editor's shortcuts map to its actions

`V` MUST select Move mode, `A` Add point, `X` Remove point, `Del` and `Backspace` MUST remove
the selected point, the arrows MUST nudge it 0.5 mm (2 mm with Shift), `Ctrl+Z` MUST undo,
`Ctrl+Shift+Z` and `Ctrl+Y` MUST redo, `Esc` MUST close the shortcut list, else clear the
selection, else return to Move mode, and `?` MUST show or hide the list.

#### Scenario: The mode keys switch mode

- **WHEN** the editor is on and the user presses `A`, then `X`, then `V`
- **THEN** the toolbar's Add point, Remove point and Move buttons are active in that order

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

### Requirement: Pointer positions are measured from the wrap's content box

The trace step MUST map pointer positions and size its handles from the wrap's content box
(the border excluded), because the stage and its SVG sit inside that border.

#### Scenario: The border is excluded from the mapping

- **WHEN** the wrap is 792 × 1120 CSS px with a 1 px border
- **THEN** the box the mapping uses starts 1 px in from each edge and is 790 × 1118
