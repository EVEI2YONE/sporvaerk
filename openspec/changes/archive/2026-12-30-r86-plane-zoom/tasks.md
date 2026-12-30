# Tasks — r86-plane-zoom

- [x] 1.1 `layout.ts`: `PlaneBox`, `planeViewBox`; tests.
  prove: `pnpm test -- planeViewBox`.
- [x] 1.2 `LayoutPlane.svelte`: wheel zoom about the cursor, floor-drag pan, − / % / + / Fit bar, handles at screen size, reset on a new grid.
  prove: browser below.
- [x] 1.3 Spec delta + docs.
  prove: `nix run .#openspec -- validate r86-plane-zoom --strict` → valid.
- [x] 1.4 `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red | `pnpm test -- planeViewBox` | `TypeError: (0 , planeViewBox) is not a function` (3 tests) |
| Green | `pnpm test`; `pnpm check`; `pnpm build` | 293 passed (22 files); svelte-check 0/0; built |
| Unit | `layout.test.ts` | identity viewBox `-8 -8 100 226`; 2× about (42, 105) mm gives `17 48.5 50 113` with the point at the same fraction; a 1000 mm pan clamps to the base box |
| Browser: zoom bar | bin view at 1920 × 1080 | `zoom-out`, `zoom-level` 100%, `zoom-in`, `zoom-reset` present; viewBox `-8 -8 142 226` (3×5 grid) |
| Browser: wheel zoom | wheel −300 at (666, 458) | level 162%, viewBox `8.95 26.47 87.87 139.85`; the millimetre point under the cursor stayed (36.47, 82.42) before and after |
| Browser: pan | drag the floor +60, −40 px | viewBox x 8.95 → 3.50, y 26.47 → 30.10; cursor `grabbing` mid-drag, `default` after |
| Browser: buttons | +, −, Fit | 162% → 186% → 162% → 100% with viewBox `-8 -8 142 226`; Fit disabled at 100% |
| Browser: pocket drag at 261% | pointer +40, +20 px, mmPerPx 0.0908 | x moved 40.83 → 44.46 (+3.63 mm = 40 px); y clamped by the keep-out at 106.51 |
| Browser: handle size | rotate handle at 100% and at 2000% | 24 × 24 px both (scaled by 1/zoom) |
| Browser: new grid resets | zoom 261%, click the turn handle (refit 3×5 → 5×4) | zoom back to 100% |
| Browser: screenshot | 1920 × 1080 | − 100% + Fit bar bottom-right of the 2D pane, matching the app style; no overlap with the pill or handles |
| Validate | `nix run .#openspec -- validate r86-plane-zoom --strict` | `Change 'r86-plane-zoom' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r86-plane-zoom --yes` | archived as `2026-12-30-r86-plane-zoom`; ui +1 added |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The plane's zoom is the trace editor's `ZoomState` measured in millimetres over the base box
  (the bin plus the 8 mm handle margin), so the two views share one zoom module; only the
  viewBox changes, and `toMm` keeps reading `getScreenCTM()`.
- The dev board was restored to its prior state after the browser runs (Wera 5 at 42, 105 and
  the Bahco 4 at 85.68, 105 in a 3×5 grid, zoom 100%).
