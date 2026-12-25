# ui Specification

## ADDED Requirements

### Requirement: Confirming the scale traces the tool at once

Applying a paper scale or a caliper scale MUST post the scale and then trace with the chosen
model without another click, and the action buttons MUST read as working while both run. The
trace MUST NOT start when the scale request itself fails.

#### Scenario: One click after the corners

- **WHEN** four corners are set and Apply paper scale is clicked
- **THEN** the scale is stored, the trace runs in the same action, and the candidate list, the
  mask and the outline appear

#### Scenario: A failed scale does not trace

- **WHEN** the scale request fails
- **THEN** the error is shown and no trace starts

### Requirement: The mask is drawn over the photo

The traced result view MUST lay the mask PNG over the corrected photo as a translucent accent
wash under the outline rings, and MUST offer a checkbox that hides and shows it.

#### Scenario: The mask overlay appears on the corrected photo

- **WHEN** a trace answers `mask_url`
- **THEN** the result view shows the corrected photo, the mask image over it, and the picked
  outline ring on top

#### Scenario: The mask can be hidden

- **WHEN** the show-the-mask checkbox is cleared
- **THEN** the mask image is removed from the view and the outline ring stays

### Requirement: Both the scale view and the traced result zoom and pan

The scale view and the traced result view MUST both zoom about the cursor and pan, keep
separate zoom and pan state so switching tabs is lossless, zoom by 1.15 per notch over 50 % to
2000 %, and centre the photo when zoomed below fit.

#### Scenario: Zoom survives a tab switch

- **WHEN** the result view is zoomed to 162 % and the user switches to Adjust the scale and back
- **THEN** the result view is still at 162 %, and the scale view has its own zoom untouched

#### Scenario: Zooming out below 100 % centres the photo

- **WHEN** the photo is zoomed to 50 %
- **THEN** it is centred in its frame rather than pinned to a corner
