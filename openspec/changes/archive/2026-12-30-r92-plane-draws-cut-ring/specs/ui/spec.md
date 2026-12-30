## MODIFIED Requirements

### Requirement: The plane draws the ring the cut makes

The layout plane MUST draw the interior keep-out from the interior rectangle the API reports
(`x-sporvaerk-interior-mm`), not a rect re-derived in the UI. A placed tool MUST be drawn as
the ring the API cut for it (`/api/bins/layout?rings=1`), moved to the preview placement and
clipped to the keep-out; a channel as its footprint at the centre the API clamped. A ring
wholly outside draws nothing.

#### Scenario: The keep-out is the API's interior

- **WHEN** the API answers `x-sporvaerk-interior-mm` `5.2500:5.2500:78.7500:204.7500`
- **THEN** the dotted keep-out rect is drawn at x 5.25, y 5.25, 73.5 x 199.5

#### Scenario: A pocket larger than the interior is drawn clipped

- **WHEN** a 201.8 mm tool sits in a 2 x 5 bin at margin 5
- **THEN** no drawn point lies outside the interior and the pocket's top and bottom lie on the keep-out

#### Scenario: A pocket is drawn grown by its clearance

- **WHEN** a 7 mm wide neck is placed with clearance 5
- **THEN** the drawn ring is 17 mm wide there, not the 7 mm outline

#### Scenario: A channel is drawn as its footprint

- **WHEN** a 40 x 12 stadium channel is added at the bin centre
- **THEN** the plane draws a rounded ring of about 449 mm2 and no rectangle

#### Scenario: A ring wholly outside the interior draws nothing

- **WHEN** a ring lies entirely outside the interior
- **THEN** the plane draws no path for it
