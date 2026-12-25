## ADDED Requirements

### Requirement: A trace releases its model memory between runs

`POST /api/traces/{id}/trace` MUST NOT retain the model's work buffers after the run: the
process's resident set MUST return to its pre-run level once the run finishes, so a second
trace with the same model on the same server does not exhaust memory.

#### Scenario: The second trace does not inherit the first trace's memory

- **WHEN** the same scaled trace is traced twice in a row on one server, with `isnet`
- **THEN** both answers are trace results, and the resident set after the second run is no
  larger than after the first
