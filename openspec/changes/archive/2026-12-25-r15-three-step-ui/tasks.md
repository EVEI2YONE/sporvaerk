# Tasks — r15-three-step-ui

- [x] 1.1 `sporvaerk-trace`'s `Outline` carries `origin_mm` (its bounding-box centre in corrected
  photo mm); `Traced` answers `photo_mm` and each `TracedOutline` its `origin_mm`; the api test
  asserts the A4 photo is 210 × 297 mm and the stub rectangle's origin sits at [105, 143].
- [x] 1.2 `ui/src/lib/flow.ts` — the three steps, their states and reachability, the one-line
  hint, Next/Back; 7 vitest cases.
- [x] 1.3 `ui/src/lib/trace.ts` — corner ordering, clamping, the overlay ring path, the fit
  distance, the orbit limits, the grid, the five view angles; 15 vitest cases.
- [x] 1.4 `ui/src/lib/api.ts` — the seven trace routes typed (`uploadTrace`, `setTraceSheet`,
  `setTraceReference`, `tracePhoto`, `traceToTool`, `correctedPreviewUrl`).
- [x] 1.5 `StepBar.svelte`, `PhotoStep.svelte`, `TraceStep.svelte` (both scale paths with drag
  handles, the corrected-photo overlay, the candidate list), `BinStep.svelte`.
- [x] 1.6 `BinViewer.svelte` at legacy parity: centred mesh, z = 0, −90° about X, 30° edges,
  solid/edges toggle, Home/Top/Front/Right/Fit, grid floor, axis gizmo, hemisphere + directional
  light, orbit limits scaled to the radius.
- [x] 1.7 `App.svelte` — the one page: step bar above, tool library sidebar, the three steps
  stacked, choosing a stored tool opens the bin step.
- [x] 1.8 `nix/ui.nix` — `ui-tests` runs `pnpm test` and `pnpm check`; `ui-build` greps the bundle
  for `/api/traces`, the step labels and both scale paths.
- [x] 1.9 Live browser pass on `tests/fixtures/a4-tool.jpg`: upload → corners → scale 0.1 mm/px →
  isnet trace → two candidates → overlay → create tool → bin → 3D view.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The UI suite | `pnpm test` | 35 tests, 4 files |
| Types | `pnpm check` | 0 errors, 0 warnings |
| The build | `pnpm build` | dist/ built in 3.19 s |
| The backend suite | `cargo test` (api/trace) | 22 api + 13 trace |
| The backend binary | `nix build .#backend` | OK |
| The UI derivation | `nix build .#ui` | OK |
| Live flow in the browser | `sporvaerk --port 8795`, `tests/fixtures/a4-tool.jpg` | Step 1 → Step 2 → Step 3: A4 corners, 0.1000 mm/px, isnet 96.1 × 138.2 (16 pts) + 7.7 × 7.7 (8 pts), overlay aligned on the tool, tool created, bin 487188.6 mm³, 13936 tris, 3x4 grid, viewer with grid + edges + gizmo |
| Caliper path in the browser | drag a handle, 50 mm | 0.0413 mm/px, hint "scale set — run the trace" |
