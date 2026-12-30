## ADDED Requirements

### Requirement: The layout route carries pinned channels

`POST /api/bins/layout` MUST carry every channel pinned to a placed tool by the tool's
resolved shift (the rigid motion from the requested placement to the resolved one, rotation
delta included), and MUST clear the pin of a channel whose tool is not on the board. The
stored bin and the `?rings=1` answer MUST keep `pinned_to`.

#### Scenario: A channel pinned to a tool pulled off the wall rides the shift

- **WHEN** a 40 x 20 tool at x 2 with a channel pinned 10 mm to its right is laid out at
  padding 5
- **THEN** the tool resolves to x 28.75 and the channel's centre is 38.75

#### Scenario: A pin to a missing tool is cleared

- **WHEN** a channel is pinned to tool 999 and the board holds only another tool
- **THEN** the channel comes back with `pinned_to` null
