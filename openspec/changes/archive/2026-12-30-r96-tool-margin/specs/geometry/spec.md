## ADDED Requirements

### Requirement: The tool margin keeps every pocket clear of the others and the wall

Every placed pocket MUST keep its margin footprint — the pocket grown by half the `padding` —
inside the bin interior and clear of every other pocket's footprint: the gap between two
pockets MUST be at least the padding (two tools share the band, so it is the padding and not
twice it), and padding 0 still forbids overlapping pockets. `tool_margin_shifts` MUST answer
the shifts that settle it, or None when they cannot be settled.

#### Scenario: Two pockets closer than the margin are pushed to the margin

- **WHEN** two 40 x 20 pockets sit 10 mm apart at padding 5
- **THEN** the second is shifted so the gap is 5 mm and the first does not move

#### Scenario: Two pockets that keep the margin are left alone

- **WHEN** two 40 x 20 pockets sit 5 mm apart at padding 5
- **THEN** every shift is zero

#### Scenario: A footprint through the wall keep-out is pulled inside

- **WHEN** a 40 x 20 pocket at y 12 in the interior 5..79 x 5..37 is given padding 5
- **THEN** its footprint's top is pulled to y 5, so the pocket's top is at y 7.5

#### Scenario: Three pockets all keep the margin

- **WHEN** three overlapping pockets are settled at padding 5 in a 195 x 195 interior
- **THEN** every pair's gap is at least 5 mm
