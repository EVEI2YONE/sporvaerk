# Tasks — r73-drawer-parametric-controls

- [ ] 1.1 Red tests first: the drawer helper tests in `ui/src/lib/drawer.test.ts` and the API header test.
  prove: `pnpm test -- drawer` fails on the missing exports; `cargo test -p sporvaerk-api max_depth` fails with no header.
- [ ] 1.2 `sporvaerk-geom`: `max_pocket_depth(height_units)` and `build_bin` clamps to it.
  prove: `cargo test -p sporvaerk-geom` green.
- [ ] 1.3 `sporvaerk-api`: every bin answer carries `x-sporvaerk-max-depth-mm`.
  prove: `cargo test -p sporvaerk-api max_depth` green.
- [ ] 1.4 `ui/src/lib/drawer.ts` + `api.ts`: slider spans, `depthSlider`, `parseMaxDepth`, `sliderValue`, `BinInfo.maxDepth`.
  prove: `pnpm test -- drawer` green.
- [ ] 1.5 `SliderField.svelte` + `BinStep.svelte`: sliders beside the fields, switches for the base booleans, wrapping field rows, hole/channel rows as field cards.
  prove: `pnpm check` 0 errors 0 warnings.
- [ ] 1.6 `ui/src/app.css`: spacing tokens; the drawer CSS reads them; fluid drawer column.
  prove: svelte-check clean; the drawer uses `var(--space-` tokens.
- [ ] 1.7 Spec deltas + docs: `ui` ADDED requirement, `geometry` ADDED requirement, `docs/manual-testing.md` §4, `ui/docs/design.md`, `nix/ui.nix`.
  prove: `nix run .#openspec -- validate r73-drawer-parametric-controls --strict`.
- [ ] 1.8 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
