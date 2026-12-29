## ADDED Requirements

### Requirement: A channel is drawn on the plane and can be dragged

The layout plane MUST draw every channel as its footprint with a grip at its centre, drag it
clamped to the interior keep-out (the API's rule), snap it on drop with the clamp last, post
the board so the bin is rebuilt, and nudge the focused channel 0.5 mm (2 mm with Shift) on
the arrow keys.

#### Scenario: A channel appears on the plane

- **WHEN** a board has one channel
- **THEN** the plane draws its rectangle at its centre, with `data-testid="channel-0"` and a
  grip point, and the cursor over it is the grabbing hand

#### Scenario: Dragging a channel moves it and the bin follows

- **WHEN** the user drags the channel and releases
- **THEN** the posted channel carries the new centre, clamped into the keep-out, and the bin
  is rebuilt for it

#### Scenario: A channel cannot be dragged into the wall

- **WHEN** a channel is dragged past the interior keep-out edge
- **THEN** its centre stops at the keep-out value for its footprint

#### Scenario: Arrow keys nudge the focused channel

- **WHEN** a channel is focused and an arrow key is pressed
- **THEN** its centre moves 0.5 mm (2 mm with Shift), clamped, and the bin is rebuilt
