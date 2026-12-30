# Tasks — r83-tool-turn-straighten

- [x] 1.1 `sporvaerk-core::plumb`: `FrameTurn`, `frame_turn`, `straighten_turn`, `turn_ring`, `turn_cut`.
  prove: `cargo test -p sporvaerk-core plumb` (12 passed).
- [x] 1.2 `sporvaerk-api`: `POST /api/tools/{id}/turn`, `POST /api/tools/{id}/straighten`.
  prove: `cargo test -p sporvaerk-api` (99 passed: a_tilted_tool_outline_straightens_and_turns, a_tool_turn_carries_its_finger_holes, turning_a_bare_tool_is_a_conflict).
- [x] 1.3 UI: the Tool group's Outline block (Turn slider + Turn + Straighten + the API's note), api.ts, drawer.ts.
  prove: `pnpm test` 285, `pnpm check` 0/0, `pnpm build`; browser below.
- [x] 1.4 Spec delta + docs.
  prove: `nix run .#openspec -- validate r83-tool-turn-straighten --strict` → valid.
- [x] 1.5 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| The Wera outline was 0.77° off vertical | sqlite copy of the dev DB, area moments | principal axis 89.23° from +x (ratio 5.98); the shaft centreline slope 0.0134 = 0.77° |
| The trace's plumb already fixes new traces | `POST /api/traces/40/smooth` (level 0.5) | `aligned_deg` 0.828 |
| Red | `cargo test -p sporvaerk-core plumb` | `error[E0425]: cannot find function frame_turn` (11 errors) |
| Core green | `cargo test -p sporvaerk-core plumb` | 12 passed |
| API green | `cargo test -p sporvaerk-api` | 99 passed (the first run failed one assertion: the test's rect has a notch, so the vertex mean is not the box centre — the assertion now checks the box centre) |
| UI green | `pnpm test`; `pnpm check` | 285 passed; svelte-check 0 errors 0 warnings (drawer.test.ts lists the new `turn` hint) |
| Browser: before | 2D pocket path, area moments | axis 89.23° (0.77° off vertical), bbox 40.36 × 201.8 mm |
| Browser: Straighten | click `[data-testid=straighten]` | note `long axis straightened by 0.8°`; pocket axis −90.00° (vertical), 146 points |
| Browser: Turn 90 | field 90, click `[data-testid=apply-turn]` | field back to `0`; pocket 201.78 × 40.36 mm centred at (42, 105); note cleared |
| Browser: Turn −90 | field −90, click Turn | pocket back to 40.36 × 201.78 mm |
| Browser: Straighten again | click Straighten | note `long axis already plumb` |
| Browser: drawer | screenshot 1920 × 1080 | Tool group shows Outline: Turn slider 0°, Turn, Straighten, the note; nothing overlaps or overflows; the 2D pocket and the 3D cavity are vertical |
| Validate | `nix run .#openspec -- validate r83-tool-turn-straighten --strict` | `Change 'r83-tool-turn-straighten' is valid` |
| Gate | `nix flake check --keep-going` | `all checks passed!` |
| Archive | `nix run .#openspec -- archive r83-tool-turn-straighten --yes` | archived as `2026-12-30-r83-tool-turn-straighten`; ui +1 added |
| Validate all | `nix run .#openspec -- validate --all --strict` | 14 passed, 0 failed (14 items) |

## Notes

- The dev server was rebuilt (`cargo build --release`) and restarted so the running binary
  carries the two new routes; the Wera tool in the dev DB is now straightened (0.77° turned
  off, `long axis already plumb` on a second press).
- The turn field is relative: it resets to 0 after each turn, and the note is cleared when a
  new turn lands.
