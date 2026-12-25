## ADDED Requirements

### Requirement: A cast shadow is trimmed off the traced mask

`POST /api/traces/{id}/trace` MUST remove a cast shadow's pixels from the mask before
tracing the outline and before serving `GET /api/traces/{id}/mask`: a pixel is shadow-hued
when it is dark relative to the paper and its blue/green ratio is not below the paper's, and
only shadow-hued pixels connected to the tool's own (hue-shifted) material are removed, at
most 4 mm deep. A tool whose own hue matches the paper MUST NOT be trimmed.

#### Scenario: A shadow fringe is trimmed off the mask

- **WHEN** a dark tool has paper-hued cast shadow beside it and the model's mask covers both
- **THEN** the traced mask and the served mask PNG pull back to the tool's edge

#### Scenario: A neutral-black tool is not trimmed

- **WHEN** a tool is the paper's own hue (neutral black, grey or white)
- **THEN** the mask is unchanged: the shadow rule never fires on it

#### Scenario: A photo with no shadow is unchanged

- **WHEN** the mask covers only the tool and no shadow-hued fringe touches it
- **THEN** every outline and the served mask are what the model returned
