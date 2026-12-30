# Tasks — r80-plane-thin-strokes

- [ ] 1.1 `LayoutPlane.svelte`: non-scaling strokes and px widths for the pocket, channel, keep-out, floor, grid lines and the handle strokes.
  prove: browser at 1920 x 1080 and at 3440 x 1440: `vectorEffect` non-scaling-stroke, pocket 1.5 px at both.
- [ ] 1.2 Spec delta + docs.
  prove: `nix run .#openspec -- validate r80-plane-thin-strokes --strict`.
- [ ] 1.3 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
