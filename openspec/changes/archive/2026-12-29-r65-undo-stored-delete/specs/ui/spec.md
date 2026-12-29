## ADDED Requirements

### Requirement: A discarded board can be undone

**New bin** MUST record the discard as one history entry, and Undo MUST restore the board it
removed (the stored row is written again through the normal save path); Redo of the discard
MUST discard it again. The discard MUST also clear the board's bin-level channels, so a
later tool on the same view does not inherit them.

#### Scenario: New bin is undone

- **WHEN** a board with a placed tool is discarded with **New bin** and the user presses Undo
- **THEN** the board returns with its placements, options and channels, the bin is rebuilt for
  it, and the board is stored again

#### Scenario: Redo discards again

- **WHEN** the user presses Redo after undoing a **New bin**
- **THEN** the board is empty and the stored row is gone again

#### Scenario: A discard clears the channels

- **WHEN** a board with a channel is discarded and the tool is placed again
- **THEN** the new bin carries no channel
