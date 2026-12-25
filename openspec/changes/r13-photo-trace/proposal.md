# Photo to outline: paper, scale, mask, contours — the tracing backend

## Why

R12 shipped the tool-to-bin loop, but a tool still arrives as a pasted outline: the photo the
user actually has — a tool lying on a sheet of paper — went nowhere. The MVP is the three-step
flow Tooltrace and the legacy Tracefinity app make feel obvious: **upload a photo, give a
known length, get the outline**. This change is the backend half of that flow: the photo is
decoded, the paper is found, the sheet's known size gives the scale, the ONNX saliency model
isolates the tool, and its mask becomes an outline in millimetres.

Three decisions were taken with the user:

- the model runtime is `ort` against nixpkgs' `onnxruntime` (379 ms/image, one process) rather
  than a Python sidecar or `tract-onnx` (5.3 s/image, single-threaded);
- the default model is `birefnet-general-lite` (the strongest local model), with `isnet` kept
  as the fast option;
- the scale is either a detected sheet with draggable corners (A4 / Letter / A3 / Tabloid) or
  a two-point reference length typed in millimetres — both are core.

## What Changes

- New workspace crate `sporvaerk-trace`:
  - `paper`: the sheet is the largest bright, low-saturation region (paper is neutral, wood is
    coloured), closed and hole-filled so a dark tool on the sheet does not split it, reduced to
    its minimum-area rectangle; four `PaperSize`s; corners ordered TL, TR, BR, BL.
  - `warp`: a homography maps the sheet's quad to a top-down rectangle at 10 px/mm (0.1 mm per
    pixel), capped at 4096 px on the longest edge; a reference pair scales without warping.
  - `model`: `ModelSlot` wrapping a lazily-loaded ONNX Runtime session for
    `birefnet-general-lite` (sigmoid on its logits) or `isnet` (raw probabilities); input
    `[1,3,1024,1024]`, per-channel normalisation, min–max mask back at the photo's size;
    `model_path` resolves `$SPORVAERK_MODELS/<name>.onnx` or the packaged models dir.
  - `contours`: mask → close/open → Suzuki–Abe borders (imageproc) → drop regions under the
    minimum area (150 mm², capped at 5000 px) → Douglas–Peucker at 1.0 mm → outlines in
    millimetres centred on each outline's bounding box, holes kept.
  - `trace_mask` / `correct_from_corners` / `correct_from_reference` / `trace_corrected`.
- `examples/photo_trace.rs` proves the chain on a real photo without being part of the suite
  (the model is a 224 MB asset): `cargo run --release -p sporvaerk-trace --example photo_trace
  -- <photo> [model]`.

## Out of scope

- The HTTP endpoints and the three-step UI (next change, R14).
- The `birefnet-general-lite` / `isnet` weights as flake inputs (already fixed-output
  derivations on `main`; wired in when the API needs the path).
- Finger-hole or channel editing from the traced outline.
