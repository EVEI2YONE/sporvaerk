# geometry spec delta — r11

## REMOVED Requirements

### Requirement: Each finger-hole shape matches the legacy generator's cut

**Reason**: the cut is specified on its own terms — a cut removes the volume of its own
outline (or the inscribed mesh of its own curve, within the tessellation tolerance), not the
volume an old implementation happened to produce. Replaced by *A cut removes the volume of its
own outline*.

## ADDED Requirements

### Requirement: One cut vocabulary and one outline primitive

Every finger hole and every bin-level channel MUST be the same type (`sporvaerk_core::Cut`
with `CutShape`), and every plan outline MUST be one rounded rectangle: a circle, square,
stadium and rounded square are that vehicle with different footprints and corner radii.

#### Scenario: The outline family is one rounded rectangle

- **WHEN** a square, a rectangle, a stadium and a rounded square are asked for their plan
  outline
- **THEN** each answers with width, height and corner radius (square 0, stadium half the
  short side, rounded square 20 % of the short side clamped to half); a circle and a drill
  answer with none

#### Scenario: One shape classification

- **WHEN** the workspace is searched for a shape enum
- **THEN** there is one (`CutShape` in `sporvaerk-core`); the geometry, store and API
  consume it

### Requirement: Curves are tessellated to a tolerance, not a segment count

A curve MUST be approximated so every chord's sagitta is at most `CURVE_TOLERANCE_MM`
(0.01 mm), with a segment count `n = pi / acos(1 − tol / r)` clamped to `[8, 256]`; no fixed
segment count may be used.

#### Scenario: The chord error holds the tolerance for every radius

- **WHEN** a drill removes the inscribed prism of its radius
- **THEN** the sagitta of the emitted arc is ≤ 0.01 mm for r 0.5..25, the segment count rises
  with the radius, and a tiny radius stays at 8 and a huge one at 256

### Requirement: A cut removes the volume of its own outline

A cut MUST remove exactly the volume of its own outline at the resolved depth — its own
prism for a rectangle or square, its own rounded-rectangle area for the outline family, its
sphere cap within 1 % for a ball dish, its filleted profile for the filleted rectangle. No
cutter carries an overshoot: its top is coplanar with the bin's top and the difference is
exact.

#### Scenario: A flat pocket removes exactly its prism

- **WHEN** a 40 × 20 pocket is cut at 20 mm in a 2×1×4 bin
- **THEN** the bin is smaller by 16000.000000 mm³ (1e-6) and watertight

#### Scenario: A bevelled edge is a bounded wedge

- **WHEN** a 42 × 24 pocket is bevelled at 0.5..4 mm
- **THEN** the bevel grows with the width, stays under the wedge bound around the perimeter,
  and every bevel is clamped to `pocket_depth − 1`
