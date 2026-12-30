## ADDED Requirements

### Requirement: The plane's strokes keep one screen width

Every stroke on the 2D layout plane MUST be drawn at a fixed screen width, not scaled with
the pane: the pocket and channel outlines 1.5 px, the keep-out, floor and grid lines 1 px,
the handle strokes 1.5 px, and the dashed patterns in pixels. A wider pane MUST NOT thicken
them.

#### Scenario: A wide pane keeps the outline thin

- **WHEN** the 2D pane is drawn at 1920 x 1080 and again at 3440 x 1440
- **THEN** the pocket outline and the channel outline are 1.5 px on screen at both sizes, though the millimetre scale doubles

#### Scenario: The dashes keep their rhythm

- **WHEN** a channel is drawn
- **THEN** its outline is dashed 4 px on, 3 px off at any pane size
