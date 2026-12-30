## MODIFIED Requirements

### Requirement: A dropped tool snaps to the chosen step

The 2D plane's pill MUST offer a Snap select (Off, 1 mm, 5 mm). With a step chosen, a dropped
tool MUST have both axes snapped to that step and then clamped to the inset keep-out, so the
clamp wins at the wall. Snap Off MUST leave the released value free. A placement adopted from
`x-sporvaerk-placements` MUST NOT be snapped.

#### Scenario: A drop with 5 mm snap lands on the step

- **WHEN** Snap is 5 mm and the user drags a tool so its centre would land at 73.2, 86.4 mm
- **THEN** the posted placement is 75, 85 mm and the pocket is drawn there

#### Scenario: Snap Off leaves the value free

- **WHEN** Snap is Off and the user drops a tool at 67.84, 85.32 mm
- **THEN** the posted placement is 67.84, 85.32 mm

#### Scenario: The clamp has the last word at the wall

- **WHEN** a 5 mm snap puts a 95.2 mm wide tool past the interior's right edge
- **THEN** the posted centre is the keep-out's value for that tool, not the nearest
  multiple of 5

### Requirement: A bin's finger channels are edited in the Board group

The Board group MUST list the board's bin-level channels and offer **Clear channels**, and
post the board through `POST /api/bins/layout` (and the store) before the bin is regenerated.
A new channel is added from the 2D plane's pill. A channel is bin-level: it spans several
pockets, so it is edited on the board, not on a tool.

#### Scenario: A channel is added from the Board group

- **WHEN** the user presses **Channel** in the plane's pill (or presses C)
- **THEN** a 40 × 12 mm stadium is posted at the bin's centre, the row appears in the Board
  group's list, and the regenerated bin's volume drops by the scoop's cut

#### Scenario: A channel is removed from the Board group

- **WHEN** the user presses the remove button on a channel
- **THEN** the channels left are posted and the bin is regenerated without it

## ADDED Requirements

### Requirement: A pill at the top of the 2D plane holds its tools

The 2D layout pane MUST show a pill centred at its top holding Select (V, the plane's one
mode, pressed), Channel (C), Snap (G, a select of Off, 1 mm and 5 mm), Recenter and a
keyboard button (?). The pill MUST be built from generic parts that take no bin state. The
drawer's Board group MUST NOT show a Snap select or an add-channel button.

#### Scenario: The pill sits centred over the plane

- **WHEN** the bin view opens
- **THEN** a toolbar labelled `Layout plane` is centred at the top of the 2D pane, Select is pressed, and the drawer's Board group has no `snap-step` select and no add-channel button

#### Scenario: Channel adds a scoop and is disabled without a grid

- **WHEN** the user presses Channel in the pill
- **THEN** a channel row appears and the board is posted; with no grid the button is disabled

#### Scenario: Recenter fits the grid to the placed tools

- **WHEN** the user presses Recenter
- **THEN** the board is posted in the fit mode and the grid takes the tools' size

#### Scenario: The plane keys act

- **WHEN** focus is not in a field and the user presses C, G or ?
- **THEN** C adds a channel, G turns snap off or back to its last step, and ? shows the key list with a row for each plane key

#### Scenario: The key list names every plane key

- **WHEN** the user presses ? or the keyboard button
- **THEN** the list shows Select (V), Channel (C), Snap (G) and Keyboard shortcuts (?)
