## ADDED Requirements

### Requirement: A channel pinned to a tool rides that tool's move

A `Cut` MUST carry an optional `pinned_to` tool id. A channel pinned to a placed tool MUST be
carried by that tool's move: its centre turns about the tool's placement centre by the
rotation delta and shifts by the translation, and its own rotation adds the delta. The tool
MUST never be moved by its channel; a channel pinned to a tool that is not on the board MUST
be freed (its pin cleared).

#### Scenario: A pinned channel shifts with its tool

- **WHEN** a tool moves 8 mm right and 10 mm down and a channel is pinned 74 mm below it
- **THEN** the channel's centre moves by the same 8 and 10 mm and its rotation is unchanged

#### Scenario: A pinned channel turns with its tool

- **WHEN** the tool turns a quarter turn clockwise and the channel sits 74 mm below it
- **THEN** the channel sits 74 mm to the left of the tool's centre and its own rotation rises by 90

#### Scenario: The channel never moves the tool

- **WHEN** the pinned channel is moved or turned
- **THEN** the tool's placement is unchanged
