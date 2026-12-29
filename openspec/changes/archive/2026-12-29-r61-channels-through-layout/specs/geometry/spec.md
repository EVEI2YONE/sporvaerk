## ADDED Requirements

### Requirement: A stored bin keeps its channels

A stored bin MUST keep its bin-level channels (`channels` on the stored row): creating or
replacing a bin with a channel stores it, and reading the bin back returns the same cuts.

#### Scenario: A channel round-trips through the store

- **WHEN** a bin is created with one channel and read back
- **THEN** the stored bin lists the same channel; replacing it with two and reading back
  returns two

#### Scenario: A channel on the wall edge is clamped inside

- **WHEN** a bin is posted with a channel centred on the bin's wall edge
- **THEN** the answer's cut is the clamped channel (the bin stays watertight), not a hole
  through the wall
