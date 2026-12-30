# Tasks — r78-plane-layering-reset

- [x] 1.1 Red tests: `reset.test.ts` (`rememberMove`, `rememberNudge`, `forget`, `prune`) and the `planeCursor('reset')` case.
  prove: `pnpm test -- reset` failed (`Cannot find module './reset'`).
- [x] 1.2 `ui/src/lib/reset.ts` + `layout.ts` `PlaneTarget`/`planeCursor`.
  prove: `pnpm test` 280 passed.
- [x] 1.3 `LayoutPlane.svelte`: channels after the tools; record on drag/turn/nudge; reset handles; prune effect; `BinStep.place` accepts the grid a reset carries.
  prove: `pnpm check` clean; browser: layering + reset flows.
- [x] 1.4 Spec delta + docs: `ui` ADDED two requirements; `docs/manual-testing.md` §4.
  prove: `nix run .#openspec -- validate r78-plane-layering-reset --strict`.
- [x] 1.5 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red first (ui) | `pnpm test -- reset` | `FAIL src/lib/reset.test.ts`; `Cannot find module './reset'`; 1 failed \| 20 passed |
| UI | `pnpm test`; `pnpm check` | 280 passed; svelte-check 0 errors 0 warnings |
| Layering | browser, channel added over the tool | overlap true; `elementFromPoint` at the overlap centre -> `channel`; DOM order `channel after placed` |
| No reset at load | browser | 0 `reset-*` / `channel-reset-*` nodes before any move |
| Channel nudge reset | browser | `Move the channel at 42.0, 84.0 mm` -> nudge -> `42.5, 84.0` + `channel-reset-0` appears -> press -> `42.0, 84.0`, handle gone |
| Turn reset | browser | turn: pocket path changes and grid 2x4 -> 4x2; press `reset-4`: pocket path identical to before the turn (`backExact: true`), grid back to 2x4, handle gone |
| Nudge burst reset | browser | tool nudge -> `42.5, 84.0` + `reset-4` -> press -> `42.0, 84.0`, handle gone |
| Handles | screenshot | tool: turn (blue), reset (grey), remove (red) on its right edge; channel: a reset handle beside it |
| Validate | `nix run .#openspec -- validate r78-plane-layering-reset --strict` | `Change 'r78-plane-layering-reset' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r78-plane-layering-reset --yes` | archived as `2026-12-30-r78-plane-layering-reset`; ui +2 added |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The first reset attempt restored the placement but a turn had refitted the grid, so the
  pocket landed at the refit centre; the reset now carries the grid it was in (`place(next,
  gridHint)`), so the turn undo is exact.
- A synthetic pointer drag cannot be dispatched in the browser harness (pointer capture);
  layering is proven by DOM order and `elementFromPoint`, which is what decides the target.
- A channel's reset restores its centre; if the grid changed for another reason the API
  clamps it to the new keep-out (the same rule as any channel move).
