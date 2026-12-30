# Tasks — r83-tool-turn-straighten

- [ ] 1.1 `sporvaerk-core::plumb`: `FrameTurn`, `frame_turn`, `straighten_turn`, `turn_ring`, `turn_cut`.
  prove: `cargo test -p sporvaerk-core plumb`.
- [ ] 1.2 `sporvaerk-api`: `POST /api/tools/{id}/turn`, `POST /api/tools/{id}/straighten`.
  prove: `cargo test -p sporvaerk-api` (a_tilted_tool_outline_straightens_and_turns, a_tool_turn_carries_its_finger_holes, turning_a_bare_tool_is_a_conflict).
- [ ] 1.3 UI: the Tool group's Outline block (Turn slider + Turn + Straighten + the API's note), api.ts, drawer.ts.
  prove: `pnpm test`, `pnpm check`, `pnpm build`; browser: Straighten on the Wera tool turns 0.8 deg, the note reads `long axis straightened by 0.8°`, the pocket is straight; Turn 90 swaps the pocket's sides.
- [ ] 1.4 Spec delta + docs.
  prove: `nix run .#openspec -- validate r83-tool-turn-straighten --strict`.
- [ ] 1.5 `nix fmt`, gate `nix flake check --keep-going`, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red | `cargo test -p sporvaerk-core plumb` | `error[E0425]: cannot find function frame_turn` (11 errors) |
| (to fill) | | |
