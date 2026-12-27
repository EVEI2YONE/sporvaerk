## ADDED Requirements

### Requirement: The bin view is a 2D layout beside the 3D solid

The bin view MUST render two panes side by side: a 2D plane of the bin on the left, drawing the
grid, every placed tool's pocket outline and a drag and a quarter-turn handle, and the 3D view of
the generated mesh on the right. Dragging a tool or turning it MUST post the new placement to
`/api/bins/layout` and replace the 3D mesh with the answer. The volume, triangle count, grid and
watertightness MUST be the `x-sporvaerk-*` header values, never computed in the UI.

#### Scenario: The bin opens on the placed tool

- **WHEN** a tool's bin is generated
- **THEN** the left pane shows the bin grid and that tool's pocket at its placed centre, and the
  right pane shows the mesh the API answered

#### Scenario: A drag moves the pocket and the mesh follows

- **WHEN** the user drags a placed tool 10 mm right in the 2D plane and releases it
- **THEN** the UI posts the new centre to `/api/bins/layout` and the 3D view shows the new mesh

#### Scenario: A quarter turn rotates the pocket

- **WHEN** the user presses the rotate handle
- **THEN** the placement's rotation goes up by 90 degrees, is posted, and the drawn pocket and
  the 3D mesh both show the turned tool

## REMOVED Requirements

### Requirement: The bin step creates the tool and shows the bin in 3D

**Reason**: replaced by "The bin view is a 2D layout beside the 3D solid" — the bin view is now
the two-pane layout, and the tool is created before it (one-click Generate bin from the trace).

**Migration**: none; the create-tool form and its scenario are gone from the bin step.
