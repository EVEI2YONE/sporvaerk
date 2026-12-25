## ADDED Requirements

### Requirement: The trace step can enforce symmetry on the outline

After a trace the Trace step MUST offer an "Enforce symmetry" checkbox (data-testid
`symmetrize`). Toggling it MUST `POST /api/traces/{id}/smooth` with the current level and the
new `symmetrize` value (no model re-run) and replace the drawn outlines with the answer. When
the answer carries a symmetry score the step MUST show it ("Symmetry 94.7 %"). The outline a
tool is created from MUST be the outline drawn at the shown smoothing level and symmetry
setting.

#### Scenario: Turning symmetry on redraws the outline symmetrically

- **WHEN** the user ticks Enforce symmetry after a trace
- **THEN** the UI posts `{level, symmetrize: true}` to `/smooth`, no `/trace` request is
  made, and the drawn ring is the answer's outline

#### Scenario: The score is shown when symmetry is on

- **WHEN** the answer carries `symmetry.score` 0.947
- **THEN** the step shows "Symmetry 94.7 %"

#### Scenario: Turning symmetry off restores the raw outline

- **WHEN** the user unticks Enforce symmetry
- **THEN** the UI posts `symmetrize: false` and the drawn outline is the unsymmetrised one
