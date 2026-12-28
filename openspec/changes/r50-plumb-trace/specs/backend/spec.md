## ADDED Requirements

### Requirement: A traced outline lands plumb

A trace MUST straighten the ring's long axis onto the nearer of horizontal and vertical from
the area second moments of the filled ring (holes subtracted). The correction MUST be in
(−45°, 45°], and a ring whose axis ratio is below 1.1 MUST be left alone. Ring, holes and
symmetry axis turn by that angle before centring, so `origin_mm` stays on the tool. Every
traced outline MUST report `aligned_deg` in degrees.

#### Scenario: A tilted bar is straightened and reports its angle

- **WHEN** a 20° tilted bar mask is traced
- **THEN** `aligned_deg` is about −20, the ring comes back wider than it is tall, and a second
  measurement of the ring is ~0

#### Scenario: An already-plumb bar is left alone

- **WHEN** an axis-aligned rectangular mask is traced
- **THEN** `aligned_deg` is 0 and the ring keeps its width and height

#### Scenario: A square reports no rotation

- **WHEN** a square mask is traced
- **THEN** `aligned_deg` is 0.0 — a square has no long axis

### Requirement: The plumb angle is fixed at the trace

`POST /api/traces/{id}/trace` MUST store the largest outline's `aligned_deg` on the session;
`POST /api/traces/{id}/smooth` MUST reuse that stored angle instead of re-measuring it, and
`POST /api/traces/{id}/outline` (a hand edit) MUST leave it unchanged.

#### Scenario: A re-smooth keeps the stored angle

- **WHEN** a traced session is re-smoothed at another level
- **THEN** its `aligned_deg` is exactly the value the trace reported

#### Scenario: A hand edit keeps the stored alignment

- **WHEN** the outline is replaced by hand
- **THEN** the session's `aligned_deg` is unchanged
