# geometry spec delta — r6

## ADDED Requirements

### Requirement: A traced outline is smoothed before the clearance is grown

An outline MAY be smoothed: the ring reduced by Douglas-Peucker at `0.3 + level * 1.2` mm,
Chaikin-subdivided three times with corner influence bounded to 2 mm, then cleaned at
0.05 mm; the fit clearance MUST be grown after that, never before. The smoothing MUST be
selectable (default smoothed, level 0.5), and a ring of 8 points or fewer MUST be left alone.

#### Scenario: The smoothed rectangle is the legacy ring

- **WHEN** the 40 × 20 outline is smoothed at level 0.5
- **THEN** the ring has 16 points and matches the legacy generator's 16 points (each within
  1e-3)

#### Scenario: The smoothed bin matches the legacy generator

- **WHEN** the 40 × 20 outline is placed in a 2×1×4 bin with the defaults (lip + magnets),
  clearance 1
- **THEN** the pocket has area 920.9128 mm², the bin is 76515.085452 mm³ (±0.01) and the
  mesh is watertight

#### Scenario: Smoothing is a choice

- **WHEN** a tool is created with `smoothed: false`
- **THEN** its pocket is the exact 42 × 22 clearance-grown outline (bin 76453.3414 mm³) and
  the smoothed tool's bin is strictly larger (the rounded corners cut less)

#### Scenario: The tolerance follows the level, not the tool

- **WHEN** `smooth_epsilon` is evaluated at 0, 0.5, 1, −1 and 5
- **THEN** it is 0.3, 0.9, 1.5, 0.3 and 1.5 mm
