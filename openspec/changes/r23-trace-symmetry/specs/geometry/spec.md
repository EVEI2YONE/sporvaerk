## ADDED Requirements

### Requirement: A traced outline can be enforced mirror-symmetric

`sporvaerk-core::symmetry` MUST fit a mirror axis to a closed ring — the ring's principal
axis, refined by a search over angle and offset that maximises the ring's self-mirror IoU —
split the ring at the axis, resample both halves by arc length, average them, and mirror
the averaged half into a closed symmetric ring. The result MUST be symmetric to within
1e-6 in the axis frame.

#### Scenario: A symmetric rectangle is already its own mirror

- **WHEN** a 40 × 20 rectangle is enforced symmetric
- **THEN** the result equals the rectangle (within 0.01 mm) and the score is 1.0

#### Scenario: An asymmetric ring becomes symmetric and keeps its area

- **WHEN** a ring with one side pushed out by 2 mm is enforced symmetric
- **THEN** every point's mirror is within 1e-6 of a point on the ring, and the area changes
  by less than 1 %

#### Scenario: The axis is recovered from a tilted, offset ring

- **WHEN** a symmetric ring is rotated by 20° and shifted 3 mm
- **THEN** the fitted axis angle is within 0.5° of 20° and its offset is within 0.5 mm

### Requirement: The symmetry rule refuses a ring it cannot split

A ring that does not cross the axis exactly twice MUST be refused as `NoAxis`; a ring of
fewer than 8 points MUST be refused. A refusal MUST never fall back to the un-symmetrised
ring.

#### Scenario: A ring the axis cannot split is refused

- **WHEN** a ring whose shape does not cross any candidate axis twice is enforced symmetric
- **THEN** the rule answers `NoAxis`

### Requirement: Symmetry is a trace option applied before smoothing

`trace_mask` and `trace_corrected_mask` MUST take a `symmetrize` flag. When it is true the
mask ring is converted to millimetres and enforced symmetric BEFORE the smoothing pass; the
smoothing then runs on the symmetric ring. When it is false the trace is unchanged. A trace
whose ring cannot be enforced MUST be refused, never silently un-symmetrised.

#### Scenario: A symmetric trace stays symmetric after smoothing

- **WHEN** an asymmetric mask is traced at level 0.5 with `symmetrize: true`
- **THEN** the returned outline is mirror-symmetric (self-mirror IoU ≥ 0.999) and its
  bounding box is within 1 mm of the unsymmetrised trace's

#### Scenario: Without the flag nothing changes

- **WHEN** the same mask is traced with `symmetrize: false`
- **THEN** the outline is the r22 outline, and the answer carries `symmetrize: false` and no
  symmetry info
