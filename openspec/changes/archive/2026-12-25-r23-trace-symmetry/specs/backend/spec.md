## ADDED Requirements

### Requirement: A trace may enforce symmetry

`POST /api/traces/{id}/trace` MUST accept an optional `symmetrize` boolean (default false).
When it is true the outline MUST be enforced mirror-symmetric before smoothing and the
answer MUST carry `symmetrize: true` and `symmetry { angle_deg, through: [x, y], score }`,
where `score` is the raw ring's self-mirror IoU in 0..1. The stored outline MUST be the
symmetric one. When the stored mask's ring cannot be split by an axis the answer MUST be
409 with a reason.

#### Scenario: A trace with symmetry on reports the fitted axis

- **WHEN** a scaled session is traced with `{"symmetrize": true}`
- **THEN** the answer's `symmetrize` is true, `symmetry.score` is between 0 and 1, and the
  outline's self-mirror IoU is at least 0.999

#### Scenario: A trace with symmetry off is unchanged

- **WHEN** a trace is asked with `{}` or `{"symmetrize": false}`
- **THEN** `symmetrize` is false, no `symmetry` object is returned, and the outline matches
  the r22 trace

### Requirement: Re-smoothing keeps the symmetry choice

`POST /api/traces/{id}/smooth` MUST accept an optional `symmetrize` boolean. When it is
absent the session's stored flag is used, so moving the smoothing slider keeps the symmetry
choice. The stored session MUST report the flag with the outline it holds.

#### Scenario: Re-smoothing keeps the stored symmetry flag

- **WHEN** a symmetric trace is re-smoothed with `{"level": 1.0}`
- **THEN** the answer is still symmetric, still reports `symmetry`, and the stored outline is
  the symmetric level-1.0 ring

#### Scenario: The stored session remembers the flag

- **WHEN** the session is read after a symmetric trace
- **THEN** it reports `symmetrize: true` with the outline it holds
