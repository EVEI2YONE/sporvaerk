## ADDED Requirements

### Requirement: A bin label is text raised on or engraved into the top face

`BinSpec.labels` MUST carry text labels. Each `Label` names its text, anchor (`x_mm`, `y_mm`)
in the layout frame, `rotation_deg`, `size_mm`, `depth_mm`, a `family` (`sans` = the bundled
DejaVu Sans Bold, `serif` = DejaVu Serif Bold) and a `mode`. Glyphs MUST be outlined from the
bundled face, flattened, wound so counters are holes, centred on the anchor, turned and
extruded by `depth_mm`; `raised` unions it on the top face and `engraved` cuts it. An empty
text adds nothing.

#### Scenario: A label lays out as rings with an area

- **WHEN** a label of "AB" at 1.4 mm is laid out
- **THEN** its rings cover 1.2128 mm² for both the sans and the serif face

#### Scenario: An engraved label removes its area times its depth

- **WHEN** a 1.4 mm "AB" label at depth 1 mm is engraved into a 1 x 1 bin
- **THEN** the bin loses its text area times 1 mm of volume

#### Scenario: A raised label adds its area times its depth

- **WHEN** the same label is raised instead
- **THEN** the bin gains its text area times 1 mm of volume

#### Scenario: An empty label adds nothing

- **WHEN** a label's text is blank or its depth is 0
- **THEN** the bin's volume is unchanged
