## ADDED Requirements

### Requirement: The layout route enforces the tool margin

`POST /api/bins/layout` MUST keep every placement's margin footprint — its pocket grown by
`padding / 2` — inside the interior and clear of every other pocket, shifting the placements
and reporting the shifted centres in `x-sporvaerk-placements`. A layout whose tools cannot
keep the margin MUST answer 409. The `?rings=1` answer MUST carry each pocket's margin ring.

#### Scenario: Two tools touching are pushed to the margin

- **WHEN** two 40 x 20 tools (clearance 1) sit at y 21 and y 43 in a 2 x 2 bin with padding 5
- **THEN** the second centre is reported at y 48 and the first stays at 21

#### Scenario: The margin holds a tool off the wall keep-out

- **WHEN** a 40 x 20 tool (clearance 1) is placed at x 2 in a 2 x 1 bin with padding 5
- **THEN** its centre is reported at x 28.75 (5.25 + 2.5 + half the 42 mm pocket)

#### Scenario: A margin that cannot fit is refused

- **WHEN** two 40 x 20 tools are placed in a 1 x 1 bin with padding 5
- **THEN** the answer is 409

#### Scenario: The rings answer carries the margin ring

- **WHEN** a layout is asked for with `?rings=1` at padding 5
- **THEN** each pocket carries a `margin` ring the pocket's own size plus 5 mm
