# Tasks — r17-trace-feedback

- [x] 1.1 Reproduce on the user's photo against a fresh server: upload 201 (2268 × 2785, corners
  on the sheet, paper a4) → `/sheet` 0.1 mm/px → `/trace {"model":"isnet"}` in 1.1 s, 37-point
  outline 60.4 × 198.5 mm; `{"model":"birefnet-general-lite"}` answers in ~28 s. The backend
  works; the browser showed the trace button flip back and nothing else.
- [x] 1.2 Rejected attempt: drawing the outline over the original photo via `origin_mm / mm_per_px`
  — different frames (homography), the ring missed the tool by tens of mm. Dropped, with the
  measurement recorded in design.md.
- [x] 1.3 `TraceStep.svelte` — after a successful trace the editor pane swaps to the corrected
  photo with the picked outline, behind a Result / Adjust the scale tab pair (Result active);
  the zoom toolbar hides on the result tab; a new scale clears the result and returns to the
  photo.
- [x] 1.4 `TraceStep.svelte` — the candidate list and the trace status (model · N candidates ·
  seconds) moved into the controls column under the trace button.
- [x] 1.5 `ui/src/lib/trace.ts` — `largestOutline`, `formatSeconds`; `App.svelte` picks the
  largest candidate by default. 3 new vitest cases (20 in `trace.test.ts`, 50 in the suite).
- [x] 1.6 Live check in a 1440 × 1000 browser: status `isnet-general-use · 1 candidate · 0.9 s`,
  one ring on the corrected photo, the outline aligned to the pliers, first candidate row at
  464 px (inside the viewport), Next enabled, no console errors.
- [x] 1.7 `nix flake check --keep-going` green.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Backend, user's photo | `POST /api/traces` → `/sheet` → `/trace {"model":"isnet"}` | 201, 0.1 mm/px, 37 pts, 60.4 × 198.5 mm, 1.1 s |
| Backend, default model | same with no model field | BiRefNet lite answers in ~28 s with one candidate |
| UI suite | `pnpm test` | 50 tests, 5 files |
| Types | `pnpm check` | 0 errors, 0 warnings |
| The UI derivation | `nix build .#ui` | OK |
| Live result on screen | 1440 × 1000, `PXL_20261223_140003606.jpg` | corrected photo + aligned blue outline, candidate row at 464 px, status line, Next enabled, `window.__errs` empty |
| The gate | `nix flake check --keep-going` | all checks passed! |
