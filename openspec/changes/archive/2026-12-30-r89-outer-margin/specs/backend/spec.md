## ADDED Requirements

### Requirement: A bin's outer margin is a route option and a stored column

`POST /api/bins/layout`, `/api/bins/nest`, `/api/tools/{id}/bin` (query) and `POST|PUT
/api/bins` MUST accept `margin_mm`, default it to 5 mm, and refuse a negative or non-finite
value with 409. The layout route MUST pull each placement's pocket bounding box into the
interior and report the pulled centres in `x-sporvaerk-placements`. A stored bin MUST keep
`margin_mm` in a `bins` column defaulting to 5.

#### Scenario: A placement outside the margin is pulled in

- **WHEN** a 40 × 20 tool (clearance 1) is placed at x = 2 in a 2 × 1 bin with no margin named
- **THEN** `x-sporvaerk-placements` reports its centre at x = 26 (5 + half the 42 mm pocket)
  and the answer is watertight

#### Scenario: A margin below the wall rule keeps the wall rule

- **WHEN** the same placement is sent with `margin_mm: 0` and the lip off
- **THEN** the centre is pulled to x = 22.6 (1.6 + half the pocket)

#### Scenario: A negative margin is refused

- **WHEN** a layout, nest, single-tool or stored-bin request carries `margin_mm: -1`
- **THEN** the answer is 409

#### Scenario: A stored bin keeps its margin

- **WHEN** a bin is stored with `margin_mm: 8`, replaced with 3 and read back
- **THEN** it reads 8 and then 3, and a row written before the column reads 5
