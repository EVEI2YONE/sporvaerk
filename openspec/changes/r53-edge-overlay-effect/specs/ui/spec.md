## ADDED Requirements

### Requirement: The 3D view's overlay effect never re-triggers itself

The 3D view MUST build its edge overlay only when the mesh geometry changes and MUST recolour
the existing overlay in place when only the view mode changes. Rendering the bin view — including
opening or closing the settings drawer — MUST NOT rebuild the overlay or abort with an update
loop, and the drawer toggle MUST complete without blocking on geometry work.

#### Scenario: A drawer toggle rebuilds nothing

- **WHEN** the user opens or closes the settings drawer while a bin is shown
- **THEN** the edge overlay is the same object, its geometry is untouched, and no update-depth
  error is raised

#### Scenario: A mode switch recolours without a rebuild

- **WHEN** the user switches the view between solid and edges
- **THEN** the overlay keeps its geometry and material objects and its colour moves to the new
  mode's colour

#### Scenario: A new mesh rebuilds the overlay once

- **WHEN** the bin is regenerated with different geometry
- **THEN** the overlay's extent equals the new mesh's extent and exactly one overlay is present
