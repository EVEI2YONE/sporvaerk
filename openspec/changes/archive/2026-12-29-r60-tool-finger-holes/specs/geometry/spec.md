## MODIFIED Requirements

### Requirement: A stored finger hole rides on its tool into the bin

A tool MUST store its finger holes (its own frame); the tool→bin bridge MUST shift them with
the outline's centre shift, and the API MUST accept them on create and cut them into the bin.
`POST /api/tools/{id}/finger-holes` MUST replace the tool's holes with the posted list (an
empty list clears them; a missing tool is 404); each cut MUST be finite with a positive
radius and positive width/height when given, else 409.

#### Scenario: A stored cylinder cuts the bin

- **WHEN** a tool with a radius-3 cylinder hole is asked for its bin
- **THEN** the bin is watertight and the hole removed the inscribed prism of its radius at
  the cutout depth (a radius-3 drill: 563.04 mm³ at the 0.01 mm sagitta tolerance)

#### Scenario: A hole set after creation cuts the bin

- **WHEN** a stored tool with no holes is given a radius-3 cylinder through
  `POST /api/tools/{id}/finger-holes`
- **THEN** the tool now lists the hole and its bin is smaller by the same inscribed prism

#### Scenario: A bad hole is refused and an empty list clears

- **WHEN** the list holds a hole with radius 0 or a NaN coordinate
- **THEN** the answer is 409; with `[]` the tool's holes are empty and the answer is 200
