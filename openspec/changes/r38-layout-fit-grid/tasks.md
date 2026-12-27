# Tasks — r38-layout-fit-grid

- [x] 1.1 Red: four api tests for the fit — `a_fitted_grid_holds_two_placed_tools`, `an_explicit_grid_overrides_the_fit`, `a_fit_beyond_the_generator_is_refused`, `one_grid_number_without_the_other_is_refused` — all four failed before the handler change (34 old passed).
  prove: `cargo test --locked -p sporvaerk-api` → 4 failed, 34 passed.
- [x] 1.2 `LayoutRequest.grid_x`/`grid_y` become `Option<f64>`; the handler fits with `core::auto_size(span_w, span_h, inset, 0.0, false)` over the built pockets, `inset = bin_interior_inset(1.6, stacking_lip)`, centres the group and rebuilds; a named grid is honoured as sent; every answer carries `x-sporvaerk-placements`.
  prove: `cargo test --locked -p sporvaerk-api` → 38 passed, 0 failed.
- [x] 1.3 Lints and format.
  prove: `cargo clippy --release --locked --all-targets -- --deny warnings` → clean; `nix fmt` → formatted.
- [x] 1.4 Live proof on 8787 after a `--release` rebuild and restart: two real tools with no grid named.
  prove: `curl … -> x-sporvaerk-grid: 4x5`, `-watertight: true`, `-rotations: 3:0,4:0`, `-placements: 3:71.4273:105.0000:0,4:115.4273:105.0000:0`.
- [x] 1.5 Spec delta `r38-layout-fit-grid` (geometry: MODIFIED the layout requirement keeping both old scenario names, ADDED the placements-header requirement).
  prove: `nix run .#openspec -- validate r38-layout-fit-grid --strict` → valid.
- [x] 1.6 Gate, commit, archive.
  prove: `nix flake check --keep-going` → all checks passed!; `nix run .#openspec -- validate --all --strict` → 13 passed, 0 failed; archive commit; tree clean.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Fit + refusals | `cargo test --locked -p sporvaerk-api` | 38 passed (34 + 4) |
| Manual path untouched | same | `a_placed_layout_builds_a_bin_at_the_named_centres`, `a_bad_placement_is_refused` still pass |
| Red first | same, before the change | 4 new failed, 34 passed |
| Clippy | `cargo clippy --release --locked --all-targets -- --deny warnings` | clean |
| Live fit, no grid | `curl` two real tools at (42, 21) and (86, 21) | 200, `x-sporvaerk-grid: 4x5`, `-watertight: true`, `-rotations: 3:0,4:0`, `-placements: 3:71.4273:105.0000:0,4:115.4273:105.0000:0` |
