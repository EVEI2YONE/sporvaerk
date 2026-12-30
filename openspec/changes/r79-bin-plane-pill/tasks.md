# Tasks — r79-bin-plane-pill

- [ ] 1.1 Red test: `binShortcuts.test.ts` (rows, V/C/G/? matching, modifiers).
  prove: `pnpm test -- binShortcuts` fails before the module exists.
- [ ] 1.2 `binShortcuts.ts`, generic parts (`Kbd`, `Pill`, `PillButton`, `PillField`), `BinPlanePill.svelte`, the three icons.
  prove: `pnpm test` green; `pnpm check` clean.
- [ ] 1.3 `BinStep.svelte`: pill in the 2D pane, plane keys, drawer loses the Snap select and + Add channel.
  prove: browser: pill centred at the top of the pane, controls work, drawer Board group has neither.
- [ ] 1.4 Spec deltas + docs + `nix/ui.nix` bundle grep.
  prove: `nix run .#openspec -- validate r79-bin-plane-pill --strict`.
- [ ] 1.5 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| (to fill) | | |
