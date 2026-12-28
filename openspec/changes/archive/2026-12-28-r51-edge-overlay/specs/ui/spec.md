## ADDED Requirements

### Requirement: The 3D edge overlay is rebuilt with its mesh

The 3D view MUST redraw its edge overlay from the mesh geometry it currently shows, so that
when the bin changes the lines match the new solid. No overlay from an earlier mesh MUST
remain in the scene.

#### Scenario: A resized bin redraws its edges

- **WHEN** the 3D view shows a bin and then receives a mesh for a different grid
- **THEN** the edge overlay's extent equals the new mesh's extent and no line lies outside it

#### Scenario: The mode toggle recolours the same overlay

- **WHEN** the user switches the view between solid and edges
- **THEN** the edge overlay keeps the current mesh's outline and takes the colour of the mode

#### Scenario: A replaced mesh leaves no old lines behind

- **WHEN** the bin is regenerated twice with different geometry
- **THEN** the scene holds one edge overlay, carrying the newest geometry
