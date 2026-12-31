## MODIFIED Requirements

### Requirement: A bin label is text raised on or engraved into the top face

`BinSpec.labels` MUST carry text labels. Each `Label` names its text, anchor (`x_mm`, `y_mm`)
in the layout frame, `rotation_deg`, `size_mm`, `depth_mm`, a `family` (`sans` = the bundled
DejaVu Sans Bold, `serif` = DejaVu Serif Bold) and a `mode`. Glyphs MUST be outlined from the
bundled face, flattened, wound so counters are holes, centred on the anchor, turned and
extruded by `depth_mm`; `raised` unions it on the surface and `engraved` cuts it. The surface
is the lip top when a stacking lip is on, else the wall top, and the tray floor when the
anchor is inside the interior rect. An empty text adds nothing.

#### Scenario: A label lays out as rings with an area

- **WHEN** a label of "AB" at 1.4 mm is laid out
- **THEN** its rings cover 1.2128 mm² for both the sans and the serif face

#### Scenario: An engraved label removes its area times its depth

- **WHEN** a 1.4 mm "AB" label at depth 1 mm is engraved into a 1 x 1 bin
- **THEN** the bin loses its text area times 1 mm of volume

#### Scenario: A raised label adds its area times its depth

- **WHEN** the same label is raised instead
- **THEN** the bin gains its text area times 1 mm of volume

#### Scenario: A lipped bin raises its label from the lip top

- **WHEN** a raised label sits on the rim of a bin with a stacking lip
- **THEN** it stands on the lip top, 4.4 mm above the wall top

#### Scenario: A label inside the interior sits on the tray floor

- **WHEN** a label's anchor is inside the interior rect of a lipped bin
- **THEN** it engraves into the tray floor, not the lip

#### Scenario: An empty label adds nothing

- **WHEN** a label's text is blank or its depth is 0
- **THEN** the bin's volume is unchanged
