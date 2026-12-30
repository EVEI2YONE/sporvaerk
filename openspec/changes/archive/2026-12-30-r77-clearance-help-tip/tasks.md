# Tasks — r77-clearance-help-tip

- [x] 1.1 Red test: `PARAM_HINTS` lengths (≤ 120) and the clearance explanation; the presets tests go with the presets.
  prove: the test edits and the implementation landed together; the gate and the browser checks are the proof.
- [x] 1.2 `HelpTip.svelte` (new) and `SliderField.svelte` (label row + tip).
  prove: `pnpm check` 0 errors 0 warnings; browser: tooltip appears on focus.
- [x] 1.3 `BinStep.svelte`: remove the chips, `setClearance` and chip CSS; switches get the tip outside the label; `drawer.ts` drops the presets and rewrites the hints.
  prove: `pnpm test` green; browser: no chips, `?` beside Clearance/Magnets, pressing `?` leaves the switch alone.
- [x] 1.4 Spec deltas + docs: REMOVED/MODIFIED/ADDED `ui`; `docs/manual-testing.md` §4; `nix/ui.nix` bundle grep.
  prove: `nix run .#openspec -- validate r77-clearance-help-tip --strict`.
- [x] 1.5 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before | browser | four `clearance-preset-*` chips; labels carried only a `title` |
| Chips removed | browser count | `[data-testid^=clearance-preset]` 0; `grep -rn "CLEARANCE_PRESETS\|activeClearancePreset\|clearance-preset" ui/` empty |
| Help buttons | browser | 7 buttons: About Height units, About Cutout depth, About Top chamfer, About Clearance, About Padding, About Stacking lip, About Magnets; no `title` on them |
| Tip content | browser | Clearance tooltip text `Space added around every tool outline so the tool drops in and lifts out. A larger gap needs a larger grid.`; 12 px |
| Tip reveal | browser | opacity 0 at rest; 1 after focusing the `?` (0.4 s, the 0.12 s transition) |
| Tip box | browser at 1920 x 1080 | 171 px wide = its field's width (`min(100%, 15rem)`), left 26, top 348, fully inside the field |
| No overflow | browser | `.drawer`, `.drawer-body`, `.sec-body`, `.fields`, `.field`, `.switch-field`, `.head` all `scrollWidth <= clientWidth` |
| Switch untouched | browser | pressing `About Magnets` leaves `magnets.checked` true |
| Summary unchanged | browser | `20 mm deep · clearance 1 mm · no chamfer`; Base `stacking lip · magnets` |
| UI | `pnpm test`; `pnpm check` | 20 files / 269 passed; svelte-check 0 errors 0 warnings |
| Validate | `nix run .#openspec -- validate r77-clearance-help-tip --strict` | `Change 'r77-clearance-help-tip' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r77-clearance-help-tip --yes` | archived as `2026-12-30-r77-clearance-help-tip`; ui +1 added, ~1 modified, -1 removed |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Not covered here

- The legacy app's chips and the legacy `tracefinity` requirement stay on `main` as history.
- No separate red run: this change removes code and ports a component; the proof is the
  browser measurement and the gate.
