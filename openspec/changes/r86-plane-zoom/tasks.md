# Tasks — r86-plane-zoom

- [ ] 1.1 `layout.ts`: `PlaneBox`, `planeViewBox`; tests.
  prove: `pnpm test -- planeViewBox`.
- [ ] 1.2 `LayoutPlane.svelte`: wheel zoom about the cursor, floor-drag pan, − / % / + / Fit bar, handles at screen size, reset on a new grid.
  prove: browser: wheel zooms about the cursor, drag pans, buttons step, Fit resets, a pocket drags at 200%.
- [ ] 1.3 Spec delta + docs.
  prove: `nix run .#openspec -- validate r86-plane-zoom --strict`.
- [ ] 1.4 `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
