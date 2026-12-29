## ADDED Requirements

### Requirement: A bin's finger channels are edited in the Board group

The Board group MUST list the board's bin-level channels, each row offering a remove button
and the fields that shape it (a width and height for a stadium or rectangle), offer **+ Add
channel** and **Clear channels**, and post the board through `POST /api/bins/layout` (and
the store) before the bin is regenerated. A channel is bin-level: it spans several pockets,
so it is edited on the board, not on a tool.

#### Scenario: A channel is added from the Board group

- **WHEN** the user presses **+ Add channel** in the Board group
- **THEN** a 40 × 12 mm stadium is posted at the bin's centre, the row appears in the list,
  and the regenerated bin's volume drops by the scoop's cut

#### Scenario: A channel is removed from the Board group

- **WHEN** the user presses the remove button on a channel
- **THEN** the channels left are posted and the bin is regenerated without it
