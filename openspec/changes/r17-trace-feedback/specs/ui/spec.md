# ui Specification

## ADDED Requirements

### Requirement: A trace's result is shown in the editor pane

After a trace succeeds the Trace step MUST show the corrected (rectified) photo with the picked
candidate's outline drawn over it, in the outline's own frame, without the user scrolling, and
MUST let the user switch back to the scale view with the handles and zoom intact. The candidate
list MUST be in the controls column beside the pane, visible when the trace lands.

#### Scenario: The corrected photo with the outline is shown after a trace

- **WHEN** a trace answers one or more candidates
- **THEN** the editor pane shows the corrected photo with the picked outline drawn on it, and a
  Result / Adjust the scale tab pair is present with Result active

#### Scenario: The scale view comes back with its handles

- **WHEN** the user switches to Adjust the scale after a trace
- **THEN** the original photo with its handles, zoom and pan is shown again, and the trace result
  still exists

#### Scenario: The candidate list is on screen with the image

- **WHEN** the trace lands in a 1440 × 1000 window
- **THEN** the first candidate row is inside the viewport

#### Scenario: A new scale drops the stale result

- **WHEN** the user applies a sheet or caliper scale after a trace
- **THEN** the previous outline is cleared and the pane shows the original photo

### Requirement: The trace reports what it did

After a trace succeeds the Trace step MUST show beside the button the model used, the number of
candidates and the time the trace took, and MUST pick the largest candidate by default.

#### Scenario: The status names the model and the count

- **WHEN** a trace answers `n` outlines from model `m`
- **THEN** the status line names `m`, `n` candidates and a duration in seconds

#### Scenario: The largest candidate is picked

- **WHEN** a trace answers a 7.7 × 7.7 mm speck and a 96.1 × 138.2 mm tool
- **THEN** the tool is the picked candidate

#### Scenario: A failed trace shows the reason

- **WHEN** the trace request fails
- **THEN** the error is shown beside the button and no outline is drawn
