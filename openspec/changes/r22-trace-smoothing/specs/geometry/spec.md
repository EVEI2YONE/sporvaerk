## MODIFIED Requirements

### Requirement: A traced outline is smoothed before the clearance is grown

An outline MAY be smoothed: the ring reduced by Douglas-Peucker at `0.3 + level * 1.2` mm,
Chaikin-subdivided three times with corner influence bounded to 2 mm, then cleaned at
0.05 mm; the fit clearance MUST be grown after that, never before. The smoothing MUST be
selectable (default smoothed, level 0.5), and a ring of 8 points or fewer MUST be left alone.
An outline with smoothing off MUST keep its vertices exactly. The smoothing rule lives in
`sporvaerk-core` so the tracer and the pocket share it.

#### Scenario: Smoothing a rectangle gives a rounded sixteen-point ring

- **WHEN** the 40 × 20 outline is smoothed at level 0.5
- **THEN** the ring has 16 points, each corner replaced by a rounded arc

#### Scenario: A smoothed pocket cuts the area of its own polygon

- **WHEN** the 40 × 20 outline is placed in a 2×1×4 bin with the defaults (lip + magnets),
  clearance 1
- **THEN** the bin is smaller than the bare shell by the smoothed pocket's own area × 20 mm
  (±0.01) and the mesh is watertight

#### Scenario: Smoothing is a choice

- **WHEN** a tool is created with `smoothed: false`
- **THEN** its pocket is the exact 42 × 22 clearance-grown outline and the smoothed tool's bin
  is strictly larger (the rounded corners cut less)

#### Scenario: The tolerance follows the level, not the tool

- **WHEN** `smooth_epsilon` is evaluated at 0, 0.5, 1, −1 and 5
- **THEN** it is 0.3, 0.9, 1.5, 0.3 and 1.5 mm

#### Scenario: An unsmoothed outline keeps its vertices exactly

- **WHEN** a 20-point traced outline is prepared with smoothing off
- **THEN** the prepared ring is the same points, unreduced
