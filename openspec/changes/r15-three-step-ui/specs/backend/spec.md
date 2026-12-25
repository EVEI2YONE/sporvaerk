# backend Specification

## ADDED Requirements

### Requirement: A traced outline reports its position in the sheet

`POST /api/traces/{id}/trace` MUST answer the corrected photo's size in millimetres (`photo_mm`)
and, for each outline, its bounding-box centre in corrected-photo millimetres from the sheet's
top-left (`origin_mm`), beside the outline's points, holes and size.

#### Scenario: The A4 corrected photo is 210 x 297 mm

- **WHEN** a trace is scaled by an A4 sheet and traced
- **THEN** `photo_mm` is [210, 297] within 0.01 mm

#### Scenario: A stub rectangle's origin is its centre

- **WHEN** the model paints a 100 x 60 px rectangle at (1000, 1400) on the 2100 x 2970
  corrected photo (0.1 mm/px)
- **THEN** the outline's `origin_mm` is [105, 143] within 0.6 mm and sits inside `photo_mm`
