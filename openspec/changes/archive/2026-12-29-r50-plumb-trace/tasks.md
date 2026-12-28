# Tasks — r50-plumb-trace

- [x] 1.1 Red: `sporvaerk-core::plumb` tests fail before the module exists; assert the axis-moment rotation (tilt report, short way, square = 0, holes subtracted, self-consistent).
  prove: `cargo test -p sporvaerk-core plumb` → 6 passed after impl (red was the missing module).
- [x] 1.2 `backend/crates/core/src/plumb.rs` — `plumb_rotation` (area second moments, holes subtracted, axis ratio ≥ 1.1, correction in (−45, 45]), `rotate_point`.
  prove: `cargo test -p sporvaerk-core` → 40 passed.
- [x] 1.3 `backend/crates/trace/src/contours.rs` + `lib.rs` — `Outline.aligned_deg`; after smoothing the ring is straightened by the measured angle; ring/holes/symmetry axis rotated then re-centred; `trace_mask_with`/`trace_trimmed_mask_with` accept a fixed angle for a re-smooth.
  prove: `cargo test -p sporvaerk-trace` → 24 passed incl. `a_tilted_bar_is_straightened_and_reports_the_angle`.
- [x] 1.4 `backend/crates/store/src/lib.rs` — migration 10→11 `traces.aligned_deg`; `Trace.aligned_deg`; `set_trace_outline` stores it; `set_trace_points` (hand edit) leaves it.
  prove: `cargo test -p sporvaerk-store` → 30 passed incl. `a_trace_stores_its_alignment_angle_and_a_hand_edit_keeps_it`.
- [x] 1.5 `backend/crates/api/src/trace_api.rs` — `TracedOutline.aligned_deg`; `store_traced` saves the largest outline's angle; `smooth` reuses `trace.aligned_deg`.
  prove: `cargo test -p sporvaerk-api` → 51 passed; new tests: square → 0, plumb bar → 0, tilted bar plumb, re-smooth keeps angle, hand edit keeps angle.
- [x] 1.6 UI — `alignedNote` in `ui/src/lib/summary.ts` (vitest, red first: 3 failed / 201 passed → 204 passed); `TracedOutline.aligned_deg` in `api.ts`; the note line `data-testid="aligned-note"` in the Outline section.
  prove: `pnpm test` 17 files / 204 passed; `pnpm check` 0/0.
- [x] 1.7 Change `r50-plumb-trace`: `tasks.md` written (this file), spec delta added under `specs/backend` and `specs/ui`, validate `--strict`, `nix fmt`, gate, commit, archive.
  prove: `validate r50-plumb-trace --strict`; gate; archive.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Core plumb | `cargo test -p sporvaerk-core plumb` | 6 passed (tilt 20°, short way 60→30, flat, square=0, holes, self-consistent) |
| Trace rotation | `cargo test -p sporvaerk-trace` | 24 passed; a 20° tilted bar reports its tilt and comes back plumb (w > 1.5·h), already-plumb bar reports ~0 |
| Store | `cargo test -p sporvaerk-store` | 30 passed; aligned_deg round-trips, hand edit keeps it |
| API | `cargo test -p sporvaerk-api` | 51 passed; square 0, plumb 0, tilted plumb + origin kept, re-smooth keeps angle, hand edit keeps angle |
| UI | `pnpm test`, `pnpm check` | 204 passed; 0 errors 0 warnings |
| Gate | `nix flake check --keep-going` | `all checks passed!` (ui, ui-tests, ui-build, backend-smoke, openspec-validate) |
| Archive | `nix run .#openspec -- archive r50-plumb-trace --yes` | `+ 1 added`, `Totals: + 3, ~ 0, - 0`; archived as `2026-12-29-r50-plumb-trace` |
| Specs after archive | `nix run .#openspec -- validate --all --strict` | 13 passed, 0 failed (13 items) — the open-change blocker is gone |
| Live: binary + UI | rebuilt release binary restarted; `pnpm build` (index-D1N9Jddv.js) served by the binary carries `aligned-note`, `aligned_deg`, `long axis straightened`; `/api/tools` 200 in 1.1–1.7 ms, `/api/bins/layout` 200 in 0.062 s after migration 10→11 |
