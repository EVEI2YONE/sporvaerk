## ADDED Requirements

### Requirement: The bin editor undoes and redoes board changes

The bin view MUST keep a board history (grid, placements, channels and the bin options):
every committed change records one entry, `Ctrl+Z` undoes it and `Ctrl+Shift+Z` or `Ctrl+Y`
redoes it outside a text field, Undo and Redo buttons sit beside the board bar (disabled at
the ends of the stack), and undo/redo MUST restore the board and rebuild the bin.

#### Scenario: A placement change undoes and redoes

- **WHEN** a placed tool moves and the user presses Undo
- **THEN** the board returns to the previous placement and the bin is rebuilt for it

#### Scenario: A drag burst is one entry

- **WHEN** a tool is nudged several times in one burst
- **THEN** one Undo returns the board to where it was before the burst

#### Scenario: A new change drops the redo tail

- **WHEN** the user undoes and then makes a different change
- **THEN** Redo is disabled and the discarded entries are gone

#### Scenario: Loading a bin starts a fresh history

- **WHEN** another tool's stored bin is opened
- **THEN** Undo is disabled until a change is made
