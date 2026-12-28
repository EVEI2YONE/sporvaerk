## ADDED Requirements

### Requirement: The trace step states the alignment

The Outline section MUST show one plain line: `long axis straightened by N°` (one decimal,
the absolute `aligned_deg`) when the angle is at least 0.05°, else `long axis already plumb`.
It MUST offer no control over the alignment.

#### Scenario: The note names the straightened angle

- **WHEN** a traced outline reports an `aligned_deg` of −3.4
- **THEN** the Outline section reads `long axis straightened by 3.4°`

#### Scenario: An already-plumb trace says so

- **WHEN** a traced outline reports `aligned_deg` 0 (or below 0.05)
- **THEN** the Outline section reads `long axis already plumb`
