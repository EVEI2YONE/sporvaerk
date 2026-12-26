## REMOVED Requirements

### Requirement: The home page drops a photo straight into a traced outline

**Reason**: the owner asked that the trace start only after the paper corners (or the caliper
measurement) are confirmed; the auto path posted `/sheet` and `/trace` before anyone saw the
scale.

**Migration**: the same photo now lands on the Scale & trace step with the detected corners
seeded. The existing "Confirming the scale traces the tool at once" requirement is the
confirmation point: clicking Apply paper scale or Apply caliper scale stores the scale and
runs the trace in one action.

### Requirement: The home page shows the stages while the photo is processed

**Reason**: the stage strip existed only to narrate the automatic sheet → scale → trace path
that is removed.

**Migration**: none.

## ADDED Requirements

### Requirement: The home page only uploads the photo

The Home step MUST upload the dropped photo and open the Scale & trace step with the detected
paper corners seeded, and MUST NOT post a scale or a trace request until the user confirms the
scale.

#### Scenario: A photo lands on the scale step, untraced

- **WHEN** a photo of a tool on A4 paper is dropped on the Home uploader
- **THEN** the UI posts only the photo, opens the trace step on the paper corners view with the
  detected corners placed, and no `/sheet` or `/trace` request is made

#### Scenario: Confirming the corners starts the trace

- **WHEN** the user clicks Apply paper scale
- **THEN** the UI posts `/sheet` with the corners and then `/trace`, and shows the traced
  result
