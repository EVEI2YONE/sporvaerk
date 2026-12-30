# Tasks — r73-drawer-parametric-controls

- [x] 1.1 Red tests first: the drawer helper tests in `ui/src/lib/drawer.test.ts` and the API header test.
  prove: `pnpm test -- drawer` failed on the missing exports; `cargo test -p sporvaerk-api pocket_depth_ceiling` failed with the header removed.
- [x] 1.2 `sporvaerk-geom`: `max_pocket_depth(height_units)` and `build_bin` clamps to it.
  prove: `cargo test -p sporvaerk-geom` 49 passed.
- [x] 1.3 `sporvaerk-api`: every bin answer carries `x-sporvaerk-max-depth-mm`.
  prove: `cargo test -p sporvaerk-api pocket_depth_ceiling` 1 passed.
- [x] 1.4 `ui/src/lib/drawer.ts` + `api.ts`: slider spans, `depthSlider`, `parseMaxDepth`, `sliderValue`, `BinInfo.maxDepth`.
  prove: `pnpm test -- drawer` green.
- [x] 1.5 `SliderField.svelte` + `BinStep.svelte`: sliders beside the fields, switches for the base booleans, wrapping field rows, hole/channel rows as field cards.
  prove: `pnpm check` 0 errors 0 warnings.
- [x] 1.6 `ui/src/app.css`: spacing tokens; the drawer CSS reads them; fluid drawer column.
  prove: svelte-check clean; measured widths in the browser (evidence below).
- [x] 1.7 Spec deltas + docs: `ui` ADDED requirement, `geometry` ADDED requirement, `docs/manual-testing.md` §4, `ui/docs/design.md`, `nix/ui.nix`.
  prove: `nix run .#openspec -- validate r73-drawer-parametric-controls --strict`.
- [x] 1.8 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (ui) | `pnpm test -- drawer` | `Test Files 1 failed \| 19 passed (20)`; `Tests 6 failed \| 260 passed (266)`; `TypeError: (0 , parseMaxDepth) is not a function` |
| Red first (api) | `cargo test -p sporvaerk-api pocket_depth_ceiling` with the four header lines removed | `tests::a_bin_answer_reports_the_pocket_depth_ceiling ... FAILED`; 0 passed, 1 failed, 92 filtered |
| Geom | `cargo test -p sporvaerk-geom` | 49 passed, 0 failed |
| API | `cargo test -p sporvaerk-api pocket_depth_ceiling` | 1 passed, 0 failed (92 filtered) |
| UI | `pnpm test`; `pnpm check` | 20 files / 266 passed; svelte-check 0 errors 0 warnings |
| Browser — slider | `height-units-slider` set to 6 and input dispatched | field reads 6, summary `6 u · 2×4 · 84 × 168 mm`, thumb at 6 |
| Browser — clamp | 30 typed into the height-units field | field keeps 30, thumb clamps to 20 |
| Browser — switch | `magnets` clicked | `role=switch`; checked false, `aria-checked` false; summary `stacking lip · no magnets` |
| Browser — layout 1440 | drawer and `.fields` measured | drawer 346 px; Cutout: depth + chamfer 154 px side by side, clearance 320 px below; Base switches 154 px side by side |
| Browser — layout 1024 | drawer and `.fields` measured | drawer 260 px (clamp min); fields stack at 220 px |
| Browser — depth ceiling | running dev binary predates the header | slider showed the 20 mm fallback; the header itself is proven by the API test (`21.2500` at 4 u, `7.2500` at 2 u) |
| Validate | `nix run .#openspec -- validate r73-drawer-parametric-controls --strict` | `Change 'r73-drawer-parametric-controls' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` (run again after the switch-size tweak: `all checks passed!`) |
| Archive | `nix run .#openspec -- archive r73-drawer-parametric-controls --yes` | archived as `2026-12-30-r73-drawer-parametric-controls`; geometry +1, ui +1; +2 added, ~0, -0 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Not covered here

- Nest tools, the Optimise orientation group and the Padding slider: the layout route has no
  padding field and the bin view wires no nest action; the drawer grows them with the API.
- The running dev server (release binary from before this change) serves the new UI bundle
  but not the new header until it is restarted; the slider then shows the 20 mm fallback.
