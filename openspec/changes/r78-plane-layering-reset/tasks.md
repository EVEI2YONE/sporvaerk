# Tasks — r78-plane-layering-reset

- [ ] 1.1 Red tests: `reset.test.ts` (`rememberMove`, `rememberNudge`, `forget`, `prune`) and the `planeCursor('reset')` case.
  prove: `pnpm test -- reset layout` fails before the module exists.
- [ ] 1.2 `ui/src/lib/reset.ts` + `layout.ts` `PlaneTarget`/`planeCursor`.
  prove: `pnpm test -- reset layout` green.
- [ ] 1.3 `LayoutPlane.svelte`: channels after the tools; record on drag/turn/nudge; reset handles; prune effect.
  prove: `pnpm check` clean; browser: layering + reset flows.
- [ ] 1.4 Spec delta + docs: `ui` ADDED two requirements; `docs/manual-testing.md` §4.
  prove: `nix run .#openspec -- validate r78-plane-layering-reset --strict`.
- [ ] 1.5 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
