## ADDED Requirements

### Requirement: The layout routes keep the requested padding

`POST /api/bins/layout` and `POST /api/tools/{id}/bin` MUST accept `padding` (mm, default 0):
a fit adds `2 × padding` to the span `auto_size` sizes the grid from, and the layout route
clamps every channel centre into the keep-out `inset + clearance + padding`. A named grid
MUST honour its placements as sent. A negative or non-finite padding MUST answer 409.

#### Scenario: Padding grows the fitted grid

- **WHEN** a 70 × 20 tool is fitted with padding 0 and with padding 5
- **THEN** the answer's `x-sporvaerk-grid` is `2x1` and `3x1`

#### Scenario: A channel keeps the padding from the wall

- **WHEN** a channel is sent at the wall edge with padding 0 and with padding 5
- **THEN** the second channel is clamped to the wider keep-out and the two volumes differ

#### Scenario: A negative padding is refused

- **WHEN** `/api/bins/layout` or `/api/bins/nest` is posted with `padding: -1`
- **THEN** the answer is 409
