# backend spec delta — r14

## ADDED Requirements

### Requirement: A photo is uploaded and its sheet found

`sporvaerk-api` MUST accept a raw jpeg/png body on `POST /api/traces` and answer 201 with the
stored session plus the sheet's corners (TL, TR, BR, BL) and the suggested paper size. An
empty or undecodable body MUST be refused with 409, and the photo bytes MUST NOT appear in any
JSON answer.

#### Scenario: The upload finds the sheet

- **WHEN** a 300×400 photo of a 200×280 px bright neutral sheet on a saturated background is
  posted to `/api/traces`
- **THEN** the answer is 201, the corners span the sheet, the suggested paper is a4, and the
  photo bytes are not in the JSON

#### Scenario: The sheet scale is the paper's

- **WHEN** the four corners are posted to `/sheet` with paper a4
- **THEN** the trace reports mode sheet, paper a4 and mm/px 0.1 on the 10 px/mm corrected photo

#### Scenario: The caliper scale warrants its own length

- **WHEN** two points 200 px apart are posted to `/reference` with 50 mm
- **THEN** the trace reports mode reference, no sheet and mm/px 0.25

### Requirement: A trace is scaled by a sheet or by a caliper pair

The scale MUST be settable either by a sheet (`POST /api/traces/{id}/sheet`: four corners and
one of A4/Letter/A3/Tabloid, answering `mode: sheet` and mm/px) or by a reference pair
(`POST /api/traces/{id}/reference`: two points and a positive length, answering `mode:
reference` and `length_mm / |end − start|`). An unknown paper, a pair closer than 5 px or a
non-positive length MUST be refused with 409. An unscaled trace MUST answer 409 on `/trace`; a
missing models directory MUST answer 503.

#### Scenario: The sheet is unknown

- **WHEN** the sheet route is given paper "b5"
- **THEN** the answer is 409

#### Scenario: The caliper pair is too short or zero

- **WHEN** the reference route is given two points 1.4 px apart, or a length of 0
- **THEN** both answers are 409

#### Scenario: No scale, no trace

- **WHEN** `/trace` is called before any scale is set
- **THEN** the answer is 409, not a 503

### Requirement: A scaled trace runs the model and stores an outline

`POST /api/traces/{id}/trace` MUST run the saliency model (default `birefnet-general-lite`,
`isnet` optional), return the candidate outlines in millimetres with their bounding boxes,
store the largest outline on the session, and `POST /api/traces/{id}/to-tool` MUST create a
stored tool from it. `GET /api/traces/{id}/corrected` MUST answer the corrected photo as a
PNG.

#### Scenario: A stub mask becomes an outline and a tool

- **WHEN** the model paints a 100×60 px rectangle on a 2100×2970 corrected photo at 0.1 mm/px
- **THEN** `/trace` answers one outline about 10 × 6 mm, stores it on the session, and
  `/to-tool` creates a tool carrying the same point count

#### Scenario: The tool bin is watertight

- **WHEN** the stored tool's outline is used on `/api/tools/{id}/bin`
- **THEN** the bin is watertight and reports its grid, volume and triangle count

### Requirement: The binary ships its models and its runtime

The flake MUST ship the two model weights as fixed-output derivations and bake
`SPORVAERK_MODELS_DEFAULT` and `ORT_DYLIB_PATH` into the binary, with `SPORVAERK_MODELS` and
`ORT_DYLIB_PATH` still overridable at run time. The shipped binary's smoke check MUST upload
`tests/fixtures/a4-tool.jpg`, read its corners, set the sheet scale to 0.1 mm/px, trace with
`isnet` to an outline and store a watertight tool bin.

#### Scenario: The packaged binary traces without a wrapper

- **WHEN** the nix-built `sporvaerk` binary is started with no `ORT_DYLIB_PATH` or
  `SPORVAERK_MODELS` in its environment
- **THEN** it loads `libonnxruntime.so` from the baked path and finds the baked models
  directory
