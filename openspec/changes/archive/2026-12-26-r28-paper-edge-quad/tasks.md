# Tasks — r28-paper-edge-quad

- [x] 1.1 `backend/crates/trace/src/paper.rs`: `coarse_quad` (four sharpest hull turns, ≥5 %
  of the hull perimeter apart), `edge_quad` (outward-normal scan to the outermost mask pixel
  per side, TLS line + trim, intersect adjacent lines, 8 % diagonal sanity check), `fit_line`
  (TLS). `detect_corners` uses `edge_quad` with `min_area_rect` as the fallback.
  prove: `nix develop -c bash -lc 'cd backend && cargo test -p sporvaerk-trace --lib --release'`.
- [x] 1.2 Regression test `a_perspective_sheet_gets_its_true_corners_not_the_bounding_rectangle`:
  a trapezoid sheet's corners come back within 4 px of the true ones.
  prove: the same test run lists it ok.
- [x] 1.3 `openspec/specs/backend/spec.md`: new requirement "Paper corners are fitted to the
  sheet's edges under perspective".
  prove: `nix run .#openspec -- validate --all --strict`.
- [x] 1.4 Gate: `nix flake check --keep-going`, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed!.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Trace unit tests incl. the new perspective test | `cargo test -p sporvaerk-trace --lib --release` | 22 passed; `a_perspective_sheet_gets_its_true_corners_not_the_bounding_rectangle` ok; full backend 147 passed |
| Real-photo corners | `photo_trace` on the 3 sample photos | p1 corners [247.0,228.6] [1948.6,158.6] [2087.4,2556.5] [372.6,2665.4] in 24.7 ms; all corner err vs luminance edge 1.5 px (p2 10 px shadowed corner), was 26–73 px |
| Gate | `nix flake check --keep-going` | all checks passed! (treefmt, pre-commit, openspec-validate, backend-smoke, ui-build, ui-tests) |
