## ADDED Requirements

### Requirement: A bin answer reports the interior rect its cut kept

Every bin answer MUST carry `x-sporvaerk-interior-mm: minX:minY:maxX:maxY` in the layout frame
(millimetres from the bin's top-left, y down): `interior_layout_rect`, the wall/lip inset plus
0.25 mm in from each layout edge (the layout frame sits 0.25 mm outside the solid, which is
0.5 mm smaller than the grid). The layout route MUST pull placements to that same rect, and
the header MUST be the rect the answer's cut used.

#### Scenario: A 2 x 1 bin at margin 5 reports its interior

- **WHEN** a 2 x 1 bin is built with the lip off and `margin_mm: 5`
- **THEN** the answer carries `x-sporvaerk-interior-mm` `5.2500:5.2500:78.7500:36.7500`

#### Scenario: A pocket spanning the bin is cut to the clipped area

- **WHEN** a 76 x 30 pocket is cut 20 mm deep in that bin
- **THEN** the bin loses 73.5 x 30 x 20 mm3 — the pocket clipped to the reported interior

#### Scenario: A pocket inside the interior is cut whole

- **WHEN** a 40 x 20 tool with clearance 1 is placed inside the reported interior
- **THEN** the bin loses the whole 42 x 22 x 20 mm3 pocket
