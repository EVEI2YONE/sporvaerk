# Tasks — r99-align-and-constrain-keys

- [x] 1.1 layout.ts helpers + plane modifiers + guides; tests.
- [x] 1.2 Spec + docs; gate; commit; archive; `validate --all --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| ui helpers | `pnpm test` | 334 passed: alignLines x [0, 20, 40, 5] and y [0, 10, 20, 3] for a 40 x 20 box with a handle at (5, 3); alignSnap y 97 -> 100 (guide at 100) and x 12 not snapped to 40 beyond the window; snapAngleTo 88 -> 90, 43 with 45 notable -> 45, 60 stays 60; placedPoint (2, 3) at (50, 60) -> (47, 58) and (7, 5) at 90 deg -> (50, 62) |
| ui check | `pnpm check` | 0 errors 0 warnings (a first pass read `tools.get()` as a Tool: it is a Map of outlines; the handles now ride a `handlesIn` prop) |
| Build | `pnpm build` | built |
| Spec | `nix run .#openspec -- validate r99-align-and-constrain-keys --strict` | valid (prose 444) |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r99-align-and-constrain-keys --yes` | archived as `2026-12-30-r99-align-and-constrain-keys` |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed |

## Notes

- Shift on a turn used to keep the angle raw; it now snaps to 15 degree steps (a drawing app's
  constrain key), Ctrl to another tool's angle or a quarter turn, and a plain turn keeps
  `snapTurn` (quarter turns within its window).
- Channels are alignment targets but are not snapped themselves.
