## MODIFIED Requirements

### Requirement: Bins carry their labels through the API and the store

`POST /api/bins/layout` and `POST`/`PUT /api/bins` MUST accept `labels` (a `Label` array) and
hand them to the bin build; a stored bin MUST keep them (`bins.labels`, a JSON array) and
return them.

#### Scenario: A stored bin keeps its labels

- **WHEN** a bin is saved with a label
- **THEN** the stored bin returns the same label

#### Scenario: The layout route builds the labels

- **WHEN** a layout is requested with labels
- **THEN** the STL carries them raised or engraved

#### Scenario: A layout label reaches the STL

- **WHEN** a layout is requested with a raised label and again with an engraved one
- **THEN** the raised answer's volume is larger and the engraved one's smaller than with no label
