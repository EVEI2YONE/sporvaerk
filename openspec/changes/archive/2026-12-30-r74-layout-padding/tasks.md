# Tasks — r74-layout-padding

- [x] 1.1 Red tests first: the UI padding tests (drawer, board body, undo state) and the API padding tests.
  prove: `pnpm test -- drawer layoutState` failed; `cargo test -p sporvaerk-api padding` failed.
- [x] 1.2 `sporvaerk-api`: `padding` on `LayoutRequest`, `BinBody`, `BinForToolQuery`; fit + channel keep-out; 409 on negative.
  prove: `cargo test -p sporvaerk-api padding` 3 passed; full `cargo test -p sporvaerk-api` 96 passed.
- [x] 1.3 `sporvaerk-store`: migration 12 -> 13, `BinDraft`/`Bin` field, SQL round trip.
  prove: `cargo test -p sporvaerk-store` 30 passed.
- [x] 1.4 `ui/src/lib`: `PADDING_RANGE`, `cutoutSummary` padding, `BinOptions.padding`, `BinSaveBody.padding`, `BoardSnapshot.padding`, `binBody`, `sameBoard`, `sameBoardState`.
  prove: `pnpm test` 20 files / 269 passed.
- [x] 1.5 `BinStep.svelte`: Padding slider in the Cutout group, options/snapshot/adopt/applyBoard/undo.
  prove: `pnpm check` 0 errors 0 warnings.
- [x] 1.6 Spec deltas + docs: `geometry`, `backend`, `ui` ADDED requirements; `docs/manual-testing.md` §4.
  prove: `nix run .#openspec -- validate r74-layout-padding --strict`.
- [x] 1.7 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (ui) | `pnpm test -- drawer layoutState` | `Test Files 2 failed \| 18 passed (20)`; `Tests 3 failed \| 266 passed (269)`; `binBody(s).padding` was undefined |
| Red first (api) | `cargo test -p sporvaerk-api padding` | 3 failed: `a_layout_fit_takes_the_padding` left `2x1` right `3x1`; `a_negative_padding_is_refused`; `a_channel_keeps_the_padding_from_the_wall` |
| UI | `pnpm test`; `pnpm check` | 20 files / 269 passed; svelte-check 0 errors 0 warnings |
| API | `cargo test -p sporvaerk-api padding`; `cargo test -p sporvaerk-api` | 3 passed (93 filtered); 96 passed, 0 failed |
| Geom | `cargo test -p sporvaerk-geom` | 49 passed, 0 failed |
| Store | `cargo test -p sporvaerk-store` | 30 passed, 0 failed (migration 12 -> 13; the simulated v9 schema drops the new column) |
| Browser — slider | `padding-slider` read, set to 2 | min 0, max 10, step 0.5; field reads 2, thumb 2; Cutout summary `20 mm deep · clearance 1 mm · no chamfer · padding 2 mm` |
| Browser — request | fetch hooked, Generate bin pressed | layout body and stored-bin body both carry `"padding":2` |
| Browser — caveat | running dev binary predates this change | it ignores `padding`, so the grid did not grow there; the fit and keep-out are proven by the API tests |
| Validate | `nix run .#openspec -- validate r74-layout-padding --strict` | `Change 'r74-layout-padding' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r74-layout-padding --yes` | archived as `2026-12-30-r74-layout-padding`; backend +1, geometry +1, ui +1; +3 added, ~0, -0 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Not covered here

- Hand placements are not held to the padding keep-out: a named grid honours its placements as
  sent, and padding sizes the fit and the channel keep-out only (design row 4).
- The Nest tools button and the Optimise orientation group remain out of the drawer.
- The running dev server (pre-change release binary) ignores `padding` until restarted.
