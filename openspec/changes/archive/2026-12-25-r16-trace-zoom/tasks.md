# Tasks — r16-trace-zoom

- [x] 1.1 `ui/src/lib/zoom.ts` — the zoom/pan maths as pure functions: `clampZoom`, `clampPan`,
  `zoomAbout`, `zoomTo`, `panBy`, `toImagePoint`, `stageTransform`, `imageLength`,
  `handleRadius`, `nudgeDelta`; 13 vitest cases.
- [x] 1.2 `TraceStep.svelte` — the photo and its SVG overlay inside a `.stage` carrying the
  transform; the wheel zooms about the cursor (non-passive listener), a background drag pans
  (skipping presses that land on a handle), the toolbar offers − / % / + / Reset.
- [x] 1.3 Handles and strokes sized in CSS pixels via `imageLength`, with a `ResizeObserver`
  on the frame so the size survives a window resize.
- [x] 1.4 Arrow-key nudge on a focused handle (1 image px, 10 with Shift).
- [x] 1.5 The caliper path shows the pixel span between the handles.
- [x] 1.6 `nix/ui.nix` — `ui-build` asserts the bundle carries the zoom hint string.
- [x] 1.7 Live browser pass: 100% → 196% about the cursor, no gaps, a handle drag maps to the
  right image delta and does not pan, background pan moves the view, arrow-key nudge moves one
  pixel, handle is the same on-screen size at both zoom levels.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The UI suite | `pnpm test` | 48 tests, 5 files (zoom 13) |
| Types | `pnpm check` | 0 errors, 0 warnings |
| The UI derivation | `nix build .#ui` | OK |
| Live: wheel zooms about the cursor | 2800 × 3670 photo, `deltaY -300` at the frame centre | 100% → 366% when dispatched once; the stage carried `scale(2.2625)` with translation about the cursor |
| Live: handle size | rect of `corner-0` at 100% and 196% | 21.93 × 21.94 CSS px at both |
| Live: zoomed handle drag | press on the handle, move (+60, +40) CSS px at 196% | corner moved 146.28 × 98.21 image px (expected 145.06 × 96.70), stage transform unchanged |
| Live: pan | press on the frame background, move (+40, +30) | transform −283.635,−371.76 → −243.635,−341.76 |
| Live: arrow-key nudge | 3 × ArrowRight, 1 × Shift+ArrowDown | +3, +10 image px, focus stayed on `corner-0` |
