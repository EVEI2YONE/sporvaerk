# Tasks — r76-bin-view-fit

- [ ] 1.1 `BinStep.svelte`: `.pane { position: relative }`, `.fill { position: absolute; inset: 0; display: grid }`, wrap both pane children; `.placeholder { margin: auto }`.
  prove: browser at 1920 × 1080: no page scroll, panes inside the viewport, 2D plane fully drawn.
- [ ] 1.2 Spec delta + docs: `ui` ADDED requirement; `docs/manual-testing.md` §4.
  prove: `nix run .#openspec -- validate r76-bin-view-fit --strict`.
- [ ] 1.3 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
