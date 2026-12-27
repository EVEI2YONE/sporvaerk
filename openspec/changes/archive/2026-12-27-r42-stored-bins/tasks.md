# Tasks — r42-stored-bins

- [x] 1.1 Red: store tests for a bin round trip (create/get/list/replace/delete, order kept, `NotFound`) and the delete-tool cascade — compile-failed (no `BinDraft`, `StoredPlacement`, `create_bin` …).
  prove: `cargo test --locked -p sporvaerk-store` → `cannot find type BinDraft …`.
- [x] 1.2 Red: api tests `a_bin_is_stored_read_replaced_and_deleted`, `a_bin_with_no_placements_or_a_bad_grid_is_refused`, `a_stored_bin_rebuilds_the_same_stl`.
  prove: added before the handlers; failed on the routes.
- [x] 1.3 Store: migration 8 → 9 (`bins` table, placements JSON), `StoredPlacement`, `BinDraft`, `Bin` (flat), `create_bin`/`get_bin`/`list_bins`/`replace_bin`/`delete_bin`, `delete_tool` cascade (drop the placement; delete a bin left empty).
  prove: `cargo test --locked -p sporvaerk-store` → **21 passed** (incl. `a_version_eight_store_gains_the_bins_table`).
- [x] 1.4 API: `BinBody` + `bin_draft()` validation (same rules as `/api/bins/layout`), `bin_store_err` naming bins, handlers for `GET|POST /api/bins` and `GET|PUT|DELETE /api/bins/{id}`, routes registered.
  prove: `cargo test --locked -p sporvaerk-api` → **42 passed**; `cargo clippy --release --locked --all-targets -- --deny warnings` clean.
- [x] 1.5 Live proof on 8787 after `--release` rebuild + restart: POST 201 with placements and `created_at`; GET list/one 200, 999 → 404; PUT 200 new grid; DELETE 204 then 404; empty placements / rotation 45 / no grid → 409.
  prove: curl transcript in the turn's evidence.
- [x] 1.6 Change `r42-stored-bins` (backend: four ADDED requirements, each under 500 chars), validate, gate, commit named files, archive, `validate --all --strict`.
  prove: `openspec validate r42-stored-bins --strict` → valid; `nix flake check --keep-going` → all checks passed!; `validate --all --strict` → 13 specs pass; tree clean.

## Evidence

| Claim | Command | Result |
| --- | --- | --- |
| Store | `cargo test --locked -p sporvaerk-store` | 21 passed (2 new + 1 migration test) |
| API | `cargo test --locked -p sporvaerk-api` | 42 passed (3 new) |
| Clippy | `cargo clippy --release --locked --all-targets -- --deny warnings` | clean (one unused `mut` in the migration test removed) |
| Live POST/GET/PUT/DELETE | curl 8787 | 201 → 200 → 200 → 204 → 404; `created_at` `2026-12-27 20:07:12` |
| Live refusals | curl 8787 | empty placements 409, rotation 45 409, no grid 409 |
