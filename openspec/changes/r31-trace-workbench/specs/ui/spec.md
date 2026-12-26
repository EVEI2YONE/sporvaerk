## REMOVED Requirements

### Requirement: The app is one three-step page with an always-visible step bar

**Reason**: the owner rejected the wizard chrome — the step bar, the "Step N of 3" hint and
the step heading repeated one fact three times and the hint wrapped inside the bar at 1440 px.

**Migration**: the view routing (`home`, `trace`, `bin`) stays internal to the app shell; the
trace view is one workbench page. An outline picked on the workbench is handed to the bin view
by its "Continue to bin" control, and the header brand returns to the home library.

## ADDED Requirements

### Requirement: The trace view is one workbench page

The trace view MUST render one page: the canvas in the centre and an inspector on the right,
with no step bar, no Back/Next controls and no step heading.

#### Scenario: No wizard chrome on the trace view

- **WHEN** a photo has been uploaded and the trace view is shown
- **THEN** no step bar, no Back or Next button and no "Step 2" heading exist in the document

#### Scenario: The inspector is the only control column

- **WHEN** the trace view is laid out at 1280 × 800
- **THEN** the document has no horizontal scrollbar and the canvas takes the width the
  inspector leaves

### Requirement: A collapsed inspector section keeps its resolved value

Each inspector section (Scale, Trace, Outline) MUST carry its resolved value in its summary so
a collapsed section still reports what it decided, and a section with no value yet MUST say so
in words.

#### Scenario: The Scale summary reports the sheet and rate

- **WHEN** a paper scale is confirmed and the Scale section is collapsed
- **THEN** its summary reads the sheet name and the millimetres per pixel the API returned

#### Scenario: The Trace summary reports the model and candidate count

- **WHEN** a trace has answered and the Trace section is collapsed
- **THEN** its summary reads the model name and the number of candidates

#### Scenario: The Outline summary reports the traced ring

- **WHEN** a trace has answered and the Outline section is collapsed
- **THEN** its summary reads the point count and the size in millimetres the API returned

#### Scenario: An unset Scale summary says so

- **WHEN** the photo has not been scaled yet
- **THEN** the Scale summary reads "not scaled yet"

### Requirement: The picked outline continues to the bin

While an outline is picked on the workbench, the inspector MUST offer one control that hands
it to the bin view; with no outline picked that control MUST NOT be offered.

#### Scenario: The picked outline goes on to the bin

- **WHEN** a trace has answered and the user presses the continue-to-bin control
- **THEN** the bin view is shown with the create-tool form for the picked outline

#### Scenario: Nothing picked offers no hand-off

- **WHEN** no outline is picked yet
- **THEN** the continue-to-bin control is not in the document

### Requirement: The pages around the workbench stay reachable without the step bar

With no step bar, the app MUST still offer a way out of the bin view: the header brand MUST
return to the home library, and the bin view MUST offer a return to the trace workbench while
a photo is in play.

#### Scenario: The brand returns home

- **WHEN** the user presses the header brand on the trace or bin view
- **THEN** the home library is shown

#### Scenario: The bin view returns to the trace

- **WHEN** a photo is in play and the user presses the return-to-trace control on the bin view
- **THEN** the trace workbench is shown again
