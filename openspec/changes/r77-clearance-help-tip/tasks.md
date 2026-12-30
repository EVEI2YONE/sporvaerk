# Tasks — r77-clearance-help-tip

- [ ] 1.1 Red test: `PARAM_HINTS` lengths (≤ 120) and the clearance explanation; the presets tests go with the presets.
  prove: `pnpm test -- drawer` fails on the new assertions before the rewrite.
- [ ] 1.2 `HelpTip.svelte` (new) and `SliderField.svelte` (label row + tip).
  prove: `pnpm check` 0 errors 0 warnings; browser: tooltip appears on focus.
- [ ] 1.3 `BinStep.svelte`: remove the chips, `setClearance` and chip CSS; switches get the tip outside the label; `drawer.ts` drops the presets and rewrites the hints.
  prove: `pnpm test` green; browser: no chips, `?` beside Clearance/Magnets, pressing `?` leaves the switch alone.
- [ ] 1.4 Spec deltas + docs: REMOVED/MODIFIED/ADDED `ui`; `docs/manual-testing.md` §4.
  prove: `nix run .#openspec -- validate r77-clearance-help-tip --strict`.
- [ ] 1.5 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
