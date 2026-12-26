## MODIFIED Requirements

### Requirement: A trace's result is shown in the editor pane

After a trace the Trace step MUST show the corrected photo with the picked outline drawn over it, in the outline's own frame, without the user scrolling, and MUST let the user return to the scale view with its handles and zoom intact. The Scale section's summary MUST offer one view control labelled with where it goes, never a "Traced result" button; the canvas toolbar MUST NOT hold it. With several candidates the picker MUST sit in the controls column when the trace lands.

#### Scenario: The corrected photo with the outline is shown after a trace

- **WHEN** a trace answers one or more candidates
- **THEN** the editor pane shows the corrected photo with the picked outline drawn on it, and a
  single "Adjust the scale" control is present in the Scale section's summary with no button
  labelled "Traced result"

#### Scenario: The scale view comes back with its handles

- **WHEN** the user presses the "Adjust the scale" control in the Scale summary after a trace
- **THEN** the original photo with its handles, zoom and pan is shown again, the control reads
  "← Back to the traced result", the Scale section is open, and the trace result still exists

#### Scenario: The canvas toolbar holds only zoom after a trace

- **WHEN** a trace has answered and the result view is shown
- **THEN** the canvas toolbar holds the zoom controls only — no scale-mode pair and no view
  control — and the zoom cluster stays at the toolbar's right edge

#### Scenario: The candidate list is on screen with the image

- **WHEN** the trace lands with several candidates in a 1440 × 1000 window
- **THEN** the first candidate row is inside the viewport

#### Scenario: A new scale drops the stale result

- **WHEN** the user applies a sheet or caliper scale after a trace
- **THEN** the previous outline is cleared and the pane shows the original photo
