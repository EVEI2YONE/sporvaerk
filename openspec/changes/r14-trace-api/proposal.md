# The trace surface: a photo, a scale and a tool — over HTTP

## Why

R13 built the tracing chain (paper, homography, model, contours) as a library. It was not
reachable from anywhere: no route accepted a photo, nothing stored the corners or the scale,
and the outline only existed in a Rust example. This change is the HTTP half of the three-step
MVP flow: `POST /api/traces` takes the photo and answers the corners it found, a sheet or a
caliper reference pins the scale, the model turns the mask into outlines in millimetres, and
the outline becomes a stored tool the bin endpoint already understands.

The scale has two core paths, both kept: the sheet (`/sheet`: four corners + A4/Letter/A3/
Tabloid) and the caliper reference (`/reference`: two points + a typed length, no warp).

## What Changes

- `sporvaerk-store` migration 5: a `traces` table — photo bytes, pixel size, corners, sheet,
  mode (`none`/`sheet`/`reference`), the reference pair, mm/px, and the traced outline;
  `create_trace`, `set_trace_detection`, `set_trace_sheet`, `set_trace_reference`,
  `set_trace_outline`, `get_trace`, `delete_trace`; the photo bytes are never serialized into
  an answer.
- `sporvaerk-trace`: a `Masker` trait (`ModelMasker` production, a stub in tests),
  `Photo::from_bytes`, `suggest_sheet` (A4/A3 share the ISO ratio: the smaller sheet wins
  unless the other is 1 % closer), `mask_and_trace`, `corrected_png`, `sniff_image_type`.
- `sporvaerk-api` `trace_api`: `POST /api/traces` (raw image body → 201 with corners and the
  suggested paper), `GET|DELETE /api/traces/{id}`, `POST /api/traces/{id}/sheet`,
  `POST /api/traces/{id}/reference`, `GET /api/traces/{id}/corrected` (PNG preview),
  `POST /api/traces/{id}/trace` (model choice, default `birefnet-general-lite`, runs on a
  blocking thread), `POST /api/traces/{id}/to-tool`. `AppState` carries an optional masker
  (503 when the models directory is missing, 409 for an unscaled trace, 409 for an unknown
  model or paper).
- `nix/models.nix`: the two model weights as fixed-output derivations (sha256 + md5 check)
  and `_module.args.ortLib`; `nix/backend.nix` bakes `SPORVAERK_MODELS_DEFAULT` and
  `ORT_DYLIB_PATH` into the binary, and `main.rs` falls back to the baked `ORT_DYLIB_PATH`
  before `ort` reads it; `packages.models` ships the directory.
- The shipped-binary smoke check uploads the legacy `tests/fixtures/a4-tool.jpg` through the
  API and proves corners, 0.1 mm/px, an isnet outline around 96 × 138 mm, a stored tool and a
  watertight bin.

## Out of scope

- The three-step UI page and the 3D viewer (R15).
- Finger-hole/channel editing from the traced outline.
