## ADDED Requirements

### Requirement: A stored bin keeps its padding

A stored bin MUST keep its `padding` (mm) beside its other options: `create_bin`, `get_bin`,
`list_bins` and `replace_bin` MUST round-trip it, and a `bins` migration MUST add the column
with default 0 so a row stored before it reads 0. A bin body without `padding` MUST store 0.

#### Scenario: Padding round trips through the store

- **WHEN** a bin is stored with padding 2 and read back, and a bin is stored without it
- **THEN** the first reads `padding` 2 and the second reads `padding` 0
