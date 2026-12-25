# backend Specification

## ADDED Requirements

### Requirement: A trace's mask is served for the overlay

`POST /api/traces/{id}/trace` MUST answer a `mask_url` naming the traced mask, and
`GET /api/traces/{id}/mask` MUST return that mask as an RGBA PNG the corrected photo's size,
tinted with the UI accent and the mask value as alpha. The mask MUST be stored on the trace
session so a refresh does not re-run the model, and a mask request before a trace MUST be
refused with 409.

#### Scenario: The mask PNG is the corrected photo's size and the accent tint

- **WHEN** a scaled A4 trace is run with the stub masker
- **THEN** `GET /api/traces/{id}/mask` answers `image/png`, the PNG decodes to 2100 × 2970,
  and a masked pixel's RGBA is the accent colour with alpha 255 while an unmasked pixel is
  alpha 0

#### Scenario: A mask is refused before a trace

- **WHEN** `GET /api/traces/{id}/mask` is asked of a session that has not been traced
- **THEN** the status is 409

#### Scenario: The mask is stored with the session

- **WHEN** a trace has stored a mask and the session is read back
- **THEN** its `mask_png` is the bytes that were stored, and a missing session is not found
