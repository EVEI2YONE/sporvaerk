## ADDED Requirements

### Requirement: The 2D plane zooms and pans

The 2D layout plane MUST zoom with the wheel about the cursor (50% to 2000%, the trace
editor's range) and with −/+/Fit buttons stepping about the centre, showing the percentage; a
drag on the floor MUST pan, clamped to the bin. A pocket, channel or handle MUST still be hit
where it is drawn at any zoom, and handles MUST keep their on-screen size. A new grid MUST
return to the fit view.

#### Scenario: The wheel zooms about the cursor

- **WHEN** the user scrolls over the plane
- **THEN** the view zooms about the cursor and the readout shows the percentage

#### Scenario: The floor drags the view

- **WHEN** the user drags the floor
- **THEN** the view pans, clamped to the bin, and the cursor shows grabbing

#### Scenario: The buttons step the zoom

- **WHEN** the user presses +, − or Fit
- **THEN** the view steps about the centre and Fit returns to 100%

#### Scenario: A pocket is still hit at a zoom

- **WHEN** a pocket is dragged at 200%
- **THEN** the placement follows the pointer in millimetres

#### Scenario: A new grid returns to fit

- **WHEN** the bin's grid changes
- **THEN** the zoom returns to 100%
