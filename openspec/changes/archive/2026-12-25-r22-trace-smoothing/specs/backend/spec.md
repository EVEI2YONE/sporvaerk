## MODIFIED Requirements

### Requirement: A photo becomes an outline in millimetres

The tracing crate MUST decode a jpeg or png photo, find the sheet, scale it from the sheet's
known size (a perspective warp to a top-down 10 px/mm image) or from a two-point reference
length in millimetres, run the ONNX saliency model over the corrected photo, trace the mask's
borders, and return outlines in millimetres centred on each outline's bounding box, interior
holes kept. It MUST drop regions under the minimum area (150 mm², capped at 5000 px) and
smooth each ring at the caller's level.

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

### Requirement: A mask ring is smoothed at a caller's level

The tracing crate MUST smooth each traced ring in millimetres with the pocket's own rule at a
level in 0..1 (default 0.5): Douglas-Peucker at `0.3 + level * 1.2` mm, Chaikin support points
2 mm in from each corner, three Chaikin iterations, and a 0.05 mm clean. A finer level keeps
more points; the smoothed ring MUST stay centred on its bounding box.

#### Scenario: The smoothing level sets how many corners the ring keeps

- **WHEN** a mask ring with sawtooth steps is traced at level 0 and at level 1
- **THEN** the level-1 outline has fewer points than the level-0 outline, and both stay centred

### Requirement: A scaled trace runs the model and stores an outline

`POST /api/traces/{id}/trace` MUST run the saliency model (default `birefnet-v2`,
`birefnet-v2-lite` optional, as specified under the model requirement), return the candidate
outlines in millimetres with their bounding boxes, store the largest outline on the session,
and `POST /api/traces/{id}/to-tool` MUST create a stored tool from it with smoothing off (the
outline is already the smoothed shape the user saw). `GET /api/traces/{id}/corrected` MUST
answer the corrected photo as a PNG.

#### Scenario: A stub mask becomes an outline and a tool

- **WHEN** the model paints a 100×60 px rectangle on a 2100×2970 corrected photo at 0.1 mm/px
- **THEN** `/trace` answers one outline about 10 × 6 mm, stores it on the session, and
  `/to-tool` creates a tool carrying the same point count

#### Scenario: The tool bin is watertight

- **WHEN** the stored tool's outline is used on `/api/tools/{id}/bin`
- **THEN** the bin is watertight and reports its grid, volume and triangle count

## ADDED Requirements

### Requirement: A trace's outline is re-smoothed from its stored mask

`POST /api/traces/{id}/smooth` MUST take a `level` in 0..1, re-derive the outlines from the
session's stored mask without running the model, store the largest outline with its level and
answer the `Traced` shape carrying that level. `POST /api/traces/{id}/trace` MUST accept an
optional `level` (default 0.5) and echo it back. A level outside 0..1, a session with no
stored mask, or a mask that traces to nothing MUST be refused with 409.

#### Scenario: A higher level re-smooths the stored mask without the model

- **WHEN** a traced session is smoothed at level 1.0
- **THEN** the answer's `level` is 1.0, its outline is the level-1.0 smoothing of the stored
  mask, and the session's stored outline is the new one

#### Scenario: The trace accepts a level and echoes it

- **WHEN** a trace is asked with `{"level": 0.25}`
- **THEN** the answer's `level` is 0.25 and its outline is the level-0.25 smoothing

#### Scenario: A level outside 0..1 is refused

- **WHEN** `/smooth` or `/trace` is given a level of 1.5 or −0.1
- **THEN** the status is 409

#### Scenario: A smooth before any trace is refused

- **WHEN** `/smooth` is asked of a session that has no stored mask
- **THEN** the status is 409
