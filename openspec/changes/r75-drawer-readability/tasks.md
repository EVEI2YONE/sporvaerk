# Tasks — r75-drawer-readability

- [ ] 1.1 Red test: the `PARAM_HINTS` unit test (one short sentence per parameter).
  prove: `pnpm test -- drawer` fails on the missing export.
- [ ] 1.2 `ui/src/app.css`: `--text-xs/sm/md` tokens and `--control-h` 2.15rem.
  prove: tokens present in the built CSS.
- [ ] 1.3 `BinStep.svelte` + `SliderField.svelte`: every drawer rule reads the scale; summary in the UI font; padding up a notch.
  prove: browser: no text in the drawer under 12 px.
- [ ] 1.4 `drawer.ts`: `PARAM_HINTS`; labels, inputs, switches and group headings carry the hint as `title`; helper lines trimmed.
  prove: `pnpm test` green; browser: label `title` set.
- [ ] 1.5 Spec delta + docs: `ui` ADDED requirement; `docs/manual-testing.md` §4.
  prove: `nix run .#openspec -- validate r75-drawer-readability --strict`.
- [ ] 1.6 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
