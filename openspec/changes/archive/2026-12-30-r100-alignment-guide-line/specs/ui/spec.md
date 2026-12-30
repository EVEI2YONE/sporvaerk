## ADDED Requirements

### Requirement: The alignment guide is a visible line over the plane

While a drag or a turn is snapping, the plane MUST draw the line it snaps to over everything
else: a bright dashed thin line with a soft glow, spanning the bin interior, one per snapped
axis. Shift's locked axis MUST show its line too, and the line MUST clear when the drag ends.

#### Scenario: A Ctrl snap draws the line on top

- **WHEN** a Ctrl drag snaps a tool to another tool's centre line
- **THEN** a dashed line with a glow is drawn over the pockets at that coordinate

#### Scenario: Shift shows the locked line

- **WHEN** a Shift drag locks the move to one axis
- **THEN** the line at the locked coordinate is drawn

#### Scenario: The line clears on release

- **WHEN** the pointer is released
- **THEN** no guide line remains
