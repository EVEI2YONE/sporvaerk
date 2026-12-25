## MODIFIED Requirements

### Requirement: The app is one three-step page with an always-visible step bar

The UI MUST present the flow as one page with three steps — Home (the photo uploader and the
tool library), Scale & trace, and Bin & 3D — and a step bar that appears once a photo is in
play: each step's state (done, current, upcoming), a one-line hint of what to do now and
next, and Back / Next controls. A step chip MUST be jumpable only when every earlier step is
satisfied.

#### Scenario: A fresh page is on step one

- **WHEN** the page opens with nothing uploaded
- **THEN** Home is current and full width with no step bar and no sidebar, and the later
  steps are not reachable

#### Scenario: The steps advance with the work

- **WHEN** a photo is uploaded, then an outline is traced, then a tool exists
- **THEN** Home is done and Scale & trace is current, then Scale & trace is done and Bin & 3D
  is current, and only then is Bin & 3D reachable from its chip

#### Scenario: A stored tool opens the bin step with no photo

- **WHEN** a tool card on the Home library is chosen with nothing uploaded
- **THEN** the bin step is current, Back returns to Home, and the trace chip stays unreachable

## ADDED Requirements

### Requirement: The home page drops a photo straight into a traced outline

The Home step MUST show a photo drop zone (click, drag and drop, or the upload button) that
uploads the photo and, when the API's answer carries detected corners and a sheet name,
MUST scale the sheet and then trace the outline with no further click before presenting the
trace step. When no sheet was detected the trace step MUST open asking for the scale.

#### Scenario: A photo with a detected sheet lands on a traced outline

- **WHEN** a photo of a tool on A4 paper is dropped on the Home uploader
- **THEN** the UI posts the photo, then `/sheet` with the detected corners, then `/trace`, and
  the trace step shows the traced result with no click in between

#### Scenario: A photo without a sheet asks for the corners

- **WHEN** a photo with no detected sheet is dropped
- **THEN** the UI uploads it and opens the trace step at the scale step, and no `/trace`
  request is made until the scale is set

### Requirement: The home page shows the stages while the photo is processed

While the drop is running the uploader MUST list the stages (reading, finding the sheet,
scaling, tracing, done) in that order and mark the one in progress, then clear the list.

#### Scenario: The stages show what is happening

- **WHEN** the auto path is running
- **THEN** the uploader marks reading, finding the sheet, scaling and tracing in order, and
  the strip is gone once the trace step has taken over

### Requirement: The home page is the tool library

The Home step MUST list the stored tools as cards, each showing the tool's outline drawn from
its points, its name and one meta line (size in millimetres, point count, thickness), MUST
let the user filter the list by name and sort it, and MUST open the bin step for a tool whose
card is chosen. With no tools it MUST say so and point at the uploader.

#### Scenario: A stored tool is shown as a card and opens its bin

- **WHEN** the Home step opens with a stored tool that has an outline
- **THEN** its card draws the outline, its name and the size / point count / thickness line,
  and choosing it opens the bin step

#### Scenario: The filter narrows the cards by name

- **WHEN** the user types part of a tool's name in the filter
- **THEN** only the tools whose name contains it, case-insensitively, are shown, and a query
  that matches nothing says so

### Requirement: A tool can be added by hand from the home page

The Home step MUST offer "Add a tool by hand", opening a form for the name, the thickness and
an optional sample outline. Submitting MUST create the tool through `POST /api/tools`; an
empty name MUST show an error and create nothing.

#### Scenario: A tool is added by hand

- **WHEN** the user opens "Add a tool by hand", types a name and submits
- **THEN** `POST /api/tools` creates it, the card list includes it, and its bin step opens

#### Scenario: A name is required

- **WHEN** the form is submitted with an empty name
- **THEN** an error says a name is required and no tool is created

### Requirement: The home page's colours come from one token set

The UI's stylesheet MUST define its palette, type scale and radii as custom properties (an ink
base, a raised panel, a glass edge, one blue accent) and the components MUST read those
variables rather than literal colours.

#### Scenario: The bundle carries the token block

- **WHEN** `nix build .#checks.x86_64-linux.ui-build` runs
- **THEN** the built CSS contains `--accent: #3b9ece` and the bundle contains the Home copy
