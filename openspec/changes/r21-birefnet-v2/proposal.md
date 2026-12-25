# Replace the tracing models with BiRefNet V2

## Why

The two local models were `birefnet-general-lite` (BiRefNet v1, a Swin-tiny backbone) and
`isnet-general-use` (IS-Net). BiRefNet V2 (ZhengPeng7, MIT) supersedes both: its full weight
uses a DINOv3-L backbone and the lite a DINOv3-S+, and on the probe photo the V2 models beat
the old birefnet-lite on precision (0.743 / 0.730 vs 0.718) and on how much cast shadow the
mask picks up (6.09 % / 7.27 % vs 8.45 %) while the full one is the strongest local mask.
The user wants to standardise on BiRefNet only — drop IS-Net and ship V2 full plus V2 lite.

## What Changes

- **`ModelChoice` becomes two BiRefNet V2 weights**: `birefnet-v2` (full, the default) and
  `birefnet-v2-lite` (faster). `isnet` and `birefnet-general-lite` are removed from the enum,
  the model lookup, the UI select and the default.
- **The packaged models are the V2 ONNX exports** fetched by sha256 and cross-checked by md5
  (`nix/models.nix`).
- **Outlines come back largest-first**: the API contract already says "the largest outline"
  is stored, but the code took the first contour the tracer emitted. V2 lite also highlights
  small things (the fixture's four registration dots) so the biggest region must lead.
- The UI labels, the default model, the API tests, the smoke check and the app docs name the
  V2 models.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `backend`: the trace model set and names.

## Impact

- `backend/crates/trace/src/model.rs`, `lib.rs`, `contours.rs`, `examples/photo_trace.rs`;
  `backend/crates/api/src/{trace_api.rs,lib.rs}`; `nix/models.nix`, `nix/checks.nix`;
  `ui/src/{App.svelte,components/TraceStep.svelte}`; `docs/{workflow,manual-testing}.md`.
- No API shape change; no schema or migration change.
