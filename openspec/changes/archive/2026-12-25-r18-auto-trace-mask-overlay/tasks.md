# Tasks — r18-auto-trace-mask-overlay

- [x] 1.1 Store migration 6 (`mask BLOB` on `traces`), `Trace.mask_png` (`#[serde(skip)]`),
  `set_trace_mask`; 1 store test.
- [x] 1.2 `sporvaerk_trace::mask_png` writes the accent-tinted RGBA PNG (alpha = the mask);
  1 trace test.
- [x] 1.3 `GET /api/traces/{id}/mask` route, `mask_url` in the trace answer, 409 before a trace;
  API tests for the PNG size/tint and the refusal.
- [x] 1.4 UI: applying a sheet or caliper scale auto-traces with the selected model; the model
  select is shared state (`App.svelte`), the trace is timed and the mask rev bumped.
- [x] 1.5 UI: the traced result view lays the mask over the corrected photo under the outline
  rings, with a "show the mask overlay" checkbox.
- [x] 1.6 UI: both views zoom/pan through the same editor transform with separate zoom state;
  legacy numbers (1.15 per notch, 50 %–2000 %, centred below 100 %); `zoom.ts` + its tests.
- [x] 1.7 Live check on the user's photo: one click after the corners → mask + outline + list;
  zoom 162 % in the result view, pan, tab switch lossless, mask toggle, `mask` route 200 PNG.
- [x] 1.8 `nix flake check --keep-going` green; docs updated.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The backend suite | `cargo test -p sporvaerk-trace -p sporvaerk-store -p sporvaerk-api` | api 23, store 16, trace 14 |
| The UI suite | `pnpm test` | 50 tests, 5 files |
| Types | `pnpm check` | 0 errors, 0 warnings |
| Backend build | `nix build .#backend` | OK (`sporvaerk-0.1.0`) |
| UI build | `nix build .#ui` | OK (`sporvaerk-ui-0.1.0`) |
| Live: one click after the corners | port 8798, `PXL_20261223_140003606.jpg`, ISNet | Apply paper scale → 2.1 s → `isnet-general-use · 1 candidate · 1.9 s`, rectified photo + mask overlay + ring, candidate `60.4 × 198.5 mm / 37 pts` |
| Live: zoom + pan in the result view | wheel −300 at 45 %/40 % of the frame | 162 %, `translate(-163.26, -205.92) scale(1.61607)`; pan moved it to `-113.26, -165.92` |
| Live: tab switch keeps zoom | result 162 % → Adjust the scale → Traced result | scale view 100 % with 4 handles; result view restored at 162 % |
| Live: mask toggle | `mask-toggle` clicked off/on | overlay element removed then re-added |
| Live: mask route | `fetch('/api/traces/1/mask')` | 200 `image/png`, 169045 B |
| The gate | `nix flake check --keep-going` | all checks passed! |
