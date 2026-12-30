# Tasks — r75-drawer-readability

- [x] 1.1 Red test: the `PARAM_HINTS` unit test (one short sentence per parameter).
  prove: `pnpm test -- drawer` failed on the missing export.
- [x] 1.2 `ui/src/app.css`: `--text-xs/sm/md` tokens and `--control-h` 2.15rem.
  prove: tokens present in the built CSS; `--muted` brightened to `#9aa5b5`.
- [x] 1.3 `BinStep.svelte` + `SliderField.svelte`: every drawer rule reads the scale; summary in the UI font; padding up a notch.
  prove: browser: no text in the drawer under 12 px.
- [x] 1.4 `drawer.ts`: `PARAM_HINTS`; labels, inputs, switches and group headings carry the hint as `title`; helper lines trimmed.
  prove: `pnpm test` green; browser: label `title` set.
- [x] 1.5 Spec delta + docs: `ui` ADDED requirement; `docs/manual-testing.md` §4.
  prove: `nix run .#openspec -- validate r75-drawer-readability --strict`.
- [x] 1.6 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Before (browser) | computed font sizes in the drawer | 13 elements under 12 px: field label 9.36, sec-val 9.36, chip 9.62, readout 10.14, switch text 10.66, tool row 10.66, drawer title 10.14, h5 10.4, placed count 10.14, snap 10.4, small 10.14, unit 9.36 |
| Red first (ui) | `pnpm test -- drawer` | 1 failed / 269 passed: `TypeError: Cannot convert undefined or null to object` on `Object.keys(PARAM_HINTS)` |
| UI | `pnpm test`; `pnpm check` | 20 files / 270 passed; svelte-check 0 errors 0 warnings |
| After (browser) | computed font sizes, every text-bearing element in the drawer | 0 under 12 px; labels, summaries, chips, units, helper lines, buttons 12 px; body text 13 px; section names 14 px |
| After (browser) | `.sec-val` font family and label titles | UI font (Inter) with tabular numerals; height units title `Each unit is 7 mm: 4 units make a 28 mm wall.`; padding slider title `Material kept between pockets and to the wall.` |
| Layout (browser 1440) | drawer and `.fields` measured | drawer 346 px; Cutout 4 fields at 147 px, 2 per row; Base switches 147 px side by side; no overflow; control row 29 px |
| Contrast | `--muted` on `--panel` | #8b95a5 5.7:1 → #9aa5b5 7.0:1 |
| Validate | `nix run .#openspec -- validate r75-drawer-readability --strict` | `Change 'r75-drawer-readability' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r75-drawer-readability --yes` | archived as `2026-12-30-r75-drawer-readability`; ui +1; +1 added, ~0, -0 |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Not covered here

- The root font size stays 13 px; the other steps keep their own sizes (the `--text-*` tokens
  are there for them to adopt).
- Summary wording is unchanged; the hint is the label's `title`, not visible helper text.
