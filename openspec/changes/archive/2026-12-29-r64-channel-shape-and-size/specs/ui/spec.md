## MODIFIED Requirements

### Requirement: A bin's finger channels are edited in the Board group

The Board group MUST list the board's bin-level channels, offer **+ Add channel** and
**Clear channels**, and post the board through `POST /api/bins/layout` (and the store) before
the bin is regenerated. A channel is bin-level: it spans several pockets, so it is edited on
the board, not on a tool.

#### Scenario: A channel is added from the Board group

- **WHEN** the user presses **+ Add channel** in the Board group
- **THEN** a 40 × 12 mm stadium is posted at the bin's centre, the row appears in the list,
  and the regenerated bin's volume drops by the scoop's cut

#### Scenario: A channel is removed from the Board group

- **WHEN** the user presses the remove button on a channel
- **THEN** the channels left are posted and the bin is regenerated without it

## ADDED Requirements

### Requirement: A channel's shape and size are edited in its row

Each channel row MUST offer a remove button, a shape select over the seven cut shapes and the
fields that shape it: a width and height for a stadium, rectangle or rounded square, a radius
readout for a circle, cylinder or square. A shape or side change MUST post the board and
rebuild the bin.

#### Scenario: A channel's shape changes in the Board group

- **WHEN** the user picks another shape for a channel
- **THEN** the row's fields follow the shape, the posted channel carries the new shape at the
  same centre and the bin is regenerated

#### Scenario: A channel's size is typed in the Board group

- **WHEN** the user changes a channel's width or height
- **THEN** the posted channel carries that side and the bin is regenerated
