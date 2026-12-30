# Tasks — r84-free-turn-snap

- [ ] 1.1 `layout.ts`: `TURN_SNAP_DEG`, `snapTurn`, `halfExtent` at any angle; tests.
  prove: `pnpm test -- snapTurn` and `layout.test.ts`.
- [ ] 1.2 `LayoutPlane.svelte`: the turn handle drags to any angle, snaps, reads out; a click still turns 90°.
  prove: browser: drag to 88° → 90°, drag to 37° → 37°, Shift keeps the raw angle, click → +90°.
- [ ] 1.3 `sporvaerk-api`: any finite rotation on `/api/bins/layout` and `/api/bins`; tests.
  prove: `cargo test -p sporvaerk-api a_free_angle a_stored_bin_keeps`.
- [ ] 1.4 Spec deltas (ui, geometry x2, backend) + docs.
  prove: `nix run .#openspec -- validate r84-free-turn-snap --strict`.
- [ ] 1.5 `nix fmt`, gate, commit, archive, `validate --all --strict`.
  prove: gate; archive; validate.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Red (UI) | `pnpm test -- snapTurn` | `TypeError: (0 , snapTurn) is not a function`; `halfExtent turns with a free angle` expected 20 ≈ 21.21 |
| Red (API) | `cargo test -p sporvaerk-api a_free_angle a_stored_bin_keeps` | both FAILED (409, not a whole quarter turn) |
| (to fill) | | |
