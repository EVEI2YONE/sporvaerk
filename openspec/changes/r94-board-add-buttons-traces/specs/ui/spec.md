## MODIFIED Requirements

### Requirement: Each tool in the drawer's Tools group carries its trace

Every row of the drawer's Tools group MUST draw the tool's outline as a small trace beside
its name (the `ToolThumb` the home view uses, fitted to the outline's bounding box with a
10 % pad and stroked at 1.1 px on screen), and MUST still name the tool and its thickness.
The Board group's add buttons MUST draw the same trace before the tool's name.

#### Scenario: A tool's row shows its trace

- **WHEN** the drawer lists a tool with an outline
- **THEN** its row draws the outline in a 36 px square beside the name at a 1.1 px stroke, and
  the name and thickness read as before

#### Scenario: A tool with no outline

- **WHEN** a tool has no outline points
- **THEN** the row shows `no outline` in the thumbnail's place and still names the tool

#### Scenario: A board add button shows its trace

- **WHEN** the Board group offers an unplaced tool
- **THEN** its add button draws the outline in a 20 px square before `+ <name>` at a 1 px stroke
