## ADDED Requirements

### Requirement: A layout answer can report the rings it cut

`POST /api/bins/layout?rings=1` (or `rings=true`) MUST answer JSON instead of the STL: the
grid, the interior rect, the resolved placements, one ring per placement — the pocket
cross-section grown by the fit clearance and clipped to the interior, in the layout frame —
and the clamped channels. `pocket_rings` MUST be the same cross-section `pocket_cutter`
extrudes.

#### Scenario: A thin neck is reported grown by its clearance

- **WHEN** a 7 mm wide outline is placed with clearance 5
- **THEN** the reported ring is 17 mm wide and the bin loses 17 x 30 x 20 mm3

#### Scenario: A ring taller than the interior is reported clipped

- **WHEN** a 40 x 60 outline with clearance 1 sits in a 2 x 1 bin at margin 5
- **THEN** the reported ring is 31.5 mm high with its top at 5.25

#### Scenario: The ring is the pocket the cut makes

- **WHEN** a 40 x 20 outline with clearance 5 is placed in a 2 x 1 bin
- **THEN** the ring is 50 x 30, centred on the placement, and the bin loses its area x depth
