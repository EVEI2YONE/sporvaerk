# backend spec delta — r13

## ADDED Requirements

### Requirement: A photo becomes an outline in millimetres

The tracing crate MUST decode a jpeg or png photo, find the sheet, scale it from the sheet's
known size (a perspective warp to a top-down 10 px/mm image) or from a two-point reference
length in millimetres, run the ONNX saliency model over the corrected photo, trace the mask's
borders, and return outlines in millimetres centred on each outline's bounding box, with
interior holes kept. It MUST drop regions under the minimum area (150 mm², capped at 5000 px)
and simplify each ring at 1.0 mm.

#### Scenario: A sheet's four corners give the scale

- **WHEN** four corners on a 1000×1400 photo span a 500×700 px rectangle of a sheet declared
  A4
- **THEN** the corrected image is 2100×2970 px and mm per pixel is 0.1

#### Scenario: A reference length scales without a warp

- **WHEN** two reference points are 200 px apart and the typed length is 100 mm
- **THEN** mm per pixel is 0.5, the photo is not warped, and the sheet size is unknown

#### Scenario: A mask becomes a centred outline

- **WHEN** a 100×60 px mask rectangle is traced at 0.5 mm/px
- **THEN** one outline comes back 50 × 30 mm (within 2 mm), centred on its bounding box

#### Scenario: A dark tool on the sheet does not split the paper mask

- **WHEN** a 20×200 px dark tool lies on a bright sheet in the photo
- **THEN** the detected sheet still spans the whole sheet, not the larger half

### Requirement: Paper is neutral-bright, and the tool is not paper

Sheet detection MUST threshold on brightness AND saturation (paper is bright and close to
grey; a coloured surface under it is not), MUST close small gaps and fill enclosed holes, and
MUST return corners ordered top-left, top-right, bottom-right, bottom-left.

#### Scenario: A wooden surface is not a sheet

- **WHEN** a bright sheet lies on a saturated warm brown surface
- **THEN** the detected quad is the sheet's bounds, not the frame's

#### Scenario: A dark frame has no sheet

- **WHEN** the photo is uniformly dark
- **THEN** detection returns no corners

### Requirement: The ONNX model runs in the Rust process

The model MUST run through `ort` against the system `onnxruntime`, lazily loaded once per
process, with `birefnet-general-lite` the default (its logits sigmoid-ed) and `isnet` the fast
option (probabilities as-is); input MUST be `[1,3,1024,1024]` normalised per channel and the
mask MUST come back at the photo's own size.

#### Scenario: The default model is the strongest local one

- **WHEN** a model choice is not given
- **THEN** it resolves to `birefnet-general-lite`

#### Scenario: Model names round-trip and unknown names are refused

- **WHEN** the model name is "isnet", "birefnet-lite", or "nope"
- **THEN** the first two resolve to their choices and the third resolves to none
