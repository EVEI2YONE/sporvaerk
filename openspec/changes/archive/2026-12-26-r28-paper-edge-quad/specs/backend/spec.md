## ADDED Requirements

### Requirement: Paper corners are fitted to the sheet's edges under perspective

Sheet detection MUST return a quadrilateral whose four sides are fitted to the sheet's
actual edges (a perspective quad), not a minimum-area rectangle: the coarse quad comes from
the four sharpest turns of the mask's convex hull, each side is fitted to the outermost mask
pixels along its normal, and adjacent lines are intersected. When the fit fails or a fitted
corner moves more than 8 % of the frame diagonal from its coarse vertex, detection MUST fall
back to the minimum-area rectangle.

#### Scenario: A trapezoidal sheet gets its true corners

- **WHEN** a white sheet is photographed as a trapezoid (top edge shorter than the bottom)
- **THEN** each detected corner is within 4 px of the sheet's own corner

#### Scenario: A tool on the sheet does not pull an edge in

- **WHEN** a dark tool lies on the sheet near one edge
- **THEN** the fitted edge stays on the sheet's outer boundary, not the tool's outline
