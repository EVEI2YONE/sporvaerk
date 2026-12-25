# Tasks — r22-trace-smoothing

- [x] 1.1 Move the smoothing rule to `sporvaerk-core::smooth` (`smooth_epsilon`,
  `simplify_ring`, `add_chaikin_support_points`, `chaikin_smooth`, `smooth_ring`,
  `DEFAULT_SMOOTH_LEVEL`, `CHAIKIN_CORNER_SPAN_MM`, `CLEAN_TOLERANCE_MM` on `Point`);
  `geom::smooth` keeps its `Vec2` entry points as converters; the rule's tests live in core.
  prove: `nix develop -c cargo test -p sporvaerk-core -p sporvaerk-geom`.
- [x] 1.2 `trace_mask` / `trace_corrected_mask` / `trace_corrected` take a `level`; rings are
  converted to mm, smoothed with `core::smooth::smooth_ring`, then centred; the 1.0 mm
  `SIMPLIFY_TOLERANCE_MM` is removed; +1 contour test (level sets detail; a smoothed ring
  stays centred).
  prove: `nix develop -c cargo test -p sporvaerk-trace`.
- [x] 1.3 `mask_from_png` decodes a stored mask PNG back to a `GrayImage` (alpha channel).
  prove: `nix develop -c cargo test -p sporvaerk-trace`.
- [x] 1.4 Store: migration 7 adds `traces.level REAL NOT NULL DEFAULT 0.5` and `traces.model`;
  `Trace.level`/`Trace.model`; `set_trace_outline(id, outline, level, model)`; store test added.
  prove: `nix develop -c cargo test -p sporvaerk-store`.
- [x] 1.5 API: `TraceBody.level` (default 0.5, outside 0..1 → 409); `Traced.level`;
  `POST /api/traces/{id}/smooth {level}` re-derives outlines from the stored mask (409 with no
  mask); `to_tool` stores the tool with smoothing off; +4 API tests with a jagged stub disc.
  prove: `nix develop -c cargo test -p sporvaerk-api`.
- [x] 1.6 `prepare_outline(outline, false, _)` keeps the ring's vertices exactly (+1 test).
  prove: `nix develop -c cargo test -p sporvaerk-core`.
- [x] 1.7 UI: `smoothTrace(id, level)` in `api.ts`; `Traced.level`; smoothing slider in
  `TraceStep.svelte` (data-testid `smooth-level`), labelled smoothing value, wired through
  `App.svelte`; a re-smooth does not reset the result view's zoom (reset keys on model +
  photo_mm); `createTool(..., false)` so the cut keeps the calibrated ring; vitest for
  `smoothLevelLabel`; ui-build grep for `Outline smoothing`.
  prove: `nix develop -c pnpm test` in `ui/`, `nix build .#checks.x86_64-linux.ui-build`.
- [x] 1.8 Live check on the owner's photo: trace, then `/smooth` at 0, 0.25, 0.5, 0.75, 1.0.
  prove: `/tmp/r22/live_smooth.sh` against the built binary.
- [x] 1.9 `nix flake check --keep-going` green; change archived.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Core + geom suites | `cargo test -p sporvaerk-core -p sporvaerk-geom` | 28 passed / 41 passed |
| Trace suite | `cargo test -p sporvaerk-trace` | 22 passed (`a_higher_level_returns_fewer_points_on_a_jagged_disc` included) |
| Store suite | `cargo test -p sporvaerk-store` | 17 passed (`a_trace_session_stores_its_outline_and_the_level_it_came_from`) |
| API suite | `cargo test -p sporvaerk-api` | 27 passed (+4: re-smooth from stored mask, level range, no-mask 409, level echo) |
| Clippy | `cargo clippy --release --locked --all-targets -- --deny warnings` | `Finished` (no warnings) |
| UI type check | `pnpm check` | 0 errors, 0 warnings |
| UI tests | `pnpm test` | 51 passed (5 files) |
| Live, level ladder | `live_smooth.sh` on `PXL_20261223_140003606.jpg` (birefnet-v2-lite) | trace 4 s at 0.5: 189 pts, 56.85 × 198.50 mm; smooth 0.0 → 382 pts, 0.25 → 259, 0.5 → 189, 0.75 → 123, 1.0 → 87 (56.26 × 198.28) |
| Live, refusals | `POST /smooth {"level":1.5}` and `-0.1` | both HTTP 409 |
| Live, to-tool | `/smooth 0.75` then `/to-tool` | `smoothed=false`, `smooth_level=0.75`, `outline_pts=123` (the level-0.75 ring exactly) |
| Gate | `nix flake check --keep-going` | `all checks passed!` (6 flake checks: treefmt, pre-commit, openspec, backend-smoke, ui-build, ui-tests) |

| Rule in core | `cargo test -p sporvaerk-core -p sporvaerk-geom` | core 28, geom 17 passed |
| Trace contours + smoothing levels | `cargo test -p sporvaerk-trace` | 41 passed |
| Store level column | `cargo test -p sporvaerk-store` | 22 passed |
| API trace/smooth/to-tool | `cargo test -p sporvaerk-api` | 27 passed |
| UI slider + tests | `pnpm test` / `pnpm check` | 51 passed / 0 errors, 0 warnings |
| Gate | `nix flake check --keep-going` | all checks passed |
| Live, owner photo | trace level .5 → 189 pts 56.9 × 198.5 mm; `/smooth` 0 → 382 pts 57.4 × 198.7 mm; `/smooth` 1.0 → 87 pts 56.3 × 198.3 mm; stored outline = 87 pts, level 1.0 | measured |
