## MODIFIED Requirements

### Requirement: The plane's strokes keep one screen width

Every stroke on the 2D layout plane MUST be drawn at a fixed screen width, not scaled with
the pane: the pocket and channel outlines 1 px, the keep-out, floor and grid lines 1 px, the
handle strokes 1.5 px, and the dashed patterns in pixels. A wider pane MUST NOT thicken them.

#### Scenario: A wide pane keeps the outline thin

- **WHEN** the 2D pane is drawn at 1920 x 1080 and again at 3440 x 1440
- **THEN** the pocket outline and the channel outline are 1 px on screen at both sizes, though the millimetre scale doubles

#### Scenario: The dashes keep their rhythm

- **WHEN** a channel is drawn
- **THEN** its outline is dotted 1 px on, 3 px off at any pane size

## ADDED Requirements

### Requirement: A placed element's outline is a thin dotted line

On the 2D plane a placed tool's pocket and a channel MUST be outlined with a thin dotted
line: 1 px, 1 px on and 3 px off with round caps, in the element's colour at no more than
60% opacity. The pocket fill MUST stay light (at most 16% of its colour). Dragging MUST
still read: the dragged element's fill brightens.

#### Scenario: A pocket is a dotted hairline

- **WHEN** a tool is placed on the plane
- **THEN** its pocket outline is a 1 px dotted line in 55% accent, not a solid cyan stroke, and its fill is 16% accent

#### Scenario: A channel is a dotted hairline

- **WHEN** a channel is on the plane
- **THEN** its outline is a 1 px dotted line in 55% amber and its fill is 16% amber

#### Scenario: Dragging still reads

- **WHEN** the user drags a pocket
- **THEN** its fill brightens to 30% and the pocket is marked dragging
