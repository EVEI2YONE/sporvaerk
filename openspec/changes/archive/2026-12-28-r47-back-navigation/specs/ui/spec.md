## MODIFIED Requirements

### Requirement: The trace view is one workbench page

The trace view MUST render one page: the canvas in the centre and an inspector on the right,
with no numbered step bar, no Next control and no step heading. The header MUST carry exactly
one Back control and the Home · Trace stops.

#### Scenario: No wizard chrome on the trace view

- **WHEN** a photo has been uploaded and the trace view is shown
- **THEN** no Next button, no numbered step bar and no "Step 2" heading exist in the document,
  and exactly one back control is present in the header

#### Scenario: The inspector is the only control column

- **WHEN** the trace view is laid out at 1280 × 800
- **THEN** the document has no horizontal scrollbar and the canvas takes the width the
  inspector leaves

### Requirement: The pages around the workbench stay reachable without the step bar

With no step bar, the app MUST still offer a way out of the bin view: the header brand MUST
return to the home library, and the bin view MUST offer a return to the trace workbench while
a photo is in play — the header's Back control when the trace was the view left behind.

#### Scenario: The brand returns home

- **WHEN** the user presses the header brand on the trace or bin view
- **THEN** the home library is shown

#### Scenario: The bin view returns to the trace

- **WHEN** a photo is in play and the user presses the header's Back control on the bin view
- **THEN** the trace workbench is shown again

## ADDED Requirements

### Requirement: Every view offers a way back

The header MUST show one Back control on every view but home, labelled with its destination
(`← Back to home`, `← Back to the trace`, `← Back to the bin`), which MUST return to the view
last left behind and, with nothing behind it, to home. Beside it the Home · Trace · Bin stops
MUST jump straight to a view, the current one marked; the Trace stop MUST appear only while a
photo is in play. Home MUST show no Back control and no stops.

#### Scenario: Back returns to the view left behind

- **WHEN** the user goes from the trace workbench to a bin and presses Back
- **THEN** the workbench is shown again with its ring, and Back now reads `← Back to home`

#### Scenario: A library-opened bin goes back to home

- **WHEN** the user opens a stored tool from the home library and presses Back
- **THEN** the home library is shown

#### Scenario: The stops jump to a view

- **WHEN** the user is on the trace workbench and presses the Bin stop
- **THEN** the bin view is shown and the Bin stop is marked as the current view

#### Scenario: Home has no navigation chrome

- **WHEN** the home library is shown
- **THEN** no Back control and no stop indicator exist in the document

### Requirement: Navigation keeps the trace in play

Moving between views MUST NOT clear the photo, the trace session or the ring; only a new
upload replaces them. While a photo is in play and home is shown, home MUST offer a return to
the workbench.

#### Scenario: Going home keeps the ring

- **WHEN** the user presses the brand or Back on the trace workbench
- **THEN** home is shown with a return control and, pressed, the workbench still holds its ring

#### Scenario: A new upload replaces the old trace

- **WHEN** a photo is in play and the user uploads another photo
- **THEN** the new photo's trace replaces the previous one and home's return control is still
  offered
