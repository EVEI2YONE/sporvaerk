# Tasks — r84-free-turn-snap

- [x] 1.1 `layout.ts`: `TURN_SNAP_DEG`, `snapTurn`, `halfExtent` at any angle; tests.
  prove: `pnpm test -- snapTurn` and `layout.test.ts`.
- [x] 1.2 `LayoutPlane.svelte`: the turn handle drags to any angle, snaps, reads out; a click still turns 90°.
  prove: browser drags below.
- [x] 1.3 `sporvaerk-api`: any finite rotation on `/api/bins/layout` and `/api/bins`; tests.
  prove: `cargo test -p sporvaerk-api a_free_angle a_stored_bin_keeps`.
- [x] 1.4 Spec deltas (ui, geometry x2, backend) + docs.
  prove: `nix run .#openspec -- validate r84-free-turn-snap --strict` → valid.
- [x] 1.5 `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (UI) | `pnpm test -- snapTurn` | `TypeError: (0 , snapTurn) is not a function` (3 tests); `halfExtent turns with a free angle` expected 20 ≈ 21.21 |
| Red (API) | `cargo test -p sporvaerk-api a_free_angle a_stored_bin_keeps` | both FAILED (409 "not a whole quarter turn") |
| Green (UI) | `pnpm test` | 290 passed (22 files) |
| Green (API) | `cargo test -p sporvaerk-api` | 101 passed |
| Type check / build | `pnpm check`; `pnpm build` | 0 errors 0 warnings; built |
| Snap unit | `layout.test.ts` | 88→90, 82→82, 1.7→0, 358→0, 182→180, 271.7→270; 11.3→11.3, 45→45, -90→270, -8→352; window 0 and 12 respected |
| halfExtent unit | `layout.test.ts` | 45° → 21.21 × 21.21; 30° → 22.32 × 18.66 |
| Browser: drag to 37° | turn handle drag (pointer events) | placement header `5:84:105:37`; grid refit 4×5; readout `37°` while dragging, gone on release |
| Browser: drag to 88° | same | snapped to 90: header `5:105:42:90`, readout `90°` mid-drag |
| Browser: Shift-drag to 88° | shiftKey on the drag | stayed 88: header `5:105:42:88` (2-decimal angle), readout `88°` |
| Browser: click the handle | press + release, no move | +90: `88 → 178` |
| Browser: free-angle precision | drags from 88.29 → 30 → 60 → 88 → 0 | header reads exactly 30, 60, 88, 0 — after the `placedPoints` fix below |
| Bug found and fixed | the drawn outline at 30° was 1.09° off the drag | `placedPoints` centred the *unrotated* box on the placement while `placed_pocket` centres the *rotated* box; now both centre the turned box — drags land on the requested angle and the drawn box centre equals the placement (63, 105) at 30° |
| Browser: drawing vs cut | pocket path at 30° | drawn bbox centre (63, 105) = placement centre; 2D pocket and 3D cavity both 30°; grid 3×5 |
| Browser: screenshot | 1920 × 1080 | pocket turned 30°, centred, inside the bin; 3D cavity matches; no leftover readout |
| Validate | `nix run .#openspec -- validate r84-free-turn-snap --strict` | `Change 'r84-free-turn-snap' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r84-free-turn-snap --yes` | archived as `2026-12-30-r84-free-turn-snap`; ui ~1, geometry ~2, backend ~1 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The snap is measured against the bin (0/90/180/270 of the placement's rotation), as the
  legacy app's rule (`tracefinity` "Rotating a tool snaps to quarter turns and shows the angle")
  did; the tool's own straightness stays the tool's property (r50 trace plumb, r83 Straighten).
- Shift keeps the raw angle (2-decimal rounded), matching the legacy escape hatch.
- The dev server was rebuilt and restarted for the API change; the Wera placement in the dev
  DB was returned to rotation 0 afterwards.
