# Tasks — r85-turn-snap-window

- [x] 1.1 `TURN_SNAP_DEG` 7 -> 2; tests updated.
  prove: `pnpm test -- snapTurn`; `pnpm test` 290 passed.
- [x] 1.2 Spec delta + docs.
  prove: `nix run .#openspec -- validate r85-turn-snap-window --strict` -> valid.
- [x] 1.3 `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red | `pnpm test -- snapTurn` | `expected +0 to be 3` and `expected +0 to be 4` (the 7-degree window swallowed a small turn) |
| Green | `pnpm test`; `pnpm check`; `pnpm build` | 290 passed (22 files); svelte-check 0/0; built |
| Unit | `layout.test.ts` | 3 -> 3, 4 -> 4, 1.7 -> 0, 358 -> 0, 88 -> 90, 89 -> 90, 82 -> 82, 182 -> 180, 271.7 -> 270, 11.3 -> 11.3, 45 -> 45, -90 -> 270, -8 -> 352 |
| Browser: small turn | drag from 352.82 to 4 degrees | placement `5:42:105:4`, readout `4°` — a 4-degree turn is reachable |
| Browser: still snaps near 0 | drag to 1.5 degrees | placement `5:42:105:0`, readout `0°` |
| Browser: still snaps near 90 | drag to 88 degrees from 90 | placement `5:105:42:90`, readout `90°` |
| Browser: click | press + release, no move | +90 (unchanged) |
| Browser: back to 0 | drag to 0 | `5:42:105:0` |
| Validate | `nix run .#openspec -- validate r85-turn-snap-window --strict` | `Change 'r85-turn-snap-window' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r85-turn-snap-window --yes` | archived as `2026-12-30-r85-turn-snap-window`; ui ~1 modified |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The ui requirement's scenario header keeps its r84 name ("A turn snaps inside the 7-degree
  window"): the openspec validator refuses a MODIFIED block that drops a current scenario name,
  and REMOVED + ADDED of the same requirement is refused too. Its body states the 2-degree
  window. Recorded in the change's design.md.
