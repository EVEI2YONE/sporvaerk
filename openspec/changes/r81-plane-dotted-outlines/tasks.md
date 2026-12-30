# Tasks — r81-plane-dotted-outlines

- [ ] 1.1 `LayoutPlane.svelte`: dotted 1 px muted outlines for the pocket and the channel; fills 0.16; dragging fills 0.30.
  prove: browser: computed dasharray 1px/3px, width 1px, stroke rgba(...,0.55), fill 0.16; screenshot at 1920 and 3440.
- [ ] 1.2 Spec deltas + docs.
  prove: `nix run .#openspec -- validate r81-plane-dotted-outlines --strict`.
- [ ] 1.3 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
