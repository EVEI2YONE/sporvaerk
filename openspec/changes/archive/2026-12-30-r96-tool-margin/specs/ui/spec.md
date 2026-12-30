## ADDED Requirements

### Requirement: The plane draws each tool's margin band and stops a drag at it

The layout plane MUST draw each tool's margin band — the ring the API reports for it, dashed
and under the pocket — and MUST NOT let a dragged tool enter another tool's band: a preview
placement whose band overlaps another tool's band MUST be refused, keeping the last valid
preview.

#### Scenario: A tool's margin band is drawn

- **WHEN** the API reports a margin ring for a placed tool
- **THEN** the plane draws it as `margin-<tool>` under the pocket, dashed and never a target

#### Scenario: A drag into another tool's band stops

- **WHEN** a tool is dragged so its band would overlap another tool's band
- **THEN** the preview stays at the last placement that did not, and the drop posts that one

#### Scenario: Touching bands count as overlapping

- **WHEN** two rings share an edge or a vertex, or one lies inside the other
- **THEN** `ringsOverlap` answers true
