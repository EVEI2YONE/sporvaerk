# Tasks — outline-points-and-edges

- [x] 1.1 Reduce a traced ring with `editable_ring` / `editable_line` (core), used by the trace, its holes, the re-smooth and the symmetric half; `photo_trace` prints the shortest and longest edge.
  prove: `cargo test --locked -p sporvaerk-core -p sporvaerk-trace -p sporvaerk-api -p sporvaerk-geom`; `photo_trace` on the owner's knife photo prints 50 pts, edges 1.17..14.80 mm (before: 42 pts, 0.17..88.3).
- [x] 1.2 Draw the 3D view from one `BinSolid` (solid + edges) and drop a superseded STL load.
  prove: `nix build .#checks.x86_64-linux.ui-tests`; browser: three quarter turns, the lines lie on the bin after each.
- [x] 1.3 Gate, then archive in the same commit.
  prove: `nix flake check --keep-going`; `nix run .#openspec -- validate outline-points-and-edges --strict`.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| 1.3 Gate: every flake check passes | `nix flake check --keep-going` (2026-12-28) | exit 0, "running 9 flake checks", all passed |
| 1.2 UI tests and build pass | `nix build` of checks ui-tests and ui-build (2026-12-28) | exit 0; svelte-check 0 errors, 0 warnings |
| 1.1 Backend suite passes | `cargo test --locked` for sporvaerk-core, -trace, -api, -geom (2026-12-28) | all passed, none failed |
| 1.1 Knife photo outline is reduced | `photo_trace` on the knife photo, default level, and the API (2026-12-28) | 50 points, edges 1.17 to 14.77 mm; before the change 42 points, 0.17 to 88.3 mm |
| 1.2 Edge lines stay on the bin after rotation | headless browser under Xvfb, three board rotations (2026-12-28) | edge lines stay on the solid after each rotation; the previous UI reproduced the fault |
| 1.2 Not covered | rapid clicks and the Edges toggle (2026-12-28) | not tested |
