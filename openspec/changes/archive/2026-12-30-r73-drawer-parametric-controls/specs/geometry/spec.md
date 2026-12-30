## ADDED Requirements

### Requirement: A bin answer reports the pocket depth ceiling

Every bin answer (`POST /api/bins/layout`, `POST /api/bins/nest`, `POST /api/bins/generate`
and `POST /api/tools/{id}/bin`) MUST carry `x-sporvaerk-max-depth-mm`: the deepest pocket the
answer's `height_units` allows — `height_units × 7 − 4.75 − 2` mm, the number `build_bin`
clamps every pocket and cut depth to — as four decimals.

#### Scenario: A four-unit bin allows a 21.25 mm pocket

- **WHEN** a bin is built with `height_units` 4
- **THEN** the answer carries `x-sporvaerk-max-depth-mm` `21.2500`

#### Scenario: A two-unit bin allows a 7.25 mm pocket

- **WHEN** the same bin is built with `height_units` 2
- **THEN** the answer carries `x-sporvaerk-max-depth-mm` `7.2500`
