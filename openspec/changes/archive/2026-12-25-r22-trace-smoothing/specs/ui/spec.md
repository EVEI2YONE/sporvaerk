## ADDED Requirements

### Requirement: The trace step sets the outline's smoothing level

After a trace the Trace step MUST offer a smoothing slider over 0..1 (step 0.05, default 0.5)
and, when it is moved, MUST `POST /api/traces/{id}/smooth` with that level and replace the
drawn outlines with the answer. The slider MUST NOT re-run the trace model, and the outline a
tool is created from MUST be the outline at the level shown.

#### Scenario: Moving the slider redraws the outline at the new level

- **WHEN** the user moves the smoothing slider to 0.8 after a trace
- **THEN** the UI posts level 0.8 to `/smooth` and the drawn ring is the answer's outline at
  the same level

#### Scenario: The slider does not trace again

- **WHEN** the smoothing slider is moved
- **THEN** no `/trace` request is made and the model and candidate count in the status line
  are unchanged

#### Scenario: The slider starts at the level the trace used

- **WHEN** a trace answer carries `level` 0.5
- **THEN** the slider shows 0.5
