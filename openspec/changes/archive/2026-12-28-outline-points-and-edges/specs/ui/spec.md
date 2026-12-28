## MODIFIED Requirements

### Requirement: The 3D view matches the legacy bin preview

The 3D view MUST draw the bin centred and resting on a grid floor, rotated from the STL's z-up
frame, with a 30-degree edge overlay, a solid/edges toggle, Home / Top / Front / Right / Fit view
buttons, an axis gizmo, a hemisphere and a directional light, and orbit controls whose distance
limits scale with the model. The edge lines MUST be derived from the solid being shown and be
replaced and freed with it. An STL load that ends after a newer one was requested MUST be ignored.

#### Scenario: The camera views are the legacy's angles

- **WHEN** a view button is pressed at fit distance d
- **THEN** Home sits at (0, 0.7d, 0.7d), Top (0, d, 0.01), Front (0, 0.01, d) and Right
  (d, 0.01, 0.01), and Fit keeps the current direction at the distance that fits the radius

#### Scenario: The orbit limits scale with the model

- **WHEN** the solid's bounding radius is r
- **THEN** the orbit minimum is 0.4r and the maximum is 8r, never below 1 mm

#### Scenario: The grid covers the model

- **WHEN** the solid's bounding radius is r
- **THEN** the grid is 10 mm cells with at least 30 divisions, growing to cover 4r

#### Scenario: The edge lines follow a turned bin

- **WHEN** the shown solid changes from a 3×6 bin to a 6×3 bin
- **THEN** the edge lines span the same box as the 6×3 solid

#### Scenario: A late STL does not replace a newer one

- **WHEN** a second STL is requested before the first has loaded, and the first finishes last
- **THEN** the view keeps showing the second
