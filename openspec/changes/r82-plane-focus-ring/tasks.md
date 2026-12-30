# Tasks — r82-plane-focus-ring

- [ ] 1.1 `LayoutPlane.svelte`: `outline: none` on the focused pocket, channel and handles; `:focus-visible` shows the element's own outline.
  prove: browser with `CSS.forcePseudoState` `focus-visible`: pocket outline none, stroke rgb(59,158,206); handle ring 2.5 px.
- [ ] 1.2 Spec delta + docs.
  prove: `nix run .#openspec -- validate r82-plane-focus-ring --strict`.
- [ ] 1.3 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
